//! Opt-in native Modern Workbench first slice: actual station recipes, verified
//! WMI compatibility search, native input/quantity/transaction path.
//! Salvage and Repair own separate exact-instance inventory views.
use super::{at, recipe_window, spawn_prompt, text, wrapped, RecipeButton, RecipeLook, RecipeMenu, RecipeRoot, View};
use crate::unfiltered_ui::{INK, PANEL, TRACK};
use crate::ui_pointer::{Button, PointerState};
use bevy::input::{ButtonState, keyboard::KeyboardInput};
use bevy::prelude::*;
use fnv_game::crafting::RecipeDef;
use fnv_sim::{FormId, forms::FormStore};
use nvf_assets::GameData;
use std::collections::{BTreeMap,BTreeSet};
use super::unfiltered_salvage as salvage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tab { Weapons, Ammo, Gear, Repair, Salvage }
impl Tab {
    const ALL: [Self; 5] = [Self::Weapons, Self::Ammo, Self::Gear, Self::Repair, Self::Salvage];
    fn name(self) -> &'static str {
        match self { Self::Weapons => "Weapons", Self::Ammo => "Ammo", Self::Gear => "Gear",
            Self::Repair => "Repair", Self::Salvage => "Salvage" }
    }
    fn enabled(self) -> bool { true }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum AmmoMode { #[default] Manufacture, Breakdown }

pub(super) fn ammo_mode(recipe: &RecipeDef, sig: impl Fn(FormId) -> Option<[u8;4]>) -> Option<AmmoMode> {
    let output_ammo = recipe.outputs.iter().any(|(id,n)| *n > 0 && sig(*id) == Some(*b"AMMO"));
    if output_ammo { return Some(AmmoMode::Manufacture); }
    let mut positive = recipe.ingredients.iter().filter(|(_,n)| *n > 0);
    let input_ammo = positive.next().is_some_and(|(id,_)| sig(*id) == Some(*b"AMMO")) && positive.next().is_none();
    (input_ammo && recipe.outputs.iter().any(|(_,n)| *n > 0)).then_some(AmmoMode::Breakdown)
}

#[derive(Clone, Debug, PartialEq)]
struct SalvageRow {
    selection:salvage::Selection,
    owned:u32,
    name:String,
    icon:Option<String>,
    value:Option<i32>,
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
enum SalvageSort {#[default] Name,Condition,Value}
impl SalvageSort {
    fn next(self)->Self {match self{Self::Name=>Self::Condition,Self::Condition=>Self::Value,Self::Value=>Self::Name}}
    fn label(self)->&'static str {match self{Self::Name=>"Name",Self::Condition=>"CND",Self::Value=>"Value"}}
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
enum SalvageCategory {#[default] All,Weapons,Armor,Junk,Mods}
impl SalvageCategory {
    fn next(self)->Self {match self{Self::All=>Self::Weapons,Self::Weapons=>Self::Armor,Self::Armor=>Self::Junk,Self::Junk=>Self::Mods,Self::Mods=>Self::All}}
    fn label(self)->&'static str {match self{Self::All=>"All",Self::Weapons=>"Weapons",Self::Armor=>"Armor",Self::Junk=>"Junk",Self::Mods=>"Mods"}}
    fn accepts(self,sig:Option<[u8;4]>)->bool {match self{
        Self::All=>true,Self::Weapons=>sig==Some(*b"WEAP"),Self::Armor=>sig==Some(*b"ARMO"),
        Self::Junk=>sig==Some(*b"MISC"),Self::Mods=>sig==Some(*b"IMOD")
    }}
}
#[derive(Clone, Debug, Default, PartialEq)]
struct SalvageView {
    rows:Vec<SalvageRow>,
    selected:Option<salvage::Selection>,
    page:usize,
    preview:Option<salvage::PlayerPreview>,
    recovered:Vec<(String,u32)>,
    message:String,
    armed:bool,
    missing:usize,
    batch:Vec<salvage::Selection>,
    batch_labels:Vec<String>,
    review_page:usize,
    reviewed:usize,
    sort:SalvageSort,
    category:SalvageCategory,
    value_audit:Option<(u64,u64)>,
}
impl SalvageView {
    fn plan(&self)->Vec<salvage::Selection> {
        if self.batch.is_empty(){self.selected.into_iter().collect()}else{self.batch.clone()}
    }
    fn review_lines(&self)->Vec<String>{
        let mut lines=vec!["Items to dismantle".into()];
        lines.extend(self.batch_labels.iter().cloned());
        lines.push("Total recovery (materials and returned mods)".into());
        lines.extend(self.recovered.iter().map(|(name,n)|format!("{name}  +{n}")));
        lines
    }
    fn review_pages(&self)->usize {self.review_lines().len().div_ceil(REVIEW_ROWS).max(1)}
    fn review_complete(&self)->bool {self.reviewed>=self.review_pages() && self.review_page+1==self.review_pages()}
}
fn same_group(a:salvage::Selection,b:salvage::Selection)->bool {
    a.item==b.item && a.extra==b.extra
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Snapshot {
    pub(super) active: bool,
    tab: Option<Tab>,
    ammo_mode: AmmoMode,
    query: String,
    editing: bool,
    pub(super) detail_page:usize,
    salvage:SalvageView,
    salvage_allowed:bool,
    repair_allowed:bool,
    repair:RepairView,
}

/// Explicit, locally authored list of standard-ammo recipes. No keyword/name
/// classification: the exact winning recipe must remain unchanged after loading.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SkillPolicy {
    basic_recipes: Vec<super::unfiltered_salvage::StableRecord>,
}
impl SkillPolicy {
    fn resolve(self,lo:&fnv_esm::LoadOrder<'_>,data:&fnv_game::data::GameData)->Option<BTreeMap<FormId,RecipeDef>> {
        let mut basic=BTreeMap::new();
        for record in self.basic_recipes {
            let (id,sig)=record.resolve(lo)?;
            if sig != *b"RCPE" { return None; }
            let recipe=super::normalize_modern_recipe(data.recipe(id)?)?;
            if ammo_mode(&recipe,|id|data.sig(id))!=Some(AmmoMode::Manufacture)
                || !supported_ammo(&recipe,|id|data.sig(id)) { return None; }
            if basic.insert(id,recipe).is_some() {return None;}
        }
        Some(basic)
    }
}

#[derive(Default)]
pub(super) struct Filter {
    pub(super) snapshot: Snapshot,
    pub(super) consumed: bool,
    // Pin the exact normalized definition while the quantity prompt is open.
    pub(super) quantity_recipe: Option<RecipeDef>,
    aliases: BTreeMap<FormId, Vec<String>>,
    basic_recipes: BTreeMap<FormId,RecipeDef>,
    families:BTreeMap<FormId,FormId>,
    index_ready:bool,
    catalog:Option<salvage::ResolvedCatalog>,
    catalog_error:Option<salvage::Error>,
    armed:Option<(Vec<salvage::Selection>,salvage::PlayerPreview)>,
    salvage_notice:String,
}
impl Filter {
    pub(super) fn editing(&self) -> bool { self.snapshot.editing }
    pub(super) fn salvage_tab(&self)->bool { self.snapshot.active && self.snapshot.tab==Some(Tab::Salvage) }
    pub(super) fn repair_tab(&self)->bool {self.snapshot.active && self.snapshot.tab==Some(Tab::Repair)}
    pub(super) fn inventory_tab(&self)->bool {self.salvage_tab() || self.repair_tab()}
    pub(super) fn ammo_tab(&self)->bool { self.snapshot.active && self.snapshot.tab==Some(Tab::Ammo) }

    /// Exact ammo variant -> unique loaded weapon NAM0 family; ambiguous
    /// membership stays a singleton, never a guessed caliber.
    pub(super) fn family(&self,recipe:&RecipeDef,forms:&FormStore)->Option<FormId> {
        let mode=ammo_mode(recipe,|id|forms.sig(id))?;
        let parts=if mode==AmmoMode::Manufacture {&recipe.outputs} else {&recipe.ingredients};
        let mut ids=parts.iter().filter(|(id,n)|*n>0 && forms.sig(*id)==Some(*b"AMMO")).map(|(id,_)|*id);
        let id=ids.next()?;
        if ids.any(|other|other!=id) {return None;}
        Some(self.families.get(&id).copied().unwrap_or(id))
    }
    pub(super) fn family_label(&self,id:FormId,forms:&FormStore)->String {
        forms.get(id).and_then(|b|b.name.clone().filter(|n|!n.is_empty()).or_else(||b.edid.clone()))
            .unwrap_or_else(||format!("{id}"))
    }

    fn load_skill_policy(&mut self,play:&crate::PlayData,assets:&GameData,data:&fnv_game::data::GameData) {
        self.basic_recipes.clear();
        let Some(bytes)=assets.read_at_most("unfiltered\\ammo-skill-policy.json",1024*1024,1024*1024) else {return;};
        let rules=bytes.ok().and_then(|b|serde_json::from_slice::<SkillPolicy>(&b).ok())
            .and_then(|policy|policy.resolve(play.lo,data));
        if let Some(rules)=rules { self.basic_recipes=rules; }
        else {warn!("Unfiltered: invalid ammo skill policy, preserving all authored skill requirements");}
    }

    /// Chapter 3.7 C. Only explicit basic manufacture entries get the skill
    /// override; CTDA/perk/quest conditions and all quantities remain untouched.
    pub(super) fn apply_skill(&self,mut recipe:RecipeDef)->RecipeDef {
        if self.snapshot.active && self.basic_recipes.get(&recipe.form)==Some(&recipe) {
            recipe.skill=None;
        }
        recipe
    }

    /// The winning WMI1–3 records explicitly link these mods and weapons.
    /// No caliber/name-only inference is accepted as compatibility.
    pub(super) fn rebuild(&mut self, forms: &FormStore, data: Option<&fnv_game::data::GameData>) {
        self.aliases.clear();
        self.families.clear();
        self.index_ready=false;
        let mut memberships:BTreeMap<FormId,BTreeSet<FormId>>=BTreeMap::new();
        if self.snapshot.query.is_empty() && !self.ammo_tab() { return; }
        for (&id, base) in &forms.bases {
            if &base.sig != b"WEAP" { continue; }
            let Some(item) = forms.item(id) else { continue; };
            let Some(weapon) = item.weapon_traits.as_ref() else { continue; };
            let Some(form) = forms.get(id) else { continue; };
            let mut names: Vec<String> = form.name.iter().chain(form.edid.iter()).cloned().collect();
            // Use explicit NAM0 links and actual FLST members, never guessed caliber.
            if let Some(ammo) = weapon.ammo {
                let root=ammo;
                let mut pending = vec![ammo];
                let mut seen = std::collections::BTreeSet::new();
                while let Some(ammo) = pending.pop() {
                    if !seen.insert(ammo) { continue; }
                    match forms.sig(ammo).as_ref() {
                        Some(b"AMMO") => {
                            if forms.sig(root)==Some(*b"FLST") {memberships.entry(ammo).or_default().insert(root);}
                            if let Some(ammo_form) = forms.get(ammo) {
                                let ammo_names: Vec<_> = ammo_form.name.iter().chain(ammo_form.edid.iter()).cloned().collect();
                                names.extend(ammo_names);
                                self.aliases.entry(ammo).or_default().extend(form.name.iter().chain(form.edid.iter()).cloned());
                            }
                        }
                        Some(b"FLST") => if let Some(list) = data.and_then(|d| d.form_lists.get(&ammo)) {
                            pending.extend(list.iter().copied());
                        },
                        _ => {}
                    }
                }
            }
            for modification in weapon.mods.iter().flatten() {
                if forms.sig(*modification) == Some(*b"IMOD") {
                    self.aliases.entry(*modification).or_default().extend(names.iter().cloned());
                }
            }
        }
        self.families=unique_families(memberships);
        self.index_ready=true;
    }

    /// The static load-order index is reused while typing. Explicit script
    /// refresh still rebuilds it through refresh_open.
    fn ensure_index(&mut self,forms:&FormStore,data:Option<&fnv_game::data::GameData>){
        if !self.index_ready && (!self.snapshot.query.is_empty() || self.ammo_tab()) {
            self.rebuild(forms,data);
        }
    }

    pub(super) fn matches(&self, recipe: &RecipeDef, forms: &FormStore) -> bool {
        if !self.snapshot.active { return true; }
        if self.inventory_tab() {return false;}
        if let Some(tab) = self.snapshot.tab {
            if tab == Tab::Ammo {
                if ammo_mode(recipe, |id| forms.sig(id)) != Some(self.snapshot.ammo_mode) { return false; }
            } else if ammo_mode(recipe,|id|forms.sig(id)).is_some()
                || !recipe.outputs.iter().any(|(id,n)|*n>0 && output_tab(forms.sig(*id))==Some(tab)) {return false;}
        }
        let query = self.snapshot.query.trim();
        if query.is_empty() { return true; }
        let mut words = vec![recipe.name.clone()];
        let parts = if self.snapshot.tab == Some(Tab::Ammo) && self.snapshot.ammo_mode == AmmoMode::Breakdown { &recipe.ingredients } else { &recipe.outputs };
        for (id, _) in parts {
            if let Some(form) = forms.get(*id) {
                words.extend(form.name.iter().chain(form.edid.iter()).cloned());
            }
            if let Some(aliases) = self.aliases.get(id) { words.extend(aliases.iter().cloned()); }
        }
        search_matches(query, &words)
    }
}

fn unique_families(memberships:BTreeMap<FormId,BTreeSet<FormId>>)->BTreeMap<FormId,FormId> {
    memberships.into_iter().filter_map(|(id,lists)| {
        if lists.len()==1 {lists.into_iter().next().map(|list|(id,list))} else {None}
    }).collect()
}

/// Only these two observed top-level RCCT categories participate in 3.8 B.
/// A missing or ambiguous name disables cross-station expansion; no guessed IDs.
pub(super) fn counterpart_category(
    categories: &std::collections::HashMap<FormId,fnv_game::crafting::RecipeCategoryDef>,
    current: FormId,
) -> Option<FormId> {
    let unique = |name: &str| {
        let mut matches = categories.iter().filter(|(_,c)| !c.subcategory && c.name.eq_ignore_ascii_case(name));
        let id = *matches.next()?.0;
        matches.next().is_none().then_some(id)
    };
    let workbench = unique("Workbench")?;
    let reloading = unique("Reloading Bench")?;
    if current == workbench { Some(reloading) }
    else if current == reloading { Some(workbench) }
    else { None }
}

/// Restricted native ammo transaction: only concrete AMMO/MISC records and
/// plain inventory groups. Other record kinds need their own transaction path.
pub(super) fn supported_ammo(recipe: &RecipeDef, sig: impl Fn(FormId)->Option<[u8;4]>) -> bool {
    ammo_mode(recipe,&sig).is_some()
        && recipe.ingredients.iter().any(|(_,n)| *n > 0)
        && recipe.outputs.iter().any(|(_,n)| *n > 0)
        && recipe.ingredients.iter().chain(&recipe.outputs)
            .filter(|(_,n)| *n > 0)
            .all(|(id,_)| matches!(sig(*id).as_ref(),Some(b"AMMO"|b"MISC")))
}

fn output_tab(sig: Option<[u8; 4]>) -> Option<Tab> {
    match sig.as_ref() {
        Some(b"WEAP" | b"IMOD") => Some(Tab::Weapons),
        Some(b"AMMO") => Some(Tab::Ammo),
        Some(b"ARMO" | b"MISC" | b"ALCH" | b"BOOK") => Some(Tab::Gear),
        _ => None,
    }
}

fn normalize(value: &str) -> String {
    value.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}
fn inventory_search(query:&str,name:&str,forms:&FormStore,id:FormId)->bool {
    let mut names=vec![name.to_owned()];
    if let Some(form)=forms.get(id){names.extend(form.name.iter().chain(form.edid.iter()).cloned());}
    search_matches(query,&names)
}
fn search_matches(query: &str, values: &[String]) -> bool {
    let hay: Vec<_> = values.iter().map(|s| normalize(s)).collect();
    query.split_whitespace().map(normalize).filter(|s| !s.is_empty())
        .all(|q| hay.iter().any(|s| s.contains(&q)))
}

#[derive(Component,Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum ModernButton { Search, Clear, Reset, Tab(Tab), AmmoMode(AmmoMode), DetailPage(i32),
    SalvageRow(usize), SalvagePage(i32), SalvageAmount(i32), SalvageMax, SalvageQueue, SalvageRemove, SalvageClear, SalvageArm, SalvageConfirm, SalvageCancel, SalvageReview(i32), SalvageSort, SalvageCategory, RepairTarget(usize), RepairDonor(usize), RepairPage(i32), RepairDonorPage(i32), RepairApply }

const SALVAGE_PAGE:usize=7;
const REVIEW_ROWS:usize=8;

fn adjacent(current:Option<usize>,len:usize,by:i32)->Option<usize>{
    if len==0{return None;}
    Some(current.map_or(if by<0{len-1}else{0},|i|i.saturating_add_signed(by as isize).min(len-1)))
}

/// Navigation only. Keyboard movement never confirms a destructive operation.
/// Physical confirmation remains a separate explicit button.
fn inventory_key_action(s:&Snapshot,key:KeyCode)->Option<ModernButton>{
    let step=match key{
        KeyCode::ArrowUp|KeyCode::ArrowLeft|KeyCode::PageUp=>-1,
        KeyCode::ArrowDown|KeyCode::ArrowRight|KeyCode::PageDown=>1,
        _=>return None,
    };
    match s.tab{
        Some(Tab::Salvage) if s.salvage.armed=>Some(ModernButton::SalvageReview(step)),
        Some(Tab::Salvage)=>{
            if matches!(key,KeyCode::PageUp|KeyCode::PageDown|KeyCode::ArrowLeft|KeyCode::ArrowRight){
                return Some(ModernButton::SalvagePage(step));
            }
            let current=s.salvage.selected.and_then(|selected|s.salvage.rows.iter().position(|row|same_group(selected,row.selection)));
            adjacent(current,s.salvage.rows.len(),step).map(ModernButton::SalvageRow)
        }
        Some(Tab::Repair)=>{
            if matches!(key,KeyCode::PageUp|KeyCode::PageDown){return Some(ModernButton::RepairPage(step));}
            if matches!(key,KeyCode::ArrowLeft|KeyCode::ArrowRight){
                let offer=s.repair.offer.as_ref()?;
                let current=s.repair.donor.as_ref().and_then(|d|offer.parts.iter().position(|p|p==d));
                return adjacent(current,offer.parts.len(),step).map(ModernButton::RepairDonor);
            }
            let current=s.repair.target.and_then(|target|s.repair.rows.iter().position(|row|same_group(target,row.selection)));
            adjacent(current,s.repair.rows.len(),step).map(ModernButton::RepairTarget)
        }
        _=>None,
    }
}

#[derive(Clone,Debug,Default,PartialEq)]
struct RepairView {
    rows:Vec<SalvageRow>,
    target:Option<salvage::Selection>,
    offer:Option<crate::pipboy::repair::Offer>,
    donor:Option<crate::pipboy::repair::Part>,
    skill:f32,
    need:u32,
    result:Option<f32>,
    page:usize,
    donor_page:usize,
    message:String,
}
impl RepairView {
    fn ready(&self)->bool {self.result.is_some() && self.skill>=self.need as f32}
}
fn safe_repair_record(game:&fnv_game::Game<'_>,id:FormId)->bool {
    !id.is_dynamic() && !game.world.is_quest_item(id) && !game.world.effective_non_playable(id)
        && game.world.item_override(id).is_none() && game.world.equip_lock(FormId::PLAYER_REF,id).is_none()
        && game.data.script_of_base(id).is_none()
        && game.world.forms.get(id).is_some_and(|b|b.script.is_none())
        && game.world.resolve_item(id).is_some_and(|it|!it.cant_drop)
}
fn safe_repair_extra(extra:fnv_sim::inventory::Extra)->bool {
    !extra.live && extra.owner.is_none() && extra.magazine.is_none_or(|n|n==0)
        && extra.condition.is_none_or(|c|c.is_finite() && (0.0..=1.0).contains(&c))
}
/// Consume a donor and change exactly one target on a private candidate.
/// Never consume an ambiguous unit, an equipped donor or an installed mod.
fn repair_candidate(inv:&fnv_sim::Inventory,target:salvage::Selection,donor:&crate::pipboy::repair::Part,to:f32)->Option<fnv_sim::Inventory> {
    if target.quantity!=1 || !safe_repair_extra(target.extra) || !safe_repair_extra(donor.extra) || donor.extra.equipped
        || donor.extra.mods!=0 || !to.is_finite() || to<=target.extra.condition_or_whole() || to>1.0 {return None;}
    let mut after=inv.clone();
    let removed=after.take_at(donor.item,1,fnv_sim::Pick::row(donor.extra.condition,donor.extra.mods));
    if removed.as_slice()!=[(donor.extra,1)] {return None;}
    after.set_condition_one(target.item,target.extra,to).then_some(after)
}

fn repair_view(previous:&RepairView,query:&str,game:&mut fnv_game::Game<'_>,hotkeys:&crate::hotkeys::Hotkeys,
    combat:Option<&crate::combat::Combat>,action:Option<ModernButton>)->RepairView {
    use crate::pipboy::repair as native;
    use fnv_game::repair::{MergeSettings,SHOWN_FULL};
    let mut target=previous.target;
    let mut donor=previous.donor.clone();
    let mut page=previous.page;
    let mut donor_page=previous.donor_page;
    match action {
        Some(ModernButton::RepairTarget(index))=>{target=previous.rows.get(index).map(|r|r.selection);page=index/SALVAGE_PAGE;donor=None;donor_page=0;}
        Some(ModernButton::RepairDonor(index))=>{donor=previous.offer.as_ref().and_then(|o|o.parts.get(index)).cloned();donor_page=index/5;}
        Some(ModernButton::RepairPage(by))=>page=page.saturating_add_signed(by as isize),
        Some(ModernButton::RepairDonorPage(by))=>donor_page=donor_page.saturating_add_signed(by as isize),
        _=>{}
    }
    let skill=fnv_game::functions::actor_value_capped(game,FormId::PLAYER_REF,fnv_game::actor_values::REPAIR) as f32;
    let mut view=RepairView {skill,..Default::default()};
    if game.tweaks.repair_at_workbench && !game.at_workbench(){view.message="Workbench requirement not met".into();return view;}
    let Ok(inv)=game.world.inspect_inventory(FormId::PLAYER_REF) else {view.message="Inventory unavailable".into();return view;};
    let groups:Vec<_>=inv.groups().collect();
    for &(id,extra,count) in &groups {
        if count<=0 || extra.condition_or_whole()>=SHOWN_FULL || !safe_repair_extra(extra) || !safe_repair_record(game,id) {continue;}
        let Some(item)=game.world.resolve_item(id) else {continue;};
        if !matches!(item.kind,fnv_sim::forms::ItemKind::Weapon|fnv_sim::forms::ItemKind::Armor) || item.health.is_none_or(|h|h<=0){continue;}
        let name=crate::menu::model::display_name(&game.world,id);
        if inventory_search(query,&name,game.world.forms,id){
            view.rows.push(SalvageRow {selection:salvage::Selection {item:id,extra,quantity:1},owned:count as u32,name,icon:item.icon.clone(),value:item.value});
        }
    }
    view.rows.sort_by(|a,b|a.name.cmp(&b.name).then(a.selection.item.cmp(&b.selection.item)));
    view.page=page.min(view.rows.len().saturating_sub(1)/SALVAGE_PAGE);
    let Some(target)=target.filter(|s|view.rows.iter().any(|r|same_group(r.selection,*s))) else{return view;};
    view.target=Some(target);
    let list=game.player_repair_list(target.item,groups.iter().map(|g|g.0));
    let Some(mut offer)=native::offer(&groups,&game.world,&list,target.item,fnv_sim::Pick::row(target.extra.condition,target.extra.mods),target.extra.equipped)
        .filter(|o|o.extra==target.extra) else {view.message="Ambiguous target".into();return view;};
    if game.tweaks.repair_kits_in_list {
        offer=native::with_kits(offer,&groups,&game.world,&|id|game.is_weapon_repair_kit(id));
    }
    offer.parts.retain(|p|safe_repair_record(game,p.item) && safe_repair_extra(p.extra) && !p.extra.equipped && p.extra.mods==0
        && !hotkeys.0.iter().flatten().any(|slot|slot.item==p.item.0));
    // Keep native sort tweaks; no new material or skill economics.
    if game.tweaks.repair_same_first || game.tweaks.repair_low_first {
        offer.parts.sort_by(|a,b|{
            let same=(game.tweaks.repair_same_first && a.item!=target.item).cmp(&(game.tweaks.repair_same_first && b.item!=target.item));
            same.then_with(||if game.tweaks.repair_low_first {a.condition.total_cmp(&b.condition).then(a.name.cmp(&b.name))}
                else {a.name.cmp(&b.name).then(b.condition.total_cmp(&a.condition))})
        });
    }
    if game.tweaks.repair_needs_weapon_skill && game.world.forms.sig(target.item)==Some(*b"WEAP"){
        let Some(weapon)=combat.and_then(|c|c.forms.weapons.get(&target.item)) else {view.message="Weapon skill requirement unavailable".into();return view;};
        view.need=weapon.skill_req;
    }
    view.donor_page=donor_page.min(offer.parts.len().saturating_sub(1)/5);
    view.donor=donor.filter(|d|offer.parts.contains(d));
    if let Some(part)=view.donor.as_ref(){
        let settings=MergeSettings::from_settings(|n|game.world.forms.setting_f32(n));
        let to=if part.kit {fnv_game::repair::kit_condition(offer.condition,skill)}
            else {fnv_game::repair::merged_condition(&settings,offer.condition,part.condition,skill)};
        if repair_candidate(inv,target,part,to).is_some(){view.result=Some(to);}
    }
    if offer.parts.is_empty(){view.message="No supported repair donor".into();}
    view.offer=Some(offer);
    if matches!(action,Some(ModernButton::RepairApply)) && previous.ready() && view.ready()
        && previous.target==view.target && previous.offer==view.offer && previous.donor==view.donor
        && previous.skill==view.skill && previous.need==view.need && previous.result==view.result {
        if let Some(after)=view.donor.as_ref().zip(view.result).and_then(|(p,to)|repair_candidate(inv,target,p,to)){
            if let Ok(live)=game.world.inventory_mut(FormId::PLAYER_REF){
                *live=after;
                game.world.prune_equip_locks(FormId::PLAYER_REF);
                game.count_stat(fnv_game::misc_stats::ITEMS_REPAIRED,1.0);
                let xp=game.tweaks.repair_xp;
                if xp>0.0 {fnv_game::experience::award(game,fnv_game::experience::Source::Repair,xp);}
                if let Some(part)=view.donor.as_ref(){native::dispatch_repair_commit_click(game,target.item,part.item);}
                view.message="Repaired; select updated item".into();
                view.target=None;view.offer=None;view.donor=None;view.result=None;
                view.rows.clear();
            }
        }
    }
    view
}

fn salvage_view(filter:&mut Filter,play:&crate::PlayData,rt:&mut crate::script::Runtime,
    sim:&mut crate::sim::SimState,hotkeys:&crate::hotkeys::Hotkeys,action:Option<ModernButton>) {
    let Some(catalog)=filter.catalog.as_ref() else {
        filter.snapshot.salvage=SalvageView {message:format!("Catalog unavailable: {:?}",filter.catalog_error),..Default::default()};
        return;
    };
    let previous=filter.snapshot.salvage.clone();
    let mut wanted=previous.selected;
    let mut page=previous.page;
    let mut batch=previous.batch.clone();
    let mut sort=previous.sort;
    let mut category=previous.category;
    let mut confirm=false;
    let mut review_page=previous.review_page;
    let mut reviewed=previous.reviewed;
    match action {
        Some(ModernButton::SalvageSort)=>{sort=sort.next();page=0;filter.armed=None;}
        Some(ModernButton::SalvageCategory)=>{category=category.next();page=0;filter.armed=None;}
        Some(ModernButton::SalvageRow(index))=>{wanted=previous.rows.get(index).map(|r|r.selection);page=index/SALVAGE_PAGE;filter.armed=None;}
        Some(ModernButton::SalvagePage(by))=>{page=page.saturating_add_signed(by as isize);filter.armed=None;}
        Some(ModernButton::SalvageAmount(by))=>{if let Some(s)=wanted.as_mut(){s.quantity=s.quantity.saturating_add_signed(by).max(1);}filter.armed=None;}
        Some(ModernButton::SalvageMax)=>{if let Some(s)=wanted.as_mut(){s.quantity=u32::MAX;}filter.armed=None;}
        Some(ModernButton::SalvageQueue)=>{
            if let Some(selected)=wanted {
                if let Some(row)=batch.iter_mut().find(|row|same_group(**row,selected)){*row=selected;}
                else {batch.push(selected);}
            }
            filter.armed=None;
        }
        Some(ModernButton::SalvageRemove)=>{
            if let Some(selected)=wanted {batch.retain(|row|!same_group(*row,selected));}
            filter.armed=None;
        }
        Some(ModernButton::SalvageClear)=>{batch.clear();filter.armed=None;}
        Some(ModernButton::SalvageArm)=>{
            filter.armed=previous.preview.clone().map(|p|(previous.plan(),p));
            review_page=0; reviewed=1;
        }
        Some(ModernButton::SalvageReview(by)) if previous.armed=>{
            review_page=review_page.saturating_add_signed(by as isize).min(previous.review_pages()-1);
            if review_page<=reviewed {reviewed=reviewed.max(review_page+1);}
        }
        Some(ModernButton::SalvageConfirm)=>{confirm=previous.armed && previous.review_complete();}
        Some(ModernButton::SalvageCancel)=>{filter.armed=None;}
        _=>{}
    }
    let query=filter.snapshot.query.clone();
    let next=crate::script::with_world(rt,sim,|rt|{
        let repair=fnv_game::functions::actor_value_capped(&mut rt.game,FormId::PLAYER_REF,fnv_game::actor_values::REPAIR) as f32;
        let world=&rt.game.world;
        let mut view=SalvageView {missing:catalog.missing_materials().len(),batch,sort,category,..Default::default()};
        let Ok(inv)=world.inspect_inventory(FormId::PLAYER_REF) else {view.message="Inventory unavailable".into();return view;};
        for (id,extra,count) in inv.groups() {
            if count<=0 || !catalog.profiles.contains_key(&id) || !category.accepts(world.forms.sig(id)) {continue;}
            let name=crate::menu::model::display_name(world,id);
            if !inventory_search(&query,&name,world.forms,id){continue;}
            view.rows.push(SalvageRow {selection:salvage::Selection {item:id,extra,quantity:1},owned:count as u32,name,
                icon:world.resolve_item(id).and_then(|item|item.icon.clone()),
                value:world.resolve_item(id).and_then(|item|item.value)});
        }
        view.rows.sort_by(|a,b|{
            let primary=match sort {
                SalvageSort::Name=>std::cmp::Ordering::Equal,
                SalvageSort::Condition=>a.selection.extra.condition_or_whole().total_cmp(&b.selection.extra.condition_or_whole()),
                SalvageSort::Value=>b.value.cmp(&a.value)
            };
            primary.then_with(||a.name.to_lowercase().cmp(&b.name.to_lowercase())).then(a.selection.item.cmp(&b.selection.item))
        });
        view.page=page.min(view.rows.len().saturating_sub(1)/SALVAGE_PAGE);
        if let Some(row)=wanted.and_then(|s|view.rows.iter().find(|r|r.selection.item==s.item && r.selection.extra==s.extra)) {
            let selection=salvage::Selection {quantity:wanted.map_or(1,|s|s.quantity.min(row.owned).max(1)),..row.selection};
            view.selected=Some(selection);
            view.value_audit=catalog.profiles.get(&selection.item).and_then(|p|salvage::profile_base_values(world,catalog,p));
        }
        let plan=view.plan();
        view.batch_labels=plan.iter().map(|s|{
            let name=crate::menu::model::display_name(world,s.item);
            let condition=s.extra.condition.map_or("".into(),|c|format!(" CND {:.0}%",c*100.0));
            format!("{name} x{}{condition} M{}",s.quantity,s.extra.mods)
        }).collect();
        if !plan.is_empty() {
            match salvage::preview_player_checked(play,&rt.game,hotkeys,catalog,&plan,repair) {
                Ok(preview)=>{
                    view.recovered=preview.recovery.materials.iter().chain(&preview.recovery.attachments)
                        .map(|(&id,&n)|(crate::menu::model::display_name(world,id),n)).collect();
                    view.preview=Some(preview);
                }
                Err(error)=>view.message=format!("Unavailable: {error:?}"),
            }
        }
        if view.rows.is_empty() && plan.is_empty() {view.message="No mapped inventory items".into();}
        if confirm {
            if let (Some((selections,expected)),Some(preview))=(filter.armed.take(),view.preview.as_ref()) {
                if selections==plan && &expected==preview
                    && previous.review_lines()==view.review_lines() {
                    match salvage::commit_player(play,&mut rt.game,hotkeys,catalog,&plan,repair,&expected,true) {
                        Ok(_)=>{filter.salvage_notice="Dismantled".into();view.selected=None;view.preview=None;view.recovered.clear();view.rows.clear();view.batch.clear();view.batch_labels.clear();}
                        Err(error)=>filter.salvage_notice=format!("Refused: {error:?}"),
                    }
                } else {filter.salvage_notice="Inventory or preview changed; select again".into();}
            }
        }
        view.armed=filter.armed.as_ref().is_some_and(|(s,p)|*s==view.plan() && view.preview.as_ref()==Some(p));
        if view.armed {
            if previous.armed && previous.review_lines()!=view.review_lines() {
                view.armed=false;filter.armed=None;
                view.message="Recovery labels changed; review again".into();
            } else {
                view.review_page=review_page.min(view.review_pages()-1);
                view.reviewed=reviewed.min(view.review_pages());
            }
        } else {filter.armed=None;}
        if !filter.salvage_notice.is_empty() {view.message=filter.salvage_notice.clone();}
        view
    });
    filter.snapshot.salvage=next;
}

/// Search owns the physical input while focused, preventing W/A/S/E/Enter from
/// navigating, crafting or closing the recipe menu while typing. The original
/// menu continues to own all actual crafting.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn input(
    mut menu: ResMut<RecipeMenu>,
    mut sim: ResMut<crate::sim::SimState>,
    mut script: Option<ResMut<crate::script::ScriptState>>,
    tiles: Option<Res<crate::tiles::vanilla::TileMenus>>,
    tiled: Option<Res<crate::tiles::recipe_menu::RecipeTiles>>,
    console: Option<Res<crate::console::Console>>,
    keyboard: Option<Res<Messages<KeyboardInput>>>,
    mut cursor: Local<bevy::ecs::message::MessageCursor<KeyboardInput>>,
    buttons: Query<(&PointerState, &ModernButton), Changed<PointerState>>,
    options: Option<Res<crate::hud::unfiltered_settings::Options>>,
    (play,assets,hotkeys,coop):(Option<Res<crate::PlayWorld>>,Option<Res<GameData>>,Option<Res<crate::hotkeys::Hotkeys>>,Option<Res<crate::lobby::CoopSwitch>>),
    scroll:Option<Res<bevy::input::mouse::AccumulatedMouseScroll>>,
    combat:Option<Res<crate::combat::Combat>>,
) {
    let events: Vec<_> = match keyboard.as_deref() {
        Some(messages) => cursor.read(messages).collect(),
        None => Vec::new(),
    };
    let Some(open) = menu.0.as_mut() else { return; };
    let physical_bench=script.as_ref().and_then(|s|s.rt.as_ref()).is_some_and(|rt|
        counterpart_category(&rt.game.data.recipe_categories,open.category).is_some()
        && open.station.and_then(|id|sim.world.peek(id)).is_some_and(|state|!state.deleted() && rt.game.data.sig(state.base)==Some(*b"ACTI")));
    // Campfires and scripted/companion recipe services retain the stock UI.
    let active = options.as_ref().is_some_and(|o| o.workbench)
        && coop.as_ref().is_none_or(|c|!c.on)
        && tiles.as_ref().is_some_and(|t| !t.recipe) && tiled.as_ref().is_none_or(|t| t.menu.is_none())
        && physical_bench;
    let salvage_allowed=active;
    let repair_allowed=salvage_allowed && script.as_ref().and_then(|s|s.rt.as_ref())
        .and_then(|rt|rt.game.data.recipe_categories.get(&open.category))
        .is_some_and(|c|c.name.eq_ignore_ascii_case("Workbench"));
    let filter = &mut open.modern;
    filter.consumed = false;
    if filter.snapshot.active != active {
        *filter = Filter::default();
        filter.snapshot.active = active;
        if active {
            filter.snapshot.tab=Some(if repair_allowed{Tab::Weapons}else{Tab::Ammo});
            filter.ensure_index(sim.forms,script.as_ref().and_then(|s|s.rt.as_ref().map(|rt|rt.game.data)));
        }
        if let (true,Some(play),Some(assets),Some(rt))=(active,play.as_ref(),assets.as_ref(),script.as_ref().and_then(|s|s.rt.as_ref())) {
            filter.load_skill_policy(&play.0,assets,rt.game.data);
            match salvage::Catalog::load_local(&play.0,assets,sim.forms) {
                Ok(catalog)=>filter.catalog=Some(catalog),
                Err(error)=>filter.catalog_error=Some(error),
            }
        }
        // A stock prompt must never become an unpinned modern transaction,
        // nor a modern prompt silently become a stock transaction.
        open.selected=0;
        open.first=0;
        open.filter=0;
        open.quantity=None;
        open.pointer_pick=false;
        filter.consumed=true;
        open.drawn=None;
    }
    let console_clear=crate::console::no_console(console);
    if !active || open.quantity.is_some() || !console_clear {
        filter.armed=None;
        filter.snapshot.salvage.armed=false;
        if active && !console_clear {filter.consumed=true;}
        return;
    }
    let before = filter.snapshot.clone();
    filter.snapshot.salvage_allowed=salvage_allowed;
    filter.snapshot.repair_allowed=repair_allowed;
    if !repair_allowed && filter.repair_tab(){filter.snapshot.tab=None;}
    if !salvage_allowed && filter.salvage_tab(){
        filter.snapshot.tab=None;
        filter.armed=None;
    }
    let before_filter = open.filter;
    let mut salvage_action=None;
    let mut salvage_action_count=0;
    let displayed=open.drawn.as_ref().is_some_and(|v|v.modern==before);
    for (state, button) in &buttons {
        if *state != PointerState::Pressed { continue; }
        filter.consumed = true;
        match *button {
            ModernButton::Search => filter.snapshot.editing = true,
            ModernButton::Clear => {
                filter.snapshot.query.clear();
                filter.snapshot.editing = false;
            }
            ModernButton::Reset => {
                filter.snapshot.query.clear();
                filter.snapshot.tab = None;
                filter.snapshot.editing = false;
                open.filter = 0;
            }
            ModernButton::Tab(tab) if tab.enabled() && (tab!=Tab::Salvage || salvage_allowed) && (tab!=Tab::Repair || repair_allowed) => {
                filter.snapshot.tab=Some(tab);
                filter.snapshot.editing = false;
                open.filter = 0;
            }
            ModernButton::Tab(_) => {},
            ModernButton::DetailPage(by) if displayed && !filter.inventory_tab()=>{
                if let Some(v)=open.drawn.as_ref(){
                    filter.snapshot.detail_page=filter.snapshot.detail_page.saturating_add_signed(by as isize)
                        .min(detail_pages(v)-1);
                }
            }
            ModernButton::AmmoMode(mode) if filter.ammo_tab() => {
                filter.snapshot.ammo_mode = mode;
                filter.snapshot.editing = false;
                open.filter = 0;
            }
            action if filter.inventory_tab() && displayed=>{
                salvage_action_count+=1;
                salvage_action=Some(action);
                filter.salvage_notice.clear();
            }
            _=>{}
        }
    }
    if filter.snapshot.editing {
        filter.consumed = true;
        for event in &events {
            if event.state != ButtonState::Pressed { continue; }
            match event.key_code {
                KeyCode::Escape | KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Tab => {
                    filter.snapshot.editing = false;
                    break;
                }
                KeyCode::Backspace => { filter.snapshot.query.pop(); }
                _ => if let Some(chars) = event.text.as_deref() {
                    let room = 96usize.saturating_sub(filter.snapshot.query.chars().count());
                    filter.snapshot.query.extend(chars.chars().filter(|c| !c.is_control()).take(room));
                },
            }
        }
    }
    if before.query != filter.snapshot.query || before.tab != filter.snapshot.tab || before.ammo_mode != filter.snapshot.ammo_mode || before_filter != open.filter {
        filter.ensure_index(sim.forms,script.as_ref().and_then(|s|s.rt.as_ref().map(|rt|rt.game.data)));
        open.selected=0;
        open.first=0;
        open.pointer_pick=false;
        filter.snapshot.detail_page=0;
    }
    if before.tab!=filter.snapshot.tab || before.query!=filter.snapshot.query || before.editing!=filter.snapshot.editing {
        // Never apply an index/action from the preceding tab or query to a
        // new inventory view, even if both buttons were pressed in one frame.
        salvage_action=None;
    }
    if before.tab!=filter.snapshot.tab || before.query!=filter.snapshot.query {
        filter.armed=None;
        filter.salvage_notice.clear();
        let batch=if before.tab==filter.snapshot.tab {std::mem::take(&mut filter.snapshot.salvage.batch)}else{Vec::new()};
        filter.snapshot.salvage=SalvageView {batch,..Default::default()};
        filter.snapshot.repair=RepairView::default();
    }
    if displayed && before.tab==filter.snapshot.tab && before.query==filter.snapshot.query
        && salvage_action_count==0 && filter.salvage_tab() && !filter.snapshot.editing {
        if let Some(by)=scroll.as_ref().map(|s|s.delta.y).filter(|y|y.is_finite() && *y!=0.0) {
            let step=if by>0.0 {-1}else{1};
            salvage_action=Some(if filter.snapshot.salvage.armed {ModernButton::SalvageReview(step)}else{ModernButton::SalvagePage(step)});
            filter.consumed=true;
        }
    }
    if displayed && before.tab==filter.snapshot.tab && before.query==filter.snapshot.query
        && !filter.snapshot.editing && salvage_action_count==0 && filter.repair_tab() {
        if let Some(by)=scroll.as_ref().map(|s|s.delta.y).filter(|y|y.is_finite() && *y!=0.0){
            salvage_action=Some(ModernButton::RepairPage(if by>0.0{-1}else{1}));
            filter.consumed=true;
        }
    }
    if displayed && before.tab==filter.snapshot.tab && before.query==filter.snapshot.query
        && !before.editing && !filter.snapshot.editing && filter.inventory_tab()
        && !filter.consumed && salvage_action_count==0 && salvage_action.is_none(){
        salvage_action=events.iter().filter(|e|e.state==ButtonState::Pressed)
            .find_map(|e|inventory_key_action(&filter.snapshot,e.key_code));
        filter.consumed=salvage_action.is_some();
    }
    if salvage_action_count>1 {
        salvage_action=None;
        filter.armed=None;
    }
    if filter.salvage_tab() {
        if let (Some(play),Some(hotkeys),Some(rt))=(play.as_ref(),hotkeys.as_ref(),script.as_mut().and_then(|s|s.rt.as_mut())) {
            salvage_view(filter,&play.0,rt,&mut sim,hotkeys,salvage_action);
        } else {
            filter.snapshot.salvage=SalvageView {message:"Native inventory context unavailable".into(),..Default::default()};
        }
    }
    if filter.repair_tab() {
        if let (Some(hotkeys),Some(rt))=(hotkeys.as_ref(),script.as_mut().and_then(|s|s.rt.as_mut())) {
            let previous=&filter.snapshot.repair;
            let query=&filter.snapshot.query;
            filter.snapshot.repair=crate::script::with_world(rt,&mut sim,|rt|
                repair_view(previous,query,&mut rt.game,hotkeys,combat.as_deref(),salvage_action));
        } else {filter.snapshot.repair=RepairView {message:"Native inventory context unavailable".into(),..Default::default()};}
    }
    if before != filter.snapshot || before_filter != open.filter { open.drawn = None; }
}

const GOOD: Color = Color::srgb(0.47, 0.72, 0.45);
const BAD: Color = Color::srgb(0.82, 0.35, 0.29);
const MUTED: Color = Color::srgb(0.49, 0.43, 0.32);
const W: f32 = 1160.0;
const H: f32 = 740.0;
fn panel(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node { border: UiRect::all(crate::interface::u(1.0)), ..at(x, y, w, h) }
}
fn quantity_need(need: u32, amount: u32) -> u64 { u64::from(need) * u64::from(amount) }
fn output_line(v:&View,id:FormId,have:u32,made:u32,amount:u32)->String {
    let used=v.ingredients.iter().find(|r|r.0==id).map_or(0,|r|quantity_need(r.3,amount));
    let produced=quantity_need(made,amount);
    let after=u64::from(have).saturating_sub(used).saturating_add(produced);
    format!("{have} +{produced} -> {after}")
}
fn tint(have: u32, need: u64) -> Color {
    if u64::from(have) >= need { GOOD } else { BAD }
}

const MATERIAL_PAGE:usize=7;
const OUTPUT_PAGE:usize=4;
fn detail_page_count(ingredients:usize,outputs:usize)->usize{
    ingredients.div_ceil(MATERIAL_PAGE).max(outputs.div_ceil(OUTPUT_PAGE)).max(1)
}
fn detail_pages(v:&View)->usize{
    detail_page_count(v.ingredients.len(),v.modern_outputs.len())
}

/// All row/action IDs refer to the unchanged native View and normal-service guard.
/// Page long lists; retain the stock detail when an individual label cannot fit.
pub(super) fn supports_layout(v: &View, look: &RecipeLook) -> bool {
    if matches!(v.modern.tab,Some(Tab::Salvage|Tab::Repair)){return true;}
    let amount = v.quantity.map_or(1, |(amount, _)| amount.max(1) as u32);
    v.modern_outputs.iter().all(|(id,name,have,made)|look.row.width(name)<=235.0
        && look.row.width(&output_line(v,*id,*have,*made,amount))<=235.0) && v.ingredients.iter().all(|(_,name,have,need)|{
        look.row.width(&format!("{name}  {have}/{}", quantity_need(*need, amount))) <= 355.0
    })
}

pub(super) fn fallback_controls(root:&mut ChildSpawnerCommands,look:&RecipeLook,v:&View){
    let u=crate::interface::u;
    let node=Node{position_type:PositionType::Absolute,left:Val::Percent(2.0),
        top:Val::Percent(2.0),width:u(1010.0),height:u(45.0),..default()};
    root.spawn(node).with_children(|row|{
        for (i,tab) in Tab::ALL.into_iter().enumerate(){
            let enabled=(tab!=Tab::Repair || v.modern.repair_allowed) && (tab!=Tab::Salvage || v.modern.salvage_allowed);
            let mut item=row.spawn((panel(i as f32*151.0,0.0,146.0,42.0),BackgroundColor(PANEL),
                BorderColor::all(if v.modern.tab==Some(tab){INK}else{TRACK})));
            if enabled{item.insert((Button,ModernButton::Tab(tab)));}
            item.with_children(|b|text(b,&look.row,tab.name(),7.0,4.0,if enabled{INK}else{MUTED}));
        }
        row.spawn((Button,ModernButton::Reset,panel(755.0,0.0,250.0,42.0),BackgroundColor(PANEL),BorderColor::all(TRACK)))
            .with_children(|b|text(b,&look.row,"Reset search",7.0,4.0,INK));
    });
}

/// Cache only the currently selected model; repeated quantity redraws do not
/// reparse NIF geometry. Missing art is cached too, until identity changes.
#[derive(Default)]
pub(super) struct PictureCache {
    key:Option<(FormId,u8)>,
    image:Option<(Handle<Image>,f32)>,
}
impl PictureCache {
    pub(super) fn picture(&mut self,v:&View,play:Option<&crate::PlayData>,data:Option<&GameData>,images:&mut Assets<Image>)->Option<(Handle<Image>,f32)> {
        let identity=if v.modern.tab==Some(Tab::Salvage) {
            v.modern.salvage.selected.map(|s|(s.item,s.extra.mods))
        }else if v.modern.tab==Some(Tab::Repair){
            v.modern.repair.target.map(|s|(s.item,s.extra.mods))
        }else{v.modern_outputs.first().map(|r|(r.0,0))};
        if play.is_none() || data.is_none(){
            self.key=None;
            self.image=None;
            return None;
        }
        if self.key!=identity || self.image.as_ref().is_some_and(|(handle,_)|images.get(handle).is_none()){
            self.key=identity;
            self.image=identity.and_then(|(id,mods)|{
                let image=crate::hud::unfiltered_silhouettes::workbench_picture(play?,data?,id,mods)?;
                let size=image.texture_descriptor.size;
                let aspect=size.width as f32/size.height.max(1) as f32;
                Some((images.add(image),aspect))
            });
        }
        self.image.clone()
    }
}
fn draw_picture(root:&mut ChildSpawnerCommands,picture:Option<&(Handle<Image>,f32)>,room:(f32,f32,f32,f32))->bool {
    let Some((image,aspect))=picture else{return false;};
    let (x,y,w,h)=room;
    let width=w.min(h*aspect);
    let height=h.min(w/aspect);
    root.spawn((at(x+(w-width)/2.0,y+(h-height)/2.0,width,height),ImageNode {color:INK,..ImageNode::new(image.clone())}));
    true
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn(
    commands: &mut Commands, look: &RecipeLook, v: &View,
    guard: crate::menu::normal_services::Guard, words: &[String;2],
    kit: &mut crate::menu::look::Kit, data: Option<&GameData>, images: &mut Assets<Image>,
    bc: bool, glyphs: &crate::pad::PadGlyphs, picture:Option<&(Handle<Image>,f32)>,
) {
    let u = crate::interface::u;
    let full = Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() };
    let sheet = Node { position_type: PositionType::Absolute, left: Val::Percent(50.0),
        margin: UiRect::left(u(-W/2.0)), top: crate::interface::from_top((960.0-H)/2.0, 0.5),
        width: u(W), height: u(H), border: UiRect::all(u(1.0)), ..default() };
    commands.spawn((RecipeRoot, crate::menu::normal_services::Rendered::new(guard, look.row.scale), full,
        GlobalZIndex(crate::interface::TOP_MENU_Z))).with_children(|root| {
        root.spawn((sheet, BackgroundColor(PANEL.with_alpha(0.88)), BorderColor::all(INK))).with_children(|m| {
            text(m, &look.title, "Unfiltered Modern Workbench", 24.0, 12.0, INK);
            for (i, tab) in Tab::ALL.into_iter().enumerate() {
                let active = v.modern.tab == Some(tab);
                let node = panel(24.0 + i as f32 * 222.0, 65.0, 216.0, 42.0);
                let enabled=tab.enabled() && (tab!=Tab::Salvage || v.modern.salvage_allowed) && (tab!=Tab::Repair || v.modern.repair_allowed);
                let color = if enabled { INK } else { MUTED };
                let mut entity = m.spawn((node, BorderColor::all(if active { INK } else { TRACK }),
                    BackgroundColor(if active { TRACK } else { Color::NONE })));
                if enabled { entity.insert((Button, ModernButton::Tab(tab))); }
                entity.with_children(|b| text(b, &look.row, tab.name(), 14.0, 5.0, color));
            }
            let query = if v.modern.query.is_empty() {
                if matches!(v.modern.tab,Some(Tab::Salvage|Tab::Repair)) {"Search inventory"} else {"Search recipes or weapons"}
            } else { &v.modern.query };
            m.spawn((Button, ModernButton::Search, Node { overflow: Overflow::clip(), ..panel(24.0, 124.0, 397.0, 43.0) },
                BorderColor::all(if v.modern.editing { INK } else { TRACK }))).with_children(|b|
                    text(b, &look.row, query, 8.0, 4.0, INK));
            m.spawn((Button, ModernButton::Clear, panel(427.0, 124.0, 44.0, 43.0), BorderColor::all(TRACK)))
                .with_children(|b| text(b, &look.row, "X", 12.0, 4.0, INK));
            if v.modern.tab==Some(Tab::Repair) {
                spawn_repair(m,look,&v.modern.repair,picture,data,images,bc);
                m.spawn((Button,RecipeButton::Exit,panel(24.0,665.0,150.0,44.0),BorderColor::all(TRACK)))
                    .with_children(|b|text(b,&look.row,"Exit",32.0,5.0,INK));
                return;
            }
            if v.modern.tab==Some(Tab::Salvage) {
                spawn_salvage(m,look,&v.modern.salvage,data,images,bc,picture);
                m.spawn((Button,RecipeButton::Exit,panel(24.0,665.0,150.0,44.0),BorderColor::all(TRACK)))
                    .with_children(|b|text(b,&look.row,"Exit",32.0,5.0,INK));
                return;
            }
            m.spawn((Button, RecipeButton::Left, panel(24.0, 177.0, 42.0, 35.0), BorderColor::all(TRACK)))
                .with_children(|b| text(b, &look.row, "<", 10.0, 0.0, INK));
            wrapped(m, &look.row, &v.title, 75.0, 180.0, 340.0, INK);
            m.spawn((Button, RecipeButton::Right, panel(427.0, 177.0, 44.0, 35.0), BorderColor::all(TRACK)))
                .with_children(|b| text(b, &look.row, ">", 12.0, 0.0, INK));
            let shown = recipe_window(look, v, false);
            let mut y = 224.0;
            let pitch = (420.0 / shown.len().max(1) as f32).min(60.0);
            for i in shown {
                let r = &v.rows[i];
                let selected = i == v.selected;
                let node = Node { overflow: Overflow::clip(), ..panel(24.0, y, 447.0, pitch - 3.0) };
                m.spawn((Button, RecipeButton::Row(i), node,
                    BorderColor::all(if selected { INK } else { TRACK }),
                    BackgroundColor(if selected { TRACK } else { Color::NONE }))).with_children(|row|
                        { wrapped(row, &look.row, &r.label, 12.0, 5.0, 425.0, if r.ready { INK } else { MUTED }); });
                y += pitch;
            }
            if v.rows.is_empty() { text(m, &look.row, "No recipes match", 36.0, 240.0, MUTED); }
            m.spawn((at(486.0, 120.0, 1.0, 550.0), BackgroundColor(TRACK)));
            if let Some(row) = v.rows.get(v.selected) {
                wrapped(m, &look.title, &row.label, 508.0, 128.0, 620.0, INK);
                if !draw_picture(m,picture,(660.0,181.0,345.0,125.0)) {
                if let Some(icon) = v.icon.as_deref() {
                    let path = format!("textures\\{}", icon.trim_start_matches("textures\\").trim_start_matches("Textures\\"));
                    if let Some((img, _)) = data.and_then(|d| crate::interface::texture(&path, d, images, bc)) {
                        m.spawn((at(770.0, 181.0, 125.0, 125.0), ImageNode { color: INK, ..ImageNode::new(img) }));
                    }
                }
                }
                text(m, &look.row, "Materials", 508.0, 319.0, INK);
                text(m, &look.row, "Skill Requirements", 883.0, 319.0, INK);
                let amount = v.quantity.map_or(1, |(amount, _)| amount.max(1) as u32);
                let pages=detail_pages(v);
                let page=v.modern.detail_page.min(pages-1);
                for (i,(_,name,have,need)) in v.ingredients.iter().skip(page*MATERIAL_PAGE).take(MATERIAL_PAGE).enumerate(){
                    let total = quantity_need(*need, amount);
                    let value = format!("{name}  {have}/{total}");
                    let top = 357.0 + i as f32 * 40.0;
                    m.spawn(Node { overflow: Overflow::clip(), ..at(508.0, top, 365.0, 39.0) })
                        .with_children(|p| { wrapped(p, &look.row, &value, 0.0, 0.0, 355.0, tint(*have, total)); });
                }
                if let Some((name, have, need)) = &v.skill {
                    wrapped(m, &look.row, &format!("{name} {have}/{need}"), 883.0, 357.0, 253.0, tint(*have, u64::from(*need)));
                } else { text(m, &look.row, "None", 883.0, 357.0, MUTED); }
                if !v.modern_outputs.is_empty() {
                    let heading = if v.modern.ammo_mode == AmmoMode::Breakdown { "Recovered" } else { "Output" };
                    text(m, &look.row, heading, 883.0, 407.0, INK);
                    for (i,(id,name,have,made)) in v.modern_outputs.iter().skip(page*OUTPUT_PAGE).take(OUTPUT_PAGE).enumerate(){
                        let top = 444.0+i as f32*48.0;
                        text(m,&look.row,name,883.0,top,INK);
                        text(m,&look.row,&output_line(v,*id,*have,*made,amount),883.0,top+22.0,GOOD);
                    }
                }
                if pages>1{
                    if page>0{salvage_button(m,look,ModernButton::DetailPage(-1),(508.0,615.0,44.0),"<");}
                    text(m,&look.row,&format!("Details {}/{}",page+1,pages),565.0,621.0,INK);
                    if page+1<pages{salvage_button(m,look,ModernButton::DetailPage(1),(800.0,615.0,44.0),">");}
                }
                if let Some((amount, most)) = v.quantity {
                    text(m, &look.row, &format!("Quantity {amount}/{most}"), 508.0, 665.0, INK);
                } else {
                    text(m, &look.row, &format!("Max craft: {}", v.modern_max), 508.0, 665.0, INK);
                }
                if let Some(reason)=v.modern_reason {
                    // Use the actual gate failure rather than attributing
                    // every unavailable recipe to a missing material.
                    text(m,&look.row,reason,883.0,631.0,BAD);
                }
                let mut action = m.spawn((panel(910.0, 654.0, 222.0, 55.0), BorderColor::all(if row.ready { INK } else { TRACK }),
                    BackgroundColor(if row.ready { TRACK } else { Color::NONE })));
                if row.ready { action.insert((Button, RecipeButton::Accept)); }
                let action_name = if v.modern.tab == Some(Tab::Ammo) && v.modern.ammo_mode == AmmoMode::Breakdown { "Breakdown" } else { "Craft" };
                action.with_children(|b| text(b, &look.row, action_name, 12.0, 12.0, if row.ready { INK } else { MUTED }));
            }
            if v.modern.tab == Some(Tab::Ammo) {
                for (i,(mode,name)) in [(AmmoMode::Manufacture,"Make"), (AmmoMode::Breakdown,"Breakdown")].into_iter().enumerate() {
                    let chosen = v.modern.ammo_mode == mode;
                    m.spawn((Button, ModernButton::AmmoMode(mode), panel(180.0 + i as f32 * 145.0, 665.0, 140.0, 44.0),
                        BorderColor::all(if chosen { INK } else { TRACK }), BackgroundColor(if chosen { TRACK } else { Color::NONE })))
                        .with_children(|p| text(p, &look.row, name, 5.0, 5.0, INK));
                }
            }
            m.spawn((Button, RecipeButton::Exit, panel(24.0, 665.0, 150.0, 44.0), BorderColor::all(TRACK)))
                .with_children(|b| text(b, &look.row, "Exit", 32.0, 5.0, INK));
        });
        if let Some(quantity) = v.quantity {
            spawn_prompt(root, quantity, words, kit, data, images, bc, glyphs);
            if !matches!(v.modern.tab,Some(Tab::Repair|Tab::Salvage)) {
                let node=Node {position_type:PositionType::Absolute,left:Val::Percent(50.0),
                    margin:UiRect::left(u(-230.0)),top:crate::interface::from_top(690.0,0.5),
                    width:u(460.0),height:u(48.0),..default()};
                root.spawn(node).with_children(|row|{
                    for (i,(label,amount)) in [("1",1),("10",10),("25",25),("50",50),("MAX",quantity.1)].into_iter().enumerate() {
                        row.spawn((Button,crate::menu::CmdButton(crate::menu::model::Command::Amount(amount.min(quantity.1))),
                            panel(i as f32*92.0,0.0,88.0,44.0),BackgroundColor(PANEL),BorderColor::all(INK)))
                            .with_children(|b|text(b,&look.row,label,10.0,5.0,INK));
                    }
                });
            }
        }
    });
}

fn salvage_button(root:&mut ChildSpawnerCommands,look:&RecipeLook,action:ModernButton,position:(f32,f32,f32),label:&str) {
    let (x,y,w)=position;
    root.spawn((Button,action,panel(x,y,w,42.0),BorderColor::all(INK),BackgroundColor(TRACK)))
        .with_children(|p|text(p,&look.row,label,7.0,4.0,INK));
}

fn spawn_repair(root:&mut ChildSpawnerCommands,look:&RecipeLook,v:&RepairView,picture:Option<&(Handle<Image>,f32)>,data:Option<&GameData>,images:&mut Assets<Image>,bc:bool) {
    salvage_button(root,look,ModernButton::RepairPage(-1),(24.0,177.0,44.0),"<");
    salvage_button(root,look,ModernButton::RepairPage(1),(427.0,177.0,44.0),">");
    text(root,&look.row,&format!("Repair items {}/{}",v.page+1,v.rows.len().div_ceil(SALVAGE_PAGE).max(1)),80.0,182.0,INK);
    for (i,row) in v.rows.iter().enumerate().skip(v.page*SALVAGE_PAGE).take(SALVAGE_PAGE){
        let y=224.0+(i-v.page*SALVAGE_PAGE) as f32*58.0;
        let active=v.target.is_some_and(|s|same_group(s,row.selection));
        root.spawn((Button,ModernButton::RepairTarget(i),Node{overflow:Overflow::clip(),..panel(24.0,y,447.0,54.0)},
            BorderColor::all(if active {INK}else{TRACK}),BackgroundColor(if active{TRACK}else{Color::NONE})))
            .with_children(|p|{text(p,&look.row,&row.name,8.0,2.0,INK);
                text(p,&look.row,&format!("CND {:.0}%",row.selection.extra.condition_or_whole()*100.0),8.0,25.0,MUTED);});
    }
    if let Some(offer)=v.offer.as_ref(){
        wrapped(root,&look.title,&offer.name,508.0,126.0,620.0,INK);
        if !draw_picture(root,picture,(780.0,170.0,340.0,110.0)) {
            if let Some(icon)=offer.icon.as_deref() {
                let path=format!("textures\\{}",icon.trim_start_matches("textures\\").trim_start_matches("Textures\\"));
                if let Some((img,_))=data.and_then(|d|crate::interface::texture(&path,d,images,bc)){
                    root.spawn((at(935.0,170.0,110.0,110.0),ImageNode {color:INK,..ImageNode::new(img)}));
                }
            }
        }
        text(root,&look.row,&format!("Repair {:.0}/{}",v.skill,v.need),508.0,180.0,if v.skill>=v.need as f32{GOOD}else{BAD});
        let condition=v.result.map_or_else(||format!("CND {:.0}%",offer.condition*100.0),
            |to|format!("CND {:.0}% -> {:.0}%",offer.condition*100.0,to*100.0));
        text(root,&look.row,&condition,508.0,220.0,INK);
        salvage_button(root,look,ModernButton::RepairDonorPage(-1),(508.0,282.0,45.0),"<");
        salvage_button(root,look,ModernButton::RepairDonorPage(1),(1080.0,282.0,45.0),">");
        text(root,&look.row,&format!("Choose donor {}/{}",v.donor_page+1,offer.parts.len().div_ceil(5).max(1)),570.0,290.0,INK);
        for (i,part) in offer.parts.iter().enumerate().skip(v.donor_page*5).take(5){
            let label=format!("{}  ({:.0}%)",part.name,part.condition*100.0);
            let active=v.donor.as_ref()==Some(part);
            root.spawn((Button,ModernButton::RepairDonor(i),Node{overflow:Overflow::clip(),..panel(508.0,335.0+(i-v.donor_page*5) as f32*48.0,620.0,45.0)},
                BorderColor::all(if active{INK}else{TRACK}),BackgroundColor(if active{TRACK}else{Color::NONE})))
                .with_children(|p|text(p,&look.row,&label,8.0,5.0,INK));
        }
        if v.ready() && v.donor.as_ref().is_some_and(|p|look.row.width(&p.name)<=600.0){
            text(root,&look.row,"Consumes one selected donor",508.0,610.0,BAD);
            salvage_button(root,look,ModernButton::RepairApply,(880.0,665.0,250.0),"Repair");
        }
    }
    if !v.message.is_empty(){wrapped(root,&look.row,&v.message,508.0,570.0,620.0,MUTED);}
}

fn spawn_salvage(root:&mut ChildSpawnerCommands,look:&RecipeLook,v:&SalvageView,data:Option<&GameData>,images:&mut Assets<Image>,bc:bool,picture:Option<&(Handle<Image>,f32)>) {
    if v.armed {
        let lines=v.review_lines();
        text(root,&look.title,"Review irreversible dismantling",508.0,126.0,INK);
        text(root,&look.row,&format!("Page {} / {}   (wheel or arrows)",v.review_page+1,v.review_pages()),508.0,185.0,INK);
        let fits=lines.iter().all(|line|look.row.width(line)<=610.0);
        for (i,line) in lines.iter().skip(v.review_page*REVIEW_ROWS).take(REVIEW_ROWS).enumerate(){
            root.spawn(Node {overflow:Overflow::clip(),..at(508.0,235.0+i as f32*43.0,620.0,41.0)})
                .with_children(|p| {
                    wrapped(p, &look.row, line, 0.0, 0.0, 615.0, INK);
                });
        }
        salvage_button(root,look,ModernButton::SalvageReview(-1),(508.0,600.0,90.0),"<");
        salvage_button(root,look,ModernButton::SalvageReview(1),(1040.0,600.0,90.0),">");
        salvage_button(root,look,ModernButton::SalvageCancel,(704.0,665.0,160.0),"Cancel");
        if v.review_complete() && fits {
            let label=if v.preview.as_ref().is_some_and(|p|p.requires_unique_confirmation) {"Confirm unique"}else{"Confirm"};
            salvage_button(root,look,ModernButton::SalvageConfirm,(880.0,665.0,250.0),label);
        } else if !fits {
            text(root,&look.row,"Text too wide; reduce UI text size",508.0,650.0,BAD);
        } else {text(root,&look.row,"Review all pages before confirming",508.0,650.0,MUTED);}
        return;
    }
    salvage_button(root,look,ModernButton::SalvagePage(-1),(24.0,177.0,44.0),"<");
    salvage_button(root,look,ModernButton::SalvagePage(1),(427.0,177.0,44.0),">");
    text(root,&look.row,&format!("{}/{}",v.page+1,v.rows.len().div_ceil(SALVAGE_PAGE).max(1)),76.0,182.0,INK);
    salvage_button(root,look,ModernButton::SalvageCategory,(142.0,177.0,145.0),v.category.label());
    salvage_button(root,look,ModernButton::SalvageSort,(294.0,177.0,126.0),v.sort.label());
    for (i,row) in v.rows.iter().enumerate().skip(v.page*SALVAGE_PAGE).take(SALVAGE_PAGE) {
        let y=224.0+(i-v.page*SALVAGE_PAGE) as f32*58.0;
        let selected=v.selected.is_some_and(|s|same_group(s,row.selection));
        let queued=v.batch.iter().any(|s|same_group(*s,row.selection));
        root.spawn((Button,ModernButton::SalvageRow(i),Node {overflow:Overflow::clip(),..panel(24.0,y,447.0,54.0)},
            BorderColor::all(if selected {INK}else{TRACK}),BackgroundColor(if selected {TRACK}else{Color::NONE})))
            .with_children(|p|{text(p,&look.row,&format!("{}{}  x{}",if queued {"* "}else{""},row.name,row.owned),8.0,2.0,INK);
                let condition=row.selection.extra.condition.map_or("".into(),|c|format!("CND {:.0}%",c*100.0));
                text(p,&look.row,&condition,8.0,25.0,MUTED);
                if let Some(value)=row.value {text(p,&look.row,&format!("VAL {value}"),245.0,25.0,MUTED);}});
    }
    text(root,&look.row,&format!("Missing materials: {}",v.missing),860.0,130.0,MUTED);
    if let Some(s)=v.selected {
        if let Some(row)=v.rows.iter().find(|r|r.selection.item==s.item && r.selection.extra==s.extra) {
            wrapped(root,&look.title,&row.name,508.0,165.0,625.0,INK);
            if !draw_picture(root,picture,(870.0,222.0,245.0,90.0)) {
            if let Some(icon)=row.icon.as_deref() {
                let path=format!("textures\\{}",icon.trim_start_matches("textures\\").trim_start_matches("Textures\\"));
                if let Some((img,_))=data.and_then(|d|crate::interface::texture(&path,d,images,bc)) {
                    root.spawn((at(965.0,222.0,130.0,130.0),ImageNode {color:INK,..ImageNode::new(img)}));
                }
            }
        }
        }
        salvage_button(root,look,ModernButton::SalvageAmount(-1),(508.0,218.0,50.0),"-");
        salvage_button(root,look,ModernButton::SalvageAmount(1),(710.0,218.0,50.0),"+");
        salvage_button(root,look,ModernButton::SalvageMax,(770.0,218.0,86.0),"MAX");
        text(root,&look.row,&format!("{}",s.quantity),580.0,224.0,INK);
        salvage_button(root,look,ModernButton::SalvageQueue,(508.0,267.0,170.0),"Add/update");
        salvage_button(root,look,ModernButton::SalvageRemove,(685.0,267.0,148.0),"Remove");
    }
    if let Some((source,recovery))=v.value_audit {
        text(root,&look.row,&format!("Base VAL {source} -> {recovery} (full yield)"),508.0,130.0,if recovery>source{BAD}else{MUTED});
    }
    if !v.batch.is_empty(){
        salvage_button(root,look,ModernButton::SalvageClear,(180.0,665.0,230.0),"Clear batch");
        text(root,&look.row,&format!("Batch ({})",v.batch.len()),844.0,320.0,INK);
        for (i,label) in v.batch_labels.iter().take(4).enumerate(){
            root.spawn(Node {overflow:Overflow::clip(),..at(844.0,352.0+i as f32*46.0,285.0,45.0)})
                .with_children(|p|{wrapped(p,&look.row,label,0.0,0.0,280.0,INK);});
        }
    }
    if !v.plan().is_empty(){
        let recovery_width=if v.batch.is_empty(){620.0}else{330.0};
        text(root,&look.row,"Recovery preview",508.0,320.0,INK);
        for (i,(name,n)) in v.recovered.iter().take(8).enumerate() {
            root.spawn(Node {overflow:Overflow::clip(),..at(508.0,352.0+i as f32*29.0,recovery_width,28.0)})
                .with_children(|p|text(p,&look.row,&format!("{name}  +{n}"),0.0,0.0,GOOD));
        }
        if v.preview.is_some() {
            text(root,&look.row,"Review complete batch on next screen",508.0,600.0,MUTED);
            salvage_button(root,look,ModernButton::SalvageArm,(880.0,665.0,250.0),"Review batch");
        }
    }
    if !v.message.is_empty(){wrapped(root,&look.row,&v.message,508.0,566.0,620.0,BAD);}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_ignores_spaces_and_case_without_guessing_compatibility() {
        assert!(search_matches("10mm", &["10 mm Pistol".into()]));
        assert!(search_matches("10mm scope", &["Scope".into(), "10 mm Pistol".into()]));
        assert!(!search_matches("10mm", &["Unrelated Scope".into()]));
        assert_eq!(output_tab(Some(*b"IMOD")), Some(Tab::Weapons));
        assert_eq!(output_tab(Some(*b"AMMO")), Some(Tab::Ammo));
        assert_eq!(output_tab(None), None);
        assert!(Tab::Repair.enabled() && Tab::Salvage.enabled());
    }
    #[test]
    fn ammo_modes_use_actual_record_types() {
        let ammo = FormId(1); let part = FormId(2);
        let sig = |id| Some(if id == ammo { *b"AMMO" } else { *b"MISC" });
        let mut recipe = RecipeDef { ingredients: vec![(part,1)], outputs: vec![(ammo,2)], ..Default::default() };
        assert_eq!(ammo_mode(&recipe,sig),Some(AmmoMode::Manufacture));
        std::mem::swap(&mut recipe.ingredients,&mut recipe.outputs);
        assert_eq!(ammo_mode(&recipe,sig),Some(AmmoMode::Breakdown));
        recipe.ingredients.push((part,1));
        assert_eq!(ammo_mode(&recipe,sig),None);
    }
    #[test]
    fn unfiltered_tabs_classify_actual_record_signatures_and_do_not_repeat_breakdown() {
        let mut forms=FormStore::default();
        for (id,sig) in [(FormId(1),*b"AMMO"),(FormId(2),*b"MISC"),(FormId(3),*b"IMOD"),(FormId(4),*b"ARMO")]{
            forms.sigs.insert(id,sig);
        }
        let breakdown=RecipeDef{ingredients:vec![(FormId(1),1)],outputs:vec![(FormId(2),1)],..Default::default()};
        let weapon=RecipeDef{ingredients:vec![(FormId(2),1)],outputs:vec![(FormId(3),1)],..Default::default()};
        let gear=RecipeDef{ingredients:vec![(FormId(2),1)],outputs:vec![(FormId(4),1)],..Default::default()};
        let mut filter=Filter::default();
        filter.snapshot.active=true;
        filter.snapshot.tab=Some(Tab::Gear);
        assert!(filter.matches(&gear,&forms));
        assert!(!filter.matches(&breakdown,&forms));
        assert!(!filter.matches(&weapon,&forms));
        filter.snapshot.tab=Some(Tab::Weapons);
        assert!(filter.matches(&weapon,&forms));
        assert!(!filter.matches(&gear,&forms));
        filter.snapshot.tab=Some(Tab::Ammo);
        filter.snapshot.ammo_mode=AmmoMode::Breakdown;
        assert!(filter.matches(&breakdown,&forms));
        filter.snapshot.ammo_mode=AmmoMode::Manufacture;
        assert!(!filter.matches(&breakdown,&forms));
        for tab in [Tab::Repair,Tab::Salvage]{
            filter.snapshot.tab=Some(tab);
            assert!(!filter.matches(&gear,&forms));
        }
    }
    #[test]
    fn unfiltered_recipe_detail_pages_cover_full_material_and_output_lists(){
        assert_eq!(detail_page_count(0,0),1);
        assert_eq!(detail_page_count(7,4),1);
        assert_eq!(detail_page_count(8,4),2);
        assert_eq!(detail_page_count(7,9),3);
        assert_eq!(detail_page_count(25,1),4);
    }
    #[test]
    fn basic_skill_override_is_explicit_and_does_not_apply_to_changed_recipe() {
        let mut filter=Filter::default();
        filter.snapshot.active=true;
        let recipe=RecipeDef {form:FormId(12),skill:Some((41,30)),ingredients:vec![(FormId(2),1)],
            outputs:vec![(FormId(3),2)],..Default::default()};
        assert_eq!(filter.apply_skill(recipe.clone()).skill,recipe.skill);
        filter.basic_recipes.insert(recipe.form,recipe.clone());
        assert_eq!(filter.apply_skill(recipe.clone()).skill,None);
        let mut changed=recipe.clone();
        changed.outputs[0].1=3;
        assert_eq!(filter.apply_skill(changed).skill,recipe.skill);
        filter.snapshot.active=false;
        assert_eq!(filter.apply_skill(recipe.clone()).skill,recipe.skill);
    }
    #[test]
    fn salvage_category_uses_actual_record_type() {
        assert!(SalvageCategory::Weapons.accepts(Some(*b"WEAP")));
        assert!(!SalvageCategory::Junk.accepts(Some(*b"AMMO")));
        assert!(!SalvageCategory::Mods.accepts(Some(*b"MISC")));
        assert_eq!(SalvageSort::Name.next().next(),SalvageSort::Value);
    }
    #[test]
    fn repair_candidate_consumes_exact_donor_without_partial_loss() {
        use fnv_sim::inventory::Extra;
        let target=salvage::Selection{item:FormId(1),extra:Extra{condition:Some(0.3),..Default::default()},quantity:1};
        let part=crate::pipboy::repair::Part{item:FormId(2),extra:Extra{condition:Some(0.4),..Default::default()},name:"Donor".into(),condition:0.4,kit:false};
        let mut inv=fnv_sim::Inventory::default();
        inv.add_extra(target.item,1,target.extra);
        inv.add_extra(part.item,1,part.extra);
        let before=inv.clone();
        let after=repair_candidate(&inv,target,&part,0.6).unwrap();
        assert_eq!(inv,before);
        assert_eq!(after.count(part.item),0);
        assert_eq!(after.count(target.item),1);
        assert!(after.groups().any(|(id,e,_)|id==target.item && e.condition==Some(0.6)));
        assert!(repair_candidate(&inv,target,&part,0.2).is_none());
        let modded=crate::pipboy::repair::Part{extra:Extra{mods:1,..part.extra},..part};
        assert!(repair_candidate(&inv,target,&modded,0.6).is_none());
    }
    #[test]
    fn unfiltered_inventory_keys_navigate_but_never_confirm(){
        let mut s=Snapshot{active:true,tab:Some(Tab::Salvage),..Default::default()};
        s.salvage.rows=(0..9).map(|i|SalvageRow{
            selection:salvage::Selection{item:FormId(i+1),extra:Default::default(),quantity:1},
            owned:1,name:format!("Item {i}"),icon:None,value:None,
        }).collect();
        assert_eq!(inventory_key_action(&s,KeyCode::ArrowDown),Some(ModernButton::SalvageRow(0)));
        s.salvage.selected=Some(s.salvage.rows[6].selection);
        assert_eq!(inventory_key_action(&s,KeyCode::ArrowDown),Some(ModernButton::SalvageRow(7)));
        s.salvage.armed=true;
        assert_eq!(inventory_key_action(&s,KeyCode::ArrowRight),Some(ModernButton::SalvageReview(1)));
        assert_eq!(inventory_key_action(&s,KeyCode::Enter),None);
        s.tab=Some(Tab::Repair);
        assert_eq!(inventory_key_action(&s,KeyCode::PageDown),Some(ModernButton::RepairPage(1)));
        assert_eq!(inventory_key_action(&s,KeyCode::Enter),None);
    }
    #[test]
    fn unfiltered_repair_same_form_requires_two_exact_units(){
        use fnv_sim::inventory::Extra;
        let target=salvage::Selection{item:FormId(1),extra:Extra{condition:Some(0.3),..Default::default()},quantity:1};
        let donor=crate::pipboy::repair::Part{item:target.item,extra:target.extra,name:"Same item".into(),condition:0.3,kit:false};
        let mut inv=fnv_sim::Inventory::default();
        inv.add_extra(target.item,1,target.extra);
        assert!(repair_candidate(&inv,target,&donor,0.6).is_none());
        inv.add_extra(target.item,1,target.extra);
        let before=inv.clone();
        let after=repair_candidate(&inv,target,&donor,0.6).unwrap();
        assert_eq!(inv,before);
        assert_eq!(after.count(target.item),1);
        assert!(after.groups().any(|(id,e,n)|id==target.item && e.condition==Some(0.6) && n==1));
        assert!(repair_candidate(&inv,salvage::Selection{quantity:2,..target},&donor,0.6).is_none());
        assert!(!safe_repair_extra(Extra{condition:Some(-0.2),..Default::default()}));
    }
    #[test]
    fn salvage_review_has_no_fixed_batch_or_recovery_row_cap() {
        let mut view=SalvageView {batch_labels:(0..20).map(|i|format!("Item {i}")).collect(),
            recovered:(0..25).map(|i|(format!("Material {i}"),1)).collect(),..Default::default()};
        assert_eq!(view.review_lines().len(),47);
        assert_eq!(view.review_pages(),6);
        view.reviewed=5;view.review_page=5;
        assert!(!view.review_complete());
        view.reviewed=6;
        assert!(view.review_complete());
        view.review_page=0;
        assert!(!view.review_complete());
    }
    #[test]
    fn salvage_batch_is_explicit_and_never_implicitly_includes_selected_row() {
        let selection=salvage::Selection {item:FormId(1),extra:Default::default(),quantity:2};
        let other=salvage::Selection {item:FormId(2),..selection};
        let view=SalvageView {selected:Some(selection),batch:vec![other],..Default::default()};
        assert_eq!(view.plan(),vec![other]);
        assert_eq!(SalvageView {selected:Some(selection),..Default::default()}.plan(),vec![selection]);
        assert!(same_group(selection,salvage::Selection {quantity:1,..selection}));
        assert!(!same_group(selection,other));
    }
    #[test]
    fn ammo_family_requires_unique_loaded_list_membership() {
        let families=unique_families(BTreeMap::from([
            (FormId(1),BTreeSet::from([FormId(10)])),
            (FormId(2),BTreeSet::from([FormId(10),FormId(11)])),
        ]));
        assert_eq!(families.get(&FormId(1)),Some(&FormId(10)));
        assert!(!families.contains_key(&FormId(2)));
    }
    #[test]
    fn stations_expand_only_between_unique_top_level_categories() {
        use fnv_game::crafting::RecipeCategoryDef;
        let mut categories = std::collections::HashMap::from([
            (FormId(1),RecipeCategoryDef {name:"Workbench".into(),subcategory:false}),
            (FormId(2),RecipeCategoryDef {name:"Reloading Bench".into(),subcategory:false}),
            (FormId(3),RecipeCategoryDef {name:"Campfire".into(),subcategory:false}),
            (FormId(4),RecipeCategoryDef {name:"Workbench".into(),subcategory:true}),
        ]);
        assert_eq!(counterpart_category(&categories,FormId(1)),Some(FormId(2)));
        assert_eq!(counterpart_category(&categories,FormId(2)),Some(FormId(1)));
        assert_eq!(counterpart_category(&categories,FormId(3)),None);
        assert_eq!(counterpart_category(&categories,FormId(4)),None);
        categories.insert(FormId(5),RecipeCategoryDef {name:"Workbench".into(),subcategory:false});
        assert_eq!(counterpart_category(&categories,FormId(2)),None);
    }
    #[test]
    fn quantity_totals_do_not_overflow() {
        assert_eq!(quantity_need(u32::MAX, u32::MAX), u64::from(u32::MAX).pow(2));
        assert_eq!(quantity_need(3, 5), 15);
    }
}
