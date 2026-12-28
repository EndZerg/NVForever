//! `fnvtool ui ...`: the menu files read into the tile tree (fnv-ui;
//! docs/spec-notes/menu-xml.md, docs/design/ui-tile-tree.md). Reads the owner's
//! archives and loose files; prints counts, mended spots and trait values, never the
//! files' text.

use clap::Subcommand;
use fnv_ui::{Origin, Source, TileId, Ui, Value as UiValue};
use fnv_vfs::Vfs;
use serde_json::{json, Map, Value};
use std::{path::{Path, PathBuf}, sync::{Arc, Mutex}, collections::BTreeMap};
use fnv_ui::{expr::{Arg, Op, OpKind}, xml_cache::DocumentCache};

#[derive(Subcommand)]
pub enum UiCmd {
    /// Unfiltered UIO compatibility inspector; JSON diagnostics, no game writes.
    Inspector {
        #[command(flatten)]
        src: UiSourceArgs,
        /// Inspect one menu file instead of all discovered menus.
        #[arg(long)]
        menu: Option<String>,
        /// Number of menu builds (1–10), for cache/reload diagnostics.
        #[arg(long, default_value_t = 1)]
        repeat: u8,
        /// Record detailed XML trait replacements even if bDebugMode is off.
        #[arg(long)]
        debug: bool,
    },
    /// Every menu file under `menus\` built into the tree and worked out: tiles, traits,
    /// expressions, what the reader mended, includes not found (fnv.ui.menus/1).
    Menus {
        #[command(flatten)]
        src: UiSourceArgs,
    },
    /// One menu's tree with its traits' values (fnv.ui.tree/1).
    Tree {
        #[command(flatten)]
        src: UiSourceArgs,
        /// The menu file, e.g. `menus\main\hud_main_menu.xml`.
        #[arg(long)]
        menu: String,
        /// Only the subtree a path names, e.g. `HUDMainMenu/HitPoints`.
        #[arg(long)]
        at: Option<String>,
    },
    /// The tiles mods added to one menu that NVForever's tile renderer would draw over its
    /// own HUD (`Ui::mod_added_tiles`, `Ui::mod_tile_drawn`): injected and template tiles,
    /// and a loose replacement's tiles that the archived file does not have
    /// (fnv.ui.mod_tiles/1).
    ModTiles {
        #[command(flatten)]
        src: UiSourceArgs,
        /// The menu file, e.g. `menus\main\hud_main_menu.xml`.
        #[arg(long)]
        menu: String,
    },
}

#[derive(clap::Args)]
pub struct UiSourceArgs {
    /// The game's Data folder (its archives and loose files).
    #[arg(long)]
    data: PathBuf,
    /// A mod's folder laid over Data, e.g. an MO2 mod folder (repeatable; later ones win).
    #[arg(long)]
    overlay: Vec<PathBuf>,
    /// Active plugins for UIO ? conditions (repeatable). Without this flag, use all
    /// .esm/.esp files at the top level of Data and the overlay folders.
    #[arg(long)]
    plugin: Vec<String>,
    /// The view's size for `screen()` (width x height).
    #[arg(long, default_value = "1920x1080")]
    screen: String,
}

/// The VFS with loose overlay folders over it.
struct Files {
    vfs: Vfs,
    overlays: Vec<PathBuf>,
    paths: Vec<String>,
    cache: Option<Mutex<DocumentCache>>,
    plugins: Vec<String>,
}

impl Files {
    fn loose(&self, path: &str) -> Option<PathBuf> {
        let rel = path.replace('\\', "/");
        self.overlays.iter().rev().find_map(|d| find_ci(d, &rel))
    }
}

