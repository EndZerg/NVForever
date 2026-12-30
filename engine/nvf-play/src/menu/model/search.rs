//! Transient item-menu filtering (native-menu-search.md); input/publication is separate.
use super::{Category, FolderRow, Listing, MenuModel, Mode, Row, RowKey, Side};
use fnv_sim::forms::ItemKind;
use fnv_sim::{world::SimError, World};

/// Mapped input budget, not an original-game limit.
pub const MAX_SEARCH_CHARS: usize = 256;

#[derive(Clone, Debug, Default)]
pub(super) struct Search {
    text: String,
    needle: String,
    hidden: [usize; 2],
    changed: bool,
    native_orders: [Option<(NativeColumn, bool)>; 6],
    native_filters: [NativeFilter; 6],
}

/// Explicit, unit-record columns; absent/invalid values always sort last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NativeColumn { Name, Weight, Value, Quantity, Condition, ValueWeight }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum NativeFilter { #[default] All, Books, Aid, Mods, Notes, Quest }
impl NativeFilter {
    pub(crate) fn label(self) -> &'static str {
        match self { Self::All=>"All",Self::Books=>"Skill publications",Self::Aid=>"Aid items",Self::Mods=>"Weapon mods",Self::Notes=>"Notes",Self::Quest=>"Quest items (Misc)" }
    }
    fn matches(self, r: &Row) -> bool {
        r.folder == Some(FolderRow::Back) || match self {
            Self::All=>true,Self::Books=>r.kind==Some(ItemKind::Book),Self::Aid=>r.kind==Some(ItemKind::Aid),
            Self::Mods=>r.kind==Some(ItemKind::ItemMod),Self::Notes=>r.kind==Some(ItemKind::Note),Self::Quest=>r.quest,
        }
    }
}
fn category_index(category: Category) -> usize {
    Category::ORDER.iter().position(|&c| c==category).unwrap_or(0)
}
fn number(r: &Row, column: NativeColumn) -> Option<f64> {
    let v=match column {
        NativeColumn::Name=>None,
        NativeColumn::Weight=>r.weight.map(f64::from).filter(|v| *v>=0.0),
        NativeColumn::Value=>r.value.map(f64::from),
        NativeColumn::Quantity=>Some(f64::from(r.count)),
        NativeColumn::Condition=>r.condition.map(f64::from),
        NativeColumn::ValueWeight=>r.value.zip(r.weight).filter(|(_,w)| *w>0.0).map(|(v,w)| f64::from(v)/f64::from(w)),
    };
    v.filter(|v| v.is_finite())
}
fn compare_number(a: Option<f64>, b: Option<f64>, descending: bool) -> std::cmp::Ordering {
    match (a,b) {
        (Some(a),Some(b))=>if descending { b.total_cmp(&a) } else { a.total_cmp(&b) },
        (Some(_),None)=>std::cmp::Ordering::Less,(None,Some(_))=>std::cmp::Ordering::Greater,
        (None,None)=>std::cmp::Ordering::Equal,
    }
}
fn sort_native(rows: &mut [Row], column: NativeColumn, descending: bool) {
    // All folder rows stay ahead of items in their original relative order.
    rows.sort_by(|a,b| match (a.folder.is_some(),b.folder.is_some()) {
        (true,true)=>std::cmp::Ordering::Equal,
        (true,false)=>std::cmp::Ordering::Less,(false,true)=>std::cmp::Ordering::Greater,
        (false,false)=> {
            if column==NativeColumn::Name {
                let order=a.name.to_lowercase().cmp(&b.name.to_lowercase());
                if descending { order.reverse() } else { order }
            } else {
                compare_number(number(a,column),number(b,column),descending).then_with(|| a.name.cmp(&b.name))
            }
        }
    });
}
#[derive(Debug)]
pub enum SearchError {
    TooLong,
    QuantityOpen,
    Simulation(SimError),
}

