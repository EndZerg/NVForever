//! [design] Unfiltered UIO 0.5.0: cache only unmodified, ordinary source XML.
//! See docs/spec-notes/unfiltered-uio-cache-compatibility.md.

use crate::xml::{self, Doc, Node};
use std::{collections::VecDeque, mem::size_of, sync::Arc};

const MAX_DOCUMENTS: usize = 128;
const MAX_ACCOUNTED_BYTES: usize = 16 * 1024 * 1024;

fn key(path: &str) -> String {
    // Match VFS case/slash folding, without resolving dot segments that the
    // VFS does not resolve itself.
    let mut out = String::new();
    for c in path.chars() {
        let c = if c == '/' { '\\' } else { c.to_ascii_lowercase() };
        if c != '\\' || (!out.is_empty() && !out.ends_with('\\')) {
            out.push(c);
        }
    }
    out
}

/// Only the documented single-file use is supported. Settings are snapshotted
/// when a source is constructed; do not guess multi-file syntax.
pub fn no_cache_path(settings: &str) -> Option<String> {
    let mut general = false;
    let mut result = None;
    for line in settings.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some(section) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            general = section.trim().eq_ignore_ascii_case("general");
        } else if general {
            if let Some((name, value)) = line.split_once('=') {
                if name.trim().eq_ignore_ascii_case("sDoNotCache") {
                    let value = value.trim().trim_matches('"');
                    let path = key(value);
                    let path = path.strip_prefix("data\\").unwrap_or(&path);
                    result = (path.starts_with("menus\\") && path.ends_with(".xml")
                        && !path.contains(['*', '?', ';', '|', ':'])
                        && !path.split('\\').any(|p| p == "." || p == ".."))
                        .then(|| path.to_owned());
                }
            }
        }
    }
    result
}

struct Entry {
    path: String,
    bytes: Vec<u8>,
    doc: Arc<Doc>,
    cost: usize,
}

/// Account owned AST allocations conservatively by capacity. This is a cache
/// budget, not an allocator/peak RSS measurement.
fn node_cost(nodes: &Vec<Node>) -> usize {
    nodes.iter().fold(nodes.capacity().saturating_mul(size_of::<Node>()), |sum, n| {
        sum.saturating_add(match n {
            Node::Text(s) | Node::Entity(s) => s.capacity(),
            Node::Element(e) => {
                let attrs = e.attrs.iter().fold(
                    e.attrs.capacity().saturating_mul(size_of::<(String, String)>()),
                    |n, (k, v)| n.saturating_add(k.capacity()).saturating_add(v.capacity()),
                );
                e.name.capacity().saturating_add(attrs).saturating_add(node_cost(&e.children))
            }
        })
    })
}

fn entry_cost(path: &String, bytes: &Vec<u8>, doc: &Doc) -> usize {
    let warnings = doc.warnings.iter().fold(
        doc.warnings.capacity().saturating_mul(size_of::<String>()),
        |n, s| n.saturating_add(s.capacity()),
    );
    size_of::<Entry>().saturating_add(size_of::<Doc>())
        .saturating_add(path.capacity()).saturating_add(bytes.capacity())
        .saturating_add(node_cost(&doc.nodes)).saturating_add(warnings)
}

/// Owned by one ordinary mounted UI source; no sharing across game sources.
#[derive(Clone, Debug, Default)]
pub struct CacheStats {
    pub hits: u64,
    pub misses: u64,
    pub invalidations: u64,
    pub bypasses: u64,
    pub evictions: u64,
    pub oversize: u64,
    pub documents: usize,
    pub accounted_bytes: usize,
    pub excluded: Option<String>,
}

pub struct DocumentCache {
    entries: VecDeque<Entry>,
    excluded: Option<String>,
    accounted: usize,
    max_documents: usize,
    max_bytes: usize,
    stats: CacheStats,
}

impl DocumentCache {
    pub fn new(settings: &str) -> Self {
        Self {
            entries: VecDeque::new(),
            excluded: no_cache_path(settings),
            accounted: 0,
            max_documents: MAX_DOCUMENTS,
            max_bytes: MAX_ACCOUNTED_BYTES,
            stats: CacheStats::default(),
        }
    }

    pub fn stats(&self) -> CacheStats {
        CacheStats {
            documents: self.entries.len(),
            accounted_bytes: self.accounted,
            excluded: self.excluded.clone(),
            ..self.stats.clone()
        }
    }