/// A file under `dir` by a relative path in any case.
fn find_ci(dir: &Path, rel: &str) -> Option<PathBuf> {
    let mut at = dir.to_path_buf();
    for part in rel.split('/').filter(|p| !p.is_empty()) {
        let exact = at.join(part);
        at = if exact.exists() {
            exact
        } else {
            std::fs::read_dir(&at)
                .ok()?
                .flatten()
                .map(|e| e.path())
                .find(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.eq_ignore_ascii_case(part)))?
        };
    }
    at.is_file().then_some(at)
}

impl Source for Files {
    fn list(&self, dir: &str) -> Vec<String> {
        let prefix = format!("{}\\", fnv_vfs::normalize(dir).trim_end_matches('\\'));
        self.paths.iter().filter(|p| p.starts_with(&prefix)).cloned().collect()
    }
    /// [design] An overlay's file, or a loose file of Data, as the game's `UiFiles`.
    fn is_loose(&self, path: &str) -> bool {
        self.loose(path).is_some() || self.vfs.source_of(path) == Some("loose")
    }

    fn read(&self, path: &str) -> Option<Vec<u8>> {
        if let Some(p) = self.loose(path) {
            return std::fs::read(p).ok();
        }
        self.vfs.read(path)?.ok()
    }

    fn parsed_doc(&self, path: &str) -> Option<Arc<fnv_ui::xml::Doc>> {
        let cache = self.cache.as_ref()?;
        let bytes = self.read(path);
        cache.lock().unwrap_or_else(|e| e.into_inner()).document(path, bytes)
    }

    /// [design] The archives alone: what an overlay's or Data's loose file replaced.
    fn read_archived(&self, path: &str) -> Option<Vec<u8>> {
        self.vfs.read_archived(path)?.ok()
    }
}

fn open(a: &UiSourceArgs) -> anyhow::Result<(Files, Ui)> {
    // [design] UI inspection has no load-order argument; discover available plugins,
    // with --plugin providing an explicit active set for disabled-plugin diagnostics.
    let mut plugins = a.plugin.clone();
    if plugins.is_empty() {
        for dir in std::iter::once(&a.data).chain(&a.overlay) {
            for entry in std::fs::read_dir(dir)?.flatten() {
                let path = entry.path();
                if path.is_file()
                    && path.extension().and_then(|s| s.to_str()).is_some_and(|s| s.eq_ignore_ascii_case("esm") || s.eq_ignore_ascii_case("esp"))
                {
                    plugins.push(entry.file_name().to_string_lossy().into_owned());
                }
            }
        }
        plugins.sort_by_key(|p| p.to_ascii_lowercase());
        plugins.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
        // [design] Keep the existing default masters' archive order ahead of mod plugins.
        plugins.sort_by_key(|p| fnv_vfs::DEFAULT_PLUGINS.iter().position(|d| d.eq_ignore_ascii_case(p)).unwrap_or(usize::MAX));
    }
    let vfs = Vfs::open_for_plugins(&a.data, &plugins)?;
    let mut paths = vfs.paths(|_| true);
    for dir in &a.overlay {
        overlay_paths(dir, dir, &mut paths)?;
    }
    paths.sort();
    paths.dedup();
    let files = Files { vfs, overlays: a.overlay.clone(), paths, cache: None, plugins: plugins.clone() };
    let mut ui = Ui::new();
    ui.configure_uio(&files, |name| plugins.iter().any(|p| p.eq_ignore_ascii_case(name)));
    ui.load_globals(&files);
    let (w, h) = a.screen.split_once(['x', 'X']).ok_or_else(|| anyhow::anyhow!("--screen: WxH"))?;
    let s = ui.screen();
    ui.set_trait(s, "width", UiValue::Num(w.trim().parse()?));
    ui.set_trait(s, "height", UiValue::Num(h.trim().parse()?));
    Ok((files, ui))
}

/// The menu files: the archives' and the overlays' `menus\*.xml` but the prefabs.
fn menu_files(files: &Files) -> Vec<String> {
    files.list("menus").into_iter().filter(|p| p.ends_with(".xml") && !p.starts_with("menus\\prefabs\\") && p != "menus\\globals.xml").collect()
}