impl std::fmt::Display for SearchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLong => write!(f, "search exceeds {MAX_SEARCH_CHARS} characters"),
            Self::QuantityOpen => f.write_str("close the quantity prompt before changing search"),
            Self::Simulation(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for SearchError {}

#[derive(Clone, Copy)]
pub(super) struct Selection {
    key: RowKey,
    bartered: bool,
    folder: Option<FolderRow>,
    live: bool,
}

impl Search {
    pub(super) fn capture(&self, model: &MenuModel, side: Side) -> Option<Selection> {
        if !self.changed && self.needle.is_empty() && self.native_orders.iter().all(Option::is_none) && self.native_filters.iter().all(|f| *f==NativeFilter::All) {
            return None;
        }
        let index = model.selected[side as usize];
        let rows = &model.list(side).rows;
        let row = rows.get(index)?;
        Some(Selection {
            key: RowKey::at(rows, index)?,
            bartered: row.bartered,
            folder: row.folder,
            live: row.live,
        })
    }

    pub(super) fn filter(&mut self, lists: &mut [Listing; 2], sides: &[Side], category: Option<Category>) {
        self.hidden = [0; 2];
        if !self.needle.is_empty() {
            for &side in sides {
                let rows = &mut lists[side as usize].rows;
                let before = rows.len();
                rows.retain(|row| row.folder == Some(FolderRow::Back) || row.name.to_lowercase().contains(&self.needle));
                self.hidden[side as usize] = before - rows.len();
            }
        }
        if let Some(category)=category {
            let filter=self.native_filters[category_index(category)];
            if filter!=NativeFilter::All { lists[Side::Player as usize].rows.retain(|r| filter.matches(r)); }
        }
        self.changed = false;
    }
}

impl Selection {
    pub(super) fn find(self, rows: &[Row]) -> Option<usize> {
        if matches!(self.folder, Some(FolderRow::Open(super::Folder::Ysi(_)))) {
            return rows.iter().position(|row| row.folder == self.folder);
        }
        let mut nth = 0;
        rows.iter().position(|row| {
            if row.units() != self.key.units
                || row.reference != self.key.reference
                || matches!(row.folder, Some(FolderRow::Open(super::Folder::Ysi(_))))
            {
                return false;
            }
            let at = nth;
            nth += 1;
            at == self.key.nth && row.bartered == self.bartered && row.folder == self.folder && row.live == self.live
        })
    }
}

impl MenuModel {
    pub(crate) fn native_order(&self) -> Option<(NativeColumn,bool)> {
        self.search.native_orders[category_index(self.category[Side::Player as usize])]
    }
    pub(crate) fn native_filter(&self) -> NativeFilter {
        self.search.native_filters[category_index(self.category[Side::Player as usize])]
    }
    pub(crate) fn set_native_order(&mut self, column: NativeColumn) {
        if self.mode!=Mode::Inventory || self.quantity.is_some() { return; }
        let index=category_index(self.category[Side::Player as usize]);
        let desc=match self.search.native_orders[index] { Some((old,desc)) if old==column=>!desc, _=>column!=NativeColumn::Name };
        self.search.native_orders[index]=Some((column,desc));
        self.apply_native_order();
    }
    pub(super) fn apply_native_order(&mut self) {
        if self.mode!=Mode::Inventory { return; }
        let Some((column,desc))=self.native_order() else { return; };
        let i=Side::Player as usize;
        let keep=self.search.capture(self,Side::Player);
        sort_native(&mut self.lists[i].rows,column,desc);
        if let Some(at)=keep.and_then(|k| k.find(&self.lists[i].rows)) { self.selected[i]=at; }
        self.pointer_pick=false;
        self.ensure_visible(Side::Player);
    }
    pub(crate) fn set_native_filter(&mut self, world: &mut World<'_>, filter: NativeFilter) -> Result<bool, SearchError> {
        if self.quantity.is_some() { return Err(SearchError::QuantityOpen); }
        if self.mode!=Mode::Inventory { return Ok(false); }
        let index=category_index(self.category[Side::Player as usize]);
        if self.search.native_filters[index]==filter { return Ok(false); }
        self.search.native_filters[index]=filter;
        self.search.changed=true;
        self.pointer_pick=false;
        self.refresh(world).map_err(SearchError::Simulation)?;
        Ok(true)
    }
    pub fn search_text(&self) -> &str {
        &self.search.text
    }

    /// Additional rows hidden by search, separate from existing category counts.
    pub fn search_hidden(&self, side: Side) -> usize {
        self.search.hidden[side as usize]
    }

    /// Rebuild through the existing inventory/barter consumer, then filter shown rows.
    pub fn set_search(&mut self, world: &mut World<'_>, text: &str) -> Result<bool, SearchError> {
        if text.chars().count() > MAX_SEARCH_CHARS {
            return Err(SearchError::TooLong);
        }
        if self.search.text == text {
            return Ok(false);
        }
        if self.quantity.is_some() {
            return Err(SearchError::QuantityOpen);
        }
        self.search.text = text.to_string();
        self.search.needle = text.to_lowercase();
        self.search.changed = true;
        self.pointer_pick = false;
        self.refresh(world).map_err(SearchError::Simulation)?;
        Ok(true)
    }
}

#[cfg(test)]
#[test]
fn unfiltered_inventory_missing_numbers_always_last() {
    use std::cmp::Ordering;
    for descending in [false,true] {
        assert_eq!(compare_number(None,Some(3.0),descending),Ordering::Greater);
        assert_eq!(compare_number(Some(3.0),None,descending),Ordering::Less);
    }
    assert_eq!(compare_number(Some(1.0),Some(2.0),true),Ordering::Greater);
}