    /// The caller must read the current source bytes before each lookup.
    /// Returned documents must be cloned before applying UIO mutations.
    pub fn document(&mut self, path: &str, bytes: Option<Vec<u8>>) -> Option<Arc<Doc>> {
        let path = key(path);
        let bypass = self.excluded.as_deref() == Some(path.as_str());
        if bypass { self.stats.bypasses = self.stats.bypasses.saturating_add(1); }
        if let Some(i) = self.entries.iter().position(|e| e.path == path) {
            let old = self.entries.remove(i).expect("position from same deque");
            if !bypass && bytes.as_ref() == Some(&old.bytes) {
                self.stats.hits = self.stats.hits.saturating_add(1);
                let doc = Arc::clone(&old.doc);
                self.entries.push_back(old);
                return Some(doc);
            }
            self.accounted -= old.cost;
            self.stats.invalidations = self.stats.invalidations.saturating_add(1);
        }
        self.stats.misses = self.stats.misses.saturating_add(1);
        let bytes = bytes?;
        let doc = Arc::new(xml::parse(&xml::decode(&bytes)));
        if bypass {
            return Some(doc);
        }
        let cost = entry_cost(&path, &bytes, &doc);
        if cost > self.max_bytes || self.max_documents == 0 {
            self.stats.oversize = self.stats.oversize.saturating_add(1);
            return Some(doc);
        }
        while self.entries.len() >= self.max_documents || self.accounted > self.max_bytes - cost {
            self.stats.evictions = self.stats.evictions.saturating_add(1);
            let old = self.entries.pop_front().expect("nonempty over-budget cache");
            self.accounted -= old.cost;
        }
        self.accounted += cost;
        self.entries.push_back(Entry { path, bytes, doc: Arc::clone(&doc), cost });
        Some(doc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MemSource, Source, Ui};
    use std::cell::RefCell;

    fn bytes(s: &str) -> Option<Vec<u8>> { Some(s.as_bytes().to_vec()) }

    #[test]
    fn unfiltered_uio_cache_reuses_only_exact_current_bytes_and_invalidates_missing() {
        let mut c = DocumentCache::new("");
        let a = c.document("Menus/X.xml", bytes("<rect name='A'/>")).unwrap();
        let same = c.document("menus\\x.XML", bytes("<rect name='A'/>")).unwrap();
        assert!(Arc::ptr_eq(&a, &same));
        let b = c.document("menus/x.xml", bytes("<rect name='B'/>")).unwrap();
        assert!(!Arc::ptr_eq(&a, &b));
        assert_ne!(a.nodes, b.nodes);
        assert!(c.document("menus/x.xml", None).is_none());
        assert_eq!(c.accounted, 0);
        let back = c.document("menus/x.xml", bytes("<rect name='B'/>")).unwrap();
        assert!(!Arc::ptr_eq(&back, &b));
    }

    #[test]
    fn unfiltered_uio_cache_excludes_one_normalized_settings_path() {
        let ini = "\u{feff}[Other]\nsDoNotCache=menus/no.xml\n[GENERAL]\n; comment\nsDoNotCache = \"Data/Menus/Live.XML\"\n";
        assert_eq!(no_cache_path(ini).as_deref(), Some("menus\\live.xml"));
        for bad in ["", "[General]\nsDoNotCache=", "[General]\nsDoNotCache=menus/*.xml",
                    "[General]\nsDoNotCache=menus/a.xml;menus/b.xml", "[Other]\nsDoNotCache=menus/a.xml"] {
            assert_eq!(no_cache_path(bad), None);
        }
        let mut c = DocumentCache::new(ini);
        let a = c.document("menus/live.xml", bytes("<rect/>")).unwrap();
        let b = c.document("MENUS/LIVE.XML", bytes("<rect/>")).unwrap();
        assert!(!Arc::ptr_eq(&a, &b));
        assert!(c.entries.is_empty());
        let ordinary = c.document("menus/no.xml", bytes("<rect/>")).unwrap();
        assert!(Arc::ptr_eq(&ordinary, &c.document("menus/no.xml", bytes("<rect/>")).unwrap()));
    }

    #[test]
    fn unfiltered_uio_cache_lru_and_accounted_budget_are_bounded() {
        let mut c = DocumentCache::new("");
        c.max_documents = 2;
        let a = c.document("a", bytes("<rect/>")).unwrap();
        let b = c.document("b", bytes("<rect/>")).unwrap();
        assert!(Arc::ptr_eq(&a, &c.document("a", bytes("<rect/>")).unwrap()));
        c.document("c", bytes("<rect/>")).unwrap();
        assert_eq!(c.entries.len(), 2);
        assert!(c.entries.iter().all(|e| e.path != "b"));
        assert!(!Arc::ptr_eq(&b, &c.document("b", bytes("<rect/>")).unwrap()));
        let mut budget = DocumentCache::new("");
        let one = budget.document("a", bytes("<rect/>")).unwrap();
        budget.max_bytes = budget.accounted;
        budget.document("b", bytes("<rect/>")).unwrap();
        assert_eq!(budget.entries.len(), 1);
        assert!(budget.accounted <= budget.max_bytes);
        let large = "<rect>".to_owned() + &"x".repeat(4096) + "</rect>";
        budget.document("large", bytes(&large)).unwrap();
        assert!(budget.entries.iter().all(|e| e.path != "large"));
        assert!(!Arc::ptr_eq(&one, &budget.document("a", bytes("<rect/>")).unwrap()));
        assert!(budget.accounted <= budget.max_bytes);
    }

    #[test]
    fn unfiltered_uio_cache_workload_reports_parse_reuse_and_accounted_memory() {
        let xml = format!("<menu name='Synthetic'>{}</menu>",
            (0..256).map(|i| format!("<text name='T{i}'><string>sample {i}</string><zoom>75</zoom></text>"))
                .collect::<Vec<_>>().join(""));
        let rounds = 100;
        let mut c = DocumentCache::new("");
        let start = std::time::Instant::now();
        let first = c.document("menus/work.xml", bytes(&xml)).unwrap();
        std::hint::black_box((*first).clone());
        let mut hits = 0;
        for _ in 1..rounds {
            let doc = c.document("menus/work.xml", bytes(&xml)).unwrap();
            hits += usize::from(Arc::ptr_eq(&first, &doc));
            std::hint::black_box((*doc).clone());
        }
        let cached = start.elapsed();
        let start = std::time::Instant::now();
        for _ in 0..rounds {
            let current = bytes(&xml).unwrap();
            std::hint::black_box(xml::parse(&xml::decode(&current)));
        }
        let uncached = start.elapsed();
        assert_eq!(hits, rounds - 1);
        assert_eq!(c.entries.len(), 1);
        assert!(c.accounted <= MAX_ACCOUNTED_BYTES);
        // Informational only: timings depend on runner load and are not an FPS gate.
        println!("UIO_CACHE_WORKLOAD rounds={rounds} hits={hits} source_bytes={} accounted_bytes={} cached_us={} uncached_us={}",
            xml.len(), c.accounted, cached.as_micros(), uncached.as_micros());
    }

    #[test]
    fn unfiltered_uio_cache_repeated_menu_builds_never_mutate_raw_documents() {
        struct Cached { src: MemSource, cache: RefCell<DocumentCache> }
        impl Source for Cached {
            fn read(&self, path: &str) -> Option<Vec<u8>> { self.src.read(path) }
            fn list(&self, dir: &str) -> Vec<String> { self.src.list(dir) }
            fn parsed_doc(&self, path: &str) -> Option<Arc<Doc>> {
                self.cache.borrow_mut().document(path, self.read(path))
            }
        }
        let src = Cached {
            src: MemSource::default()
                .with("menus/m.xml", "<menu name='M'><include src='base.xml'/></menu>")
                .with("menus/prefabs/base.xml", "<rect name='Base'/>")
                .with("menus/prefabs/patch.xml", "<rect name='Patch'/>")
                .with("uio/public/test.txt", "patch.xml::@Prefabs/base.xml\n?On.esp"),
            cache: RefCell::new(DocumentCache::new("")),
        };
        let mut ui = Ui::new();
        ui.configure_uio(&src, |_| true);
        for _ in 0..10 {
            let root = ui.load_menu(&src, "menus/m.xml").unwrap();
            assert_eq!(ui.tile(root).children.len(), 2);
            assert!(ui.find_tile("M/Patch").is_some());
        }
        assert_eq!(ui.uio.decisions[0].applied, 10);
        let raw = src.parsed_doc("menus/prefabs/base.xml").unwrap();
        assert_eq!(raw.nodes.len(), 1);
        ui.configure_uio(&src, |_| false);
        let root = ui.load_menu(&src, "menus/m.xml").unwrap();
        assert_eq!(ui.tile(root).children.len(), 1);
        assert!(ui.find_tile("M/Patch").is_none());
        assert!(Arc::ptr_eq(&raw, &src.parsed_doc("menus/prefabs/base.xml").unwrap()));
    }
}


#[cfg(test)]
mod inspector_stats_tests {
    use super::*;
    #[test]
    fn unfiltered_uio_inspector_counts_cache_outcomes() {
        let mut c = DocumentCache::new("[General]\nsDoNotCache=menus/live.xml");
        c.max_documents = 1;
        let xml = || Some(b"<rect/>".to_vec());
        c.document("menus/a.xml", xml());
        c.document("menus/a.xml", xml());
        c.document("menus/a.xml", None);
        c.document("menus/live.xml", xml());
        c.document("menus/b.xml", xml());
        c.document("menus/c.xml", xml());
        let s = c.stats();
        assert_eq!((s.hits, s.misses, s.invalidations, s.bypasses, s.evictions, s.documents),
            (1, 5, 1, 1, 1, 1));
        assert!(s.accounted_bytes > 0);
    }
}