fn overlay_paths(root: &Path, dir: &Path, paths: &mut Vec<String>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            overlay_paths(root, &path, paths)?;
        } else if entry.file_type()?.is_file() {
            paths.push(fnv_vfs::normalize(&path.strip_prefix(root).expect("overlay descendant").to_string_lossy()));
        }
    }
    Ok(())
}

fn uio_json(ui: &Ui) -> Value {
    let r = &ui.uio;
    let mut skipped = std::collections::BTreeMap::<&str, usize>::new();
    for d in &r.decisions {
        if d.applied == 0 {
            *skipped.entry(&d.reason).or_default() += 1;
        }
    }
    json!({ "read": r.read_count(), "entries": r.decisions.len(), "duplicates": r.duplicates,
        "applied": r.applied(), "skipped": r.decisions.len() - r.applied(), "skip_reasons": skipped,
        "warnings": r.warnings, "decisions": r.lines() })
}

fn counts(ui: &Ui, root: TileId) -> (usize, usize, usize) {
    let (mut tiles, mut traits, mut exprs) = (0, 0, 0);
    let mut stack = vec![root];
    while let Some(t) = stack.pop() {
        let tile = ui.tile(t);
        tiles += 1;
        traits += tile.traits.len();
        exprs += tile.traits.iter().filter(|tr| tr.expr.is_some()).count();
        stack.extend(tile.children.iter().copied());
    }
    (tiles, traits, exprs)
}

fn value_json(v: &UiValue) -> Value {
    match v {
        UiValue::Num(n) => json!(n),
        UiValue::Str(s) => json!(s),
        UiValue::Sym(s) => json!(format!("&{s};")),
    }
}

fn tree_json(ui: &Ui, t: TileId) -> Value {
    let tile = ui.tile(t);
    let mut traits = Map::new();
    for tr in &tile.traits {
        traits.insert(tr.name.clone(), value_json(&tr.value));
    }
    json!({
        "kind": tile.kind,
        "name": tile.name,
        "traits": traits,
        "templates": tile.templates.iter().map(|tp| tp.name.clone()).collect::<Vec<_>>(),
        "children": tile.children.iter().map(|&c| tree_json(ui, c)).collect::<Vec<_>>(),
    })
}

fn count_uio_ops(ops: &[Op], counts: &mut BTreeMap<&'static str, usize>) {
    for op in ops {
        let name = match op.kind {
            OpKind::Sqrt => "sqrt", OpKind::Pow => "pow", OpKind::Sin => "sin",
            OpKind::Cos => "cos", OpKind::Tan => "tan", OpKind::Asin => "asin",
            OpKind::Acos => "acos", OpKind::Atan => "atan", OpKind::Log => "log",
            OpKind::BitAnd => "land", OpKind::BitOr => "lor", OpKind::ShiftLeft => "shl",
            OpKind::ShiftRight => "shr", OpKind::BitTest => "bt", OpKind::Recipr => "recipr",
            OpKind::Neg => "neg", OpKind::Rand => "rand", _ => "",
        };
        if !name.is_empty() { *counts.entry(name).or_default() += 1; }
        if let Arg::Seq(nested) = &op.arg { count_uio_ops(nested, counts); }
    }
}

