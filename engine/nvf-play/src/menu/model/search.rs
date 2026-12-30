//! Transient item-menu filtering (native-menu-search.md); input/publication is separate.
use super::{Category, FolderRow, Listing, MenuModel, Mode, Row, RowKey, Side};
use fnv_sim::forms::ItemKind;
use fnv_sim::{world::SimError, FormId, World};
use std::collections::BTreeMap;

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
    native_aid: BTreeMap<FormId, NativeFilter>,
    native_weapon: BTreeMap<super::Units, (f32,f32)>,
    native_loaded: bool,
    native_suspended: bool,
}

/// Explicit, unit-record columns; absent/invalid values always sort last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NativeColumn { Name, Weight, Value, Quantity, Condition, ValueWeight, Damage, Dps }
const COLUMNS: [NativeColumn; 8] = [NativeColumn::Name,NativeColumn::Weight,NativeColumn::Value,NativeColumn::Quantity,NativeColumn::Condition,NativeColumn::ValueWeight,NativeColumn::Damage,NativeColumn::Dps];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum NativeFilter { #[default] All, Books, Aid, Mods, Notes, Quest, Medicine, Chems, Food, Alcohol }
const FILTERS: [NativeFilter; 10] = [NativeFilter::All,NativeFilter::Books,NativeFilter::Aid,NativeFilter::Mods,NativeFilter::Notes,NativeFilter::Quest,NativeFilter::Medicine,NativeFilter::Chems,NativeFilter::Food,NativeFilter::Alcohol];
impl NativeFilter {
    pub(crate) fn for_category(category: Category) -> &'static [Self] {
        match category {
            Category::Aid => &[Self::All, Self::Aid, Self::Books, Self::Medicine, Self::Chems, Self::Food, Self::Alcohol],
            Category::Misc => &[Self::All, Self::Mods, Self::Notes, Self::Quest],
            _ => &[],
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self { Self::All=>"All",Self::Books=>"Skill publications",Self::Aid=>"Aid items",Self::Mods=>"Weapon mods",Self::Notes=>"Notes",Self::Quest=>"Quest items (Misc)",Self::Medicine=>"Medicine",Self::Chems=>"Chems",Self::Food=>"Food & drink",Self::Alcohol=>"Alcohol" }
    }
    fn matches(self, r: &Row, aid: &BTreeMap<FormId,NativeFilter>) -> bool {
        r.folder == Some(FolderRow::Back) || match self {
            Self::All=>true,Self::Books=>r.kind==Some(ItemKind::Book),Self::Aid=>r.kind==Some(ItemKind::Aid),
            Self::Mods=>r.kind==Some(ItemKind::ItemMod),Self::Notes=>r.kind==Some(ItemKind::Note),Self::Quest=>r.quest,
            Self::Medicine|Self::Chems|Self::Food|Self::Alcohol=>r.kind==Some(ItemKind::Aid) && aid.get(&r.item)==Some(&self),
        }
    }
}
fn category_index(category: Category) -> usize {
    Category::ORDER.iter().position(|&c| c==category).unwrap_or(0)
}
fn number(r: &Row, column: NativeColumn, weapons: &BTreeMap<super::Units,(f32,f32)>) -> Option<f64> {
    let v=match column {
        NativeColumn::Name=>None,
        NativeColumn::Damage=>weapons.get(&r.units()).map(|v| f64::from(v.0)),
        NativeColumn::Dps=>weapons.get(&r.units()).map(|v| f64::from(v.1)),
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
fn sort_native(rows: &mut [Row], column: NativeColumn, descending: bool, weapons: &BTreeMap<super::Units,(f32,f32)>) {
    // All folder rows stay ahead of items in their original relative order.
    rows.sort_by(|a,b| match (a.folder.is_some(),b.folder.is_some()) {
        (true,true)=>std::cmp::Ordering::Equal,
        (true,false)=>std::cmp::Ordering::Less,(false,true)=>std::cmp::Ordering::Greater,
        (false,false)=> {
            if column==NativeColumn::Name {
                let order=a.name.to_lowercase().cmp(&b.name.to_lowercase());
                if descending { order.reverse() } else { order }
            } else {
                compare_number(number(a,column,weapons),number(b,column,weapons),descending).then_with(|| a.name.cmp(&b.name))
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
        if let Some(category)=category.filter(|_|!self.native_suspended) {
            let filter=self.native_filters[category_index(category)];
            if filter!=NativeFilter::All { lists[Side::Player as usize].rows.retain(|r| filter.matches(r,&self.native_aid)); }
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
    pub(crate) fn native_loaded(&self) -> bool { self.search.native_loaded }
    pub(crate) fn native_suspended(&self) -> bool { self.search.native_suspended }
    /// The stock/XML inventory must not inherit hidden modern-only filtering or sorting.
    /// Keep the user's preferences in memory and on disk for re-entry into the preview.
    pub(crate) fn set_native_suspended(&mut self, world:&mut World<'_>, suspended:bool)->Result<bool,SimError> {
        if self.search.native_suspended==suspended || self.mode!=Mode::Inventory || self.quantity.is_some() {
            return Ok(false);
        }
        let old=self.search.native_suspended;
        self.search.native_suspended=suspended;
        self.search.changed=true;
        if let Err(e)=self.refresh(world) {
            self.search.native_suspended=old;
            return Err(e);
        }
        Ok(true)
    }
    pub(crate) fn native_preferences(&self) -> String {
        self.search.native_orders.iter().zip(self.search.native_filters).map(|(order,filter)| {
            let code=order.and_then(|(c,d)| COLUMNS.iter().position(|v| *v==c).map(|i| 1+i*2+usize::from(d))).unwrap_or(0);
            let f=FILTERS.iter().position(|v| *v==filter).unwrap_or(0);
            format!("{code} {f}\n")
        }).collect()
    }
    pub(crate) fn restore_native_preferences(&mut self, world: &mut World<'_>, text: &str) -> Result<(), SimError> {
        self.search.native_loaded=true;
        self.search.native_orders=[None;6];
        self.search.native_filters=[NativeFilter::All;6];
        for (i,line) in text.lines().take(6).enumerate() {
            let mut fields=line.split_whitespace();
            let (Some(order),Some(filter))=(fields.next().and_then(|v|v.parse::<usize>().ok()),fields.next().and_then(|v|v.parse::<usize>().ok())) else { continue; };
            if order>0 { self.search.native_orders[i]=COLUMNS.get((order-1)/2).map(|&c|(c,(order-1)%2==1)); }
            let category = Category::ORDER[i];
            if let Some(&filter) = FILTERS.get(filter).filter(|filter| NativeFilter::for_category(category).contains(filter)) {
                self.search.native_filters[i] = filter;
            }
        }
        self.search.changed=true;
        self.refresh(world)
    }
    /// Reuse decoded ingestible metadata; unknown records remain in All/Aid rather than guessed.
    pub(crate) fn set_native_aid_types(&mut self, game: &fnv_game::Game<'_>) {
        use fnv_game::services as svc;
        self.search.native_aid=game.data.ingestibles.keys().filter_map(|&id| {
            let f=match game.item_service(id)? {
                svc::FOOD=>NativeFilter::Food,svc::ALCOHOL=>NativeFilter::Alcohol,svc::STIMPAKS=>NativeFilter::Medicine,svc::CHEMS=>NativeFilter::Chems,_=>return None,
            };
            Some((id,f))
        }).collect();
    }
    pub(crate) fn set_native_weapon_figures(&mut self, figures: BTreeMap<super::Units,(f32,f32)>) {
        if self.search.native_weapon!=figures {
            self.search.native_weapon=figures;
            self.apply_native_order();
        }
    }
    pub(crate) fn native_weapon_figures(&self, row: &Row) -> Option<(f32,f32)> {
        self.search.native_weapon.get(&row.units()).copied()
    }
    pub(crate) fn native_order(&self) -> Option<(NativeColumn,bool)> {
        if self.search.native_suspended {return None;}
        self.search.native_orders[category_index(self.category[Side::Player as usize])]
    }
    pub(crate) fn native_filter(&self) -> NativeFilter {
        if self.search.native_suspended {return NativeFilter::All;}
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
        sort_native(&mut self.lists[i].rows,column,desc,&self.search.native_weapon);
        if let Some(at)=keep.and_then(|k| k.find(&self.lists[i].rows)) { self.selected[i]=at; }
        self.pointer_pick=false;
        self.ensure_visible(Side::Player);
    }
    pub(crate) fn set_native_filter(&mut self, world: &mut World<'_>, filter: NativeFilter) -> Result<bool, SearchError> {
        if self.quantity.is_some() { return Err(SearchError::QuantityOpen); }
        if self.mode!=Mode::Inventory { return Ok(false); }
        let category = self.category[Side::Player as usize];
        let index = category_index(category);
        let old_filter = self.search.native_filters[index];
        if old_filter == filter || !NativeFilter::for_category(category).contains(&filter) {
            return Ok(false);
        }
        self.search.native_filters[index] = filter;
        self.search.changed = true;
        self.pointer_pick = false;
        if let Err(error) = self.refresh(world) {
            self.search.native_filters[index] = old_filter;
            return Err(SearchError::Simulation(error));
        }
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