fn inspect_tree(ui: &Ui, root: TileId) -> Value {
    let mut ops = BTreeMap::new();
    let mut fonts = Vec::new();
    let mut duplicates = Vec::new();
    let mut stack = vec![root];
    while let Some(t) = stack.pop() {
        let tile = ui.tile(t);
        if !tile.live { continue; }
        for tr in &tile.traits {
            if let Some(expr) = &tr.expr { count_uio_ops(expr, &mut ops); }
        }
        let mut names = BTreeMap::<String, usize>::new();
        for &c in &tile.children {
            *names.entry(ui.tile(c).name.to_ascii_lowercase()).or_default() += 1;
        }
        for (name, count) in names.into_iter().filter(|(_, n)| *n > 1) {
            duplicates.push(json!({"parent": ui.path_of(t), "name": name, "count": count}));
        }
        if tile.kind.eq_ignore_ascii_case("text") {
            let origin = match &tile.origin {
                Origin::File { path, loose } => json!({"file": path, "loose": loose}),
                Origin::Injected => json!("injected"),
                Origin::Template => json!("template"),
                Origin::Code => json!("code"),
            };
            let trait_num = |name| tile.get(name).map(UiValue::num);
            let zoom = trait_num("zoom");
            fonts.push(json!({"tile": ui.path_of(t), "origin": origin, "font": trait_num("font"),
                "zoom": zoom, "invalid_zoom": zoom.is_some_and(|z| !z.is_finite() || z <= 0.0),
                "wrapwidth": trait_num("wrapwidth"), "zoom_override": trait_num("_UnfilteredUIOTextZoom"),
                "condition_mark": trait_num("_NVFZoomScaleText"),
                "mod_tile": ui.mod_tile_drawn(t, None)}));
        }
        stack.extend(tile.children.iter().rev().copied());
    }
    json!({"operators": ops, "font_metadata": fonts, "duplicate_siblings": duplicates})
}

/// Provenance uses exactly the same lookup as the source, without exposing
/// absolute paths or reading/exporting shadowed mod bytes.
fn source_candidates(files: &Files, path: &str) -> Vec<Value> {
    let path = fnv_vfs::normalize(path);
    let mut candidates = Vec::new();
    if let Some(source) = files.vfs.source_of(&path) {
        candidates.push(json!({"layer": "base", "source": source}));
    }
    let rel = path.replace('\\', "/");
    for (i, dir) in files.overlays.iter().enumerate() {
        if find_ci(dir, &rel).is_some() {
            candidates.push(json!({"layer": "overlay", "index": i + 1,
                "name": dir.file_name().map(|n| n.to_string_lossy())}));
        }
    }
    candidates
}

fn shadowed_ui_paths(files: &Files) -> Vec<Value> {
    let mut rows = Vec::new();
    for path in &files.paths {
        let relevant = (path.starts_with("menus\\") && path.ends_with(".xml"))
            || (path.starts_with("uio\\") && (path.ends_with(".txt") || path.ends_with(".ini")));
        if !relevant { continue; }
        let candidates = source_candidates(files, path);
        if candidates.len() > 1 {
            rows.push(json!({"path": path, "winner": candidates.last(), "candidates": candidates}));
        }
    }
    rows
}

fn inspector(src: &UiSourceArgs, menu: Option<&str>, repeat: u8, debug: bool) -> anyhow::Result<Value> {
    anyhow::ensure!((1..=10).contains(&repeat), "--repeat must be 1..10");
    let (mut files, mut ui) = open(src)?;
    let settings = files.read("uio/settings.ini").map(|b| fnv_ui::xml::decode(&b)).unwrap_or_default();
    files.cache = Some(Mutex::new(DocumentCache::new(&settings)));
    ui.uio.debug |= debug;
    let globals_warnings = std::mem::take(&mut ui.warnings);
    let paths = menu.map(|p| vec![p.to_owned()]).unwrap_or_else(|| menu_files(&files));
    let mut menus = Vec::new();
    for path in paths {
        let mut result = Value::Null;
        let mut warnings = Vec::new();
        for _ in 0..repeat {
            ui.warnings.clear();
            match ui.load_menu(&files, &path) {
                Ok(root) => {
                    ui.update();
                    result = inspect_tree(&ui, root);
                    result["menu"] = json!(ui.tile(root).name);
                }
                Err(e) => result = json!({"error": e}),
            }
            warnings.extend(ui.warnings.iter().cloned());
        }
        warnings.sort();
        warnings.dedup();
        result["file"] = json!(path);
        result["file_sources"] = json!(source_candidates(&files, &path));
        result["unknown_operator_warnings"] = json!(warnings.iter().filter(|w| w.contains("is no operator")).collect::<Vec<_>>());
        result["warnings"] = json!(warnings);
        menus.push(result);
    }
    let report = &ui.uio;
    let mut destinations = BTreeMap::<(String, Option<String>), Vec<usize>>::new();
    let mut decisions = Vec::new();
    for (i, d) in report.decisions.iter().enumerate() {
        let (kind, target) = match &d.entry.target {
            fnv_ui::uio::Target::Menu(n) => ("menu", n),
            fnv_ui::uio::Target::Prefab(n) => ("prefab", n),
        };
        if d.enabled {
            destinations.entry((format!("{kind}:{target}"), d.entry.tile.clone())).or_default().push(i);
        }
        let include = fnv_ui::tree::prefab_path(&d.entry.include);
        let observation = if !d.enabled { "disabled" }
            else if d.applied > 0 { "applied" }
            else if d.reason == "target missing" { "not_observed_in_scan" }
            else { "enabled_unapplied" };
        decisions.push(json!({"index": i, "list": d.entry.list, "line": d.entry.line,
            "list_sources": source_candidates(&files, &d.entry.list),
            "include_sources": source_candidates(&files, &include),
            "include": include, "target_kind": kind,
            "target": target, "tile": d.entry.tile, "condition": format!("{:?}", d.entry.condition),
            "enabled": d.enabled, "applications": d.applied, "reason": d.reason,
            "observation": observation}));
    }
    let overlaps: Vec<_> = destinations.into_iter().filter(|(_, v)| v.len() > 1)
        .map(|((target, tile), entries)| json!({"target": target, "tile": tile, "decisions": entries})).collect();
    let overwrites: Vec<_> = report.overwrites.iter().map(|e| json!({"tile": e.tile, "trait": e.trait_name})).collect();
    let cache = files.cache.as_ref().expect("inspector cache enabled").lock().unwrap_or_else(|e| e.into_inner()).stats();
    let operator_tags = ["sqrt", "pow", "sin", "cos", "tan", "asin", "acos", "atan", "log",
        "land", "lor", "shl", "shr", "bt", "recipr", "neg", "rand"];
    let catalog: Vec<_> = operator_tags.iter().map(|tag| json!({"tag": tag, "recognized": OpKind::from_tag(tag).is_some()})).collect();
    Ok(json!({"schema": "unfiltered.uio.inspector/1", "engine": "0.10.2", "repeat": repeat,
        "plugin_selection": if src.plugin.is_empty() { "inferred_from_files" } else { "explicit" },
        "active_plugin_names": files.plugins.iter().map(|p| p.rsplit(['/', '\\']).next().unwrap_or(p)).collect::<Vec<_>>(),
        "scan_scope": if menu.is_some() { "selected_menu" } else { "discovered_menus" },
        "shadowed_ui_paths": shadowed_ui_paths(&files),
        "debug": {"enabled": report.debug, "xml_replacements": overwrites, "omitted": report.dropped_overwrites},
        "registrations": {"read": report.read_count(), "duplicates": report.duplicates,
            "applied": report.applied(), "decisions": decisions, "warnings": report.warnings},
        "potential_overlaps": overlaps, "operator_catalog": catalog, "globals_warnings": globals_warnings,
        "menus": menus, "cache": {"hits": cache.hits, "misses": cache.misses, "invalidations": cache.invalidations,
            "bypasses": cache.bypasses, "evictions": cache.evictions, "oversize": cache.oversize,
            "documents": cache.documents, "accounted_bytes": cache.accounted_bytes, "excluded": cache.excluded},
        "limitations": ["loaded trees only; not all dormant templates", "font metadata is not rendered pixel validation",
            "overlaps and replacements are not necessarily errors", "cache statistics belong to this inspection, not the running game",
            "source candidates show the winning base VFS layer and explicit overlays, not all archive or MO2 layers",
            "not_observed_in_scan does not establish a missing target"]}))
}

pub fn run(cmd: UiCmd) -> anyhow::Result<Value> {
    match cmd {
        UiCmd::Inspector { src, menu, repeat, debug } => inspector(&src, menu.as_deref(), repeat, debug),
        UiCmd::Menus { src } => {
            let (files, mut ui) = open(&src)?;
            let globals_warnings = ui.warnings.len();
            let mut menus = Vec::new();
            for path in menu_files(&files) {
                ui.warnings.clear();
                match ui.load_menu(&files, &path) {
                    Ok(id) => {
                        let changed = ui.update();
                        let (tiles, traits, exprs) = counts(&ui, id);
                        menus.push(json!({
                            "file": path, "menu": ui.tile(id).name, "tiles": tiles, "traits": traits,
                            "expressions": exprs, "changed_on_update": changed,
                            "warnings": ui.warnings.clone(),
                        }));
                    }
                    Err(e) => menus.push(json!({ "file": path, "error": e, "warnings": ui.warnings.clone() })),
                }
            }
            let built = menus.iter().filter(|m| m.get("menu").is_some()).count();
            Ok(json!({ "schema": "fnv.ui.menus/1", "globals_warnings": globals_warnings, "built": built, "menus": menus, "uio": uio_json(&ui) }))
        }
        UiCmd::Tree { src, menu, at } => {
            let (files, mut ui) = open(&src)?;
            let id = ui.load_menu(&files, &menu).map_err(anyhow::Error::msg)?;
            ui.update();
            let root = match &at {
                Some(p) => ui.find_tile(p).ok_or_else(|| anyhow::anyhow!("{p}: no such tile"))?,
                None => id,
            };
            Ok(
                json!({ "schema": "fnv.ui.tree/1", "path": ui.path_of(root), "warnings": ui.warnings, "tree": tree_json(&ui, root), "uio": uio_json(&ui) }),
            )
        }
        UiCmd::ModTiles { src, menu } => {
            let (files, mut ui) = open(&src)?;
            let id = ui.load_menu(&files, &menu).map_err(anyhow::Error::msg)?;
            ui.update();
            let roots = ui.mod_added_tiles(id);
            // The archived file's names, only when a root is a loose file's [design].
            let loose = roots.iter().any(|&r| matches!(ui.tile(r).origin, Origin::File { .. }));
            let vanilla = loose.then(|| Ui::archived_name_paths(&files, &menu)).flatten();
            let mut total = 0;
            let rows: Vec<Value> = roots
                .iter()
                .map(|&r| {
                    let mut drawn = Vec::new();
                    let mut stack = vec![r];
                    while let Some(t) = stack.pop() {
                        let tile = ui.tile(t);
                        if !tile.live {
                            continue;
                        }
                        if ui.mod_tile_drawn(t, vanilla.as_ref()) {
                            drawn.push(ui.path_of(t));
                        }
                        stack.extend(tile.children.iter().rev().copied());
                    }
                    total += drawn.len();
                    let origin = match &ui.tile(r).origin {
                        Origin::File { path, loose } => json!({ "file": path, "loose": loose }),
                        Origin::Injected => json!("injected"),
                        Origin::Template => json!("template"),
                        Origin::Code => json!("code"),
                    };
                    json!({ "root": ui.path_of(r), "origin": origin, "drawn": drawn.len(), "tiles": drawn })
                })
                .collect();
            Ok(json!({
                "schema": "fnv.ui.mod_tiles/1", "menu": ui.tile(id).name, "loose_roots": loose,
                "vanilla_compared": vanilla.is_some(), "drawn": total, "roots": rows,
                "uio": uio_json(&ui),
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlays_supply_plugins_conditions_and_winning_lists() {
        // [design] Synthetic files in this worktree; plugin bytes are never parsed.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../target/ui-tool-uio-{}", std::process::id()));
        let data = root.join("Data");
        let overlay = root.join("mod");
        std::fs::create_dir_all(data.join("menus")).unwrap();
        std::fs::create_dir_all(overlay.join("UIO/Public")).unwrap();
        std::fs::create_dir_all(overlay.join("Menus/Prefabs")).unwrap();
        std::fs::write(data.join("menus/hud.xml"), "<menu name=\"HUDMainMenu\"/>").unwrap();
        std::fs::write(overlay.join("JustAssortedMods.esp"), []).unwrap();
        std::fs::write(overlay.join("UIO/Public/test.txt"), "probe.xml::HUDMainMenu\n?JustAssortedMods.esp && #probe.xml").unwrap();
        std::fs::write(overlay.join("Menus/Prefabs/probe.xml"), "<rect name=\"Probe\"/>").unwrap();
        let mut args = UiSourceArgs { data, overlay: vec![overlay.clone()], plugin: Vec::new(), screen: "800x600".into() };
        let (files, mut ui) = open(&args).unwrap();
        assert_eq!(files.list("UiO/PuBlIc"), ["uio\\public\\test.txt"]);
        ui.load_menu(&files, "menus/hud.xml").unwrap();
        let added = ui.find_tile("HUDMainMenu/Probe").unwrap();
        assert!(ui.mod_tile_drawn(added, None));
        assert_eq!(uio_json(&ui)["applied"], 1);
        args.plugin = vec!["FalloutNV.esm".into()];
        let (files, mut ui) = open(&args).unwrap();
        ui.load_menu(&files, "menus/hud.xml").unwrap();
        assert!(ui.find_tile("HUDMainMenu/Probe").is_none());
        assert_eq!(uio_json(&ui)["skip_reasons"]["condition false"], 1);
        // [design] Delete only the synthetic files and their now-empty directories.
        for path in [
            root.join("Data/menus/hud.xml"),
            overlay.join("JustAssortedMods.esp"),
            overlay.join("UIO/Public/test.txt"),
            overlay.join("Menus/Prefabs/probe.xml"),
        ] {
            std::fs::remove_file(path).unwrap();
        }
        for path in [
            root.join("Data/menus"),
            root.join("Data"),
            overlay.join("UIO/Public"),
            overlay.join("UIO"),
            overlay.join("Menus/Prefabs"),
            overlay.join("Menus"),
            overlay,
            root,
        ] {
            std::fs::remove_dir(path).unwrap();
        }
    }
}


#[cfg(test)]
mod unfiltered_inspector_tests {
    use super::*;
    #[test]
    fn inspector_reports_registered_overlaps_operators_fonts_and_cache() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../target/uio-inspector-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("menus/prefabs")).unwrap();
        std::fs::create_dir_all(dir.join("uio/public")).unwrap();
        std::fs::write(dir.join("menus/m.xml"), "<menu name='M'><text name='T'><font>3</font><zoom>75</zoom><_n><sqrt>81</sqrt><add><neg>2</neg></add></_n></text><rect name='Same'/><rect name='Same'/></menu>").unwrap();
        std::fs::write(dir.join("menus/prefabs/a.xml"), "<zoom>100</zoom>").unwrap();
        std::fs::write(dir.join("menus/prefabs/b.xml"), "<zoom>200</zoom>").unwrap();
        std::fs::write(dir.join("uio/public/list.txt"), "a.xml::M::T\ntrue\nb.xml::M::T\ntrue\na.xml::M::T\n!false").unwrap();
        std::fs::write(dir.join("uio/settings.ini"), "[General]\nbDebugMode=1\nsDoNotCache=menus/prefabs/b.xml").unwrap();
        let args = UiSourceArgs { data: dir.clone(), overlay: vec![], plugin: vec![], screen: "800x600".into() };
        let report = run(UiCmd::Inspector { src: args, menu: Some("menus/m.xml".into()), repeat: 2, debug: false }).unwrap();
        assert_eq!(report["schema"], "unfiltered.uio.inspector/1");
        assert_eq!(report["registrations"]["read"], 3);
        assert_eq!(report["registrations"]["duplicates"], 1);
        assert_eq!(report["potential_overlaps"].as_array().unwrap().len(), 1);
        assert_eq!(report["menus"][0]["operators"]["sqrt"], 1);
        assert_eq!(report["menus"][0]["operators"]["neg"], 1);
        assert_eq!(report["menus"][0]["font_metadata"][0]["zoom"], 200.0);
        assert_eq!(report["menus"][0]["duplicate_siblings"][0]["count"], 2);
        assert_eq!(report["debug"]["enabled"], true);
        assert!(report["debug"]["xml_replacements"].as_array().unwrap().len() >= 4);
        assert!(report["cache"]["hits"].as_u64().unwrap() >= 2);
        assert_eq!(report["cache"]["bypasses"], 2);
        std::fs::remove_dir_all(dir).unwrap();
    }
}


#[cfg(test)]
mod unfiltered_mod_audit_tests {
    use super::*;
    #[test]
    fn unfiltered_mod_audit_reports_winning_overlay_and_scan_scope() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../target/uio-mod-audit-{}", std::process::id()));
        let data = root.join("Data");
        let a = root.join("First");
        let b = root.join("Second");
        for dir in [&data, &a, &b] {
            std::fs::create_dir_all(dir.join("menus/prefabs")).unwrap();
            std::fs::create_dir_all(dir.join("uio/public")).unwrap();
        }
        std::fs::write(data.join("menus/globals.xml"), "<rect name='Strings'><_x>1</_x></rect>").unwrap();
        std::fs::write(data.join("menus/m.xml"), "<menu name='M'/>").unwrap();
        std::fs::write(a.join("uio/public/shared.txt"), "a.xml::M\ntrue").unwrap();
        std::fs::write(b.join("uio/public/shared.txt"), "b.xml::M\ntrue\nb.xml::Other\ntrue").unwrap();
        std::fs::write(a.join("menus/prefabs/b.xml"), "<rect name='Old'/>").unwrap();
        std::fs::write(b.join("menus/prefabs/B.XML"), "<rect name='Winner'/>").unwrap();
        let args = UiSourceArgs { data, overlay: vec![a,b], plugin: vec!["FalloutNV.esm".into()], screen: "800x600".into() };
        let report = inspector(&args, None, 1, false).unwrap();
        assert_eq!(report["menus"].as_array().unwrap().len(), 1);
        assert_eq!(report["menus"][0]["menu"], "M");
        assert_eq!(report["scan_scope"], "discovered_menus");
        assert_eq!(report["active_plugin_names"][0], "FalloutNV.esm");
        let shadowed = report["shadowed_ui_paths"].as_array().unwrap();
        assert_eq!(shadowed.len(), 2);
        for row in shadowed {
            assert_eq!(row["winner"]["index"], 2);
            assert_eq!(row["candidates"].as_array().unwrap().len(), 2);
        }
        let decisions = report["registrations"]["decisions"].as_array().unwrap();
        assert_eq!(decisions.len(), 2);
        assert_eq!(decisions[0]["observation"], "applied");
        assert_eq!(decisions[0]["list_sources"][1]["name"], "Second");
        assert_eq!(decisions[0]["include_sources"][1]["index"], 2);
        assert_eq!(decisions[1]["observation"], "not_observed_in_scan");
        let (files, mut ui) = open(&args).unwrap();
        ui.load_menu(&files, "menus/m.xml").unwrap();
        assert!(ui.find_tile("M/Winner").is_some());
        assert!(ui.find_tile("M/Old").is_none());
        std::fs::remove_dir_all(root).unwrap();
    }
}
