//! Universal Salvage: exact inventory candidates and restricted native commit.
//! Unsupported record/instance state fails closed; no fabricated content mappings.
use fnv_sim::{FormId, inventory::{Extra, Inventory, Pick}};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, serde::Deserialize)]
pub enum Material {
    ScrapMetal, ScrapElectronics, ScrapPolymer, Wood, Rubber, Cloth, Leather,
    Glass, Adhesive, DuctTape, MechanicalParts, Springs, Fasteners, PrecisionParts,
    ArmorPlates, Lubricant, ElectronicComponents, CircuitBoards, OpticalGlass,
    OpticalComponents, EnergyComponents, AdvancedAlloys, Ceramic, Graphite, Paper,
}
impl Material {
    pub const ALL: [Self; 25] = [
        Self::ScrapMetal, Self::ScrapElectronics, Self::ScrapPolymer, Self::Wood,
        Self::Rubber, Self::Cloth, Self::Leather, Self::Glass, Self::Adhesive,
        Self::DuctTape, Self::MechanicalParts, Self::Springs, Self::Fasteners,
        Self::PrecisionParts, Self::ArmorPlates, Self::Lubricant, Self::ElectronicComponents,
        Self::CircuitBoards, Self::OpticalGlass, Self::OpticalComponents,
        Self::EnergyComponents, Self::AdvancedAlloys, Self::Ceramic, Self::Graphite, Self::Paper,
    ];
}

/// An explicit stable record reference: origin plugin and low 24-bit object ID.
/// No names, guessed categories or current load-order byte are accepted as identity.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StableRecord { pub plugin: String, pub local: u32 }
impl StableRecord {
    pub(super) fn resolve(&self, lo: &fnv_esm::LoadOrder<'_>) -> Option<(FormId,[u8;4])> {
        if self.local == 0 || self.local > 0x00ff_ffff { return None; }
        let mut matches = lo.plugins.iter().enumerate().filter(|(_,p)| p.name.eq_ignore_ascii_case(&self.plugin));
        let (index,_) = matches.next()?;
        if index >= 255 || matches.next().is_some() { return None; }
        let id = FormId(((index as u32)<<24) | self.local);
        let (_,record) = lo.winner(id.0)?;
        if record.header.flags & fnv_esm::raw::record_flags::DELETED != 0 { return None; }
        Some((id,record.header.sig))
    }
}
/// Explicit local authoring alternative: an exact origin plugin and EDID,
/// resolved to a numeric stable identity from the actual loaded records.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NamedRecord { pub plugin:String, pub edid:String }
impl NamedRecord {
    fn stable(&self,lo:&fnv_esm::LoadOrder<'_>,forms:&fnv_sim::forms::FormStore,sig:[u8;4])->Option<StableRecord> {
        if self.edid.trim().is_empty(){return None;}
        let mut plugins=lo.plugins.iter().enumerate().filter(|(_,p)|p.name.eq_ignore_ascii_case(&self.plugin));
        let (index,_)=plugins.next()?;
        if index>=255 || plugins.next().is_some(){return None;}
        let mut records=forms.bases.iter().filter(|(id,base)|id.plugin_index()==index as u8
            && base.sig==sig && base.edid.as_deref().is_some_and(|edid|edid.eq_ignore_ascii_case(&self.edid)));
        let (&id,_)=records.next()?;
        if records.next().is_some(){return None;}
        let record=StableRecord {plugin:self.plugin.clone(),local:id.0&0x00ff_ffff};
        (record.resolve(lo)==Some((id,sig))).then_some(record)
    }
}
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NamedJunkProfile {pub item:NamedRecord,pub yields:BTreeMap<Material,u32>,pub unique:bool}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileSpec {
    pub item: StableRecord,
    pub yields: BTreeMap<Material,u32>,
    pub condition_scaled: bool,
    pub unique: bool,
}
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub materials: BTreeMap<Material,StableRecord>,
    pub profiles: Vec<ProfileSpec>,
    #[serde(default)]
    pub named_materials:BTreeMap<Material,NamedRecord>,
    #[serde(default)]
    pub named_junk:Vec<NamedJunkProfile>,
}
pub struct ResolvedCatalog {
    pub materials: BTreeMap<Material,FormId>,
    pub profiles: BTreeMap<FormId,Profile>,
}
impl ResolvedCatalog {
    /// Explicit coverage report; missing records are never synthesized.
    pub fn missing_materials(&self) -> Vec<Material> {
        Material::ALL.into_iter().filter(|m| !self.materials.contains_key(m)).collect()
    }
}
impl Catalog {
    pub fn from_json(text: &str) -> Result<Self,serde_json::Error> { serde_json::from_str(text) }

    /// The local/MO2 VFS supplies the authored catalog. Keep game-derived
    /// IDs and assets in the user's installation, not the source repository.
    pub fn load_local(play:&crate::PlayData,assets:&nvf_assets::GameData,forms:&fnv_sim::forms::FormStore)->Result<ResolvedCatalog,Error> {
        let bytes=assets.read_at_most("unfiltered\\salvage-catalog.json",4*1024*1024,4*1024*1024)
            .ok_or(Error::MissingCatalog)?.map_err(|_|Error::InvalidMapping)?;
        let mut catalog:Self=serde_json::from_slice(&bytes).map_err(|_|Error::InvalidMapping)?;
        for (material,record) in std::mem::take(&mut catalog.named_materials) {
            let stable=record.stable(play.lo,forms,*b"MISC").ok_or(Error::InvalidMapping)?;
            if catalog.materials.insert(material,stable).is_some(){return Err(Error::InvalidMapping);}
        }
        for spec in std::mem::take(&mut catalog.named_junk) {
            let item=spec.item.stable(play.lo,forms,*b"MISC").ok_or(Error::InvalidMapping)?;
            catalog.profiles.push(ProfileSpec {item,yields:spec.yields,condition_scaled:false,unique:spec.unique});
        }
        catalog.resolve(play.lo)
    }

    /// Resolve only explicit authored profiles against actual winning loaded records.
    /// No default yields or invented plugin IDs. Currency/extras/quest/hotkey policy
    /// is still checked by the future live adapter, not inferred from record type.
    pub fn resolve(&self, lo: &fnv_esm::LoadOrder<'_>) -> Result<ResolvedCatalog,Error> {
        if !self.named_materials.is_empty() || !self.named_junk.is_empty(){return Err(Error::InvalidMapping);}
        let mut materials = BTreeMap::new();
        let mut ids = BTreeSet::new();
        for (&key,source) in &self.materials {
            let (id,sig) = source.resolve(lo).ok_or(Error::InvalidMapping)?;
            if &sig != b"MISC" || !ids.insert(id) { return Err(Error::InvalidMapping); }
            materials.insert(key,id);
        }
        let mut profiles = BTreeMap::new();
        for spec in &self.profiles {
            let (id,sig) = spec.item.resolve(lo).ok_or(Error::InvalidMapping)?;
            if !matches!(&sig,b"WEAP"|b"ARMO"|b"MISC"|b"IMOD") || ids.contains(&id)
                || spec.yields.is_empty() || spec.yields.iter().any(|(m,n)| *n == 0 || !materials.contains_key(m)) {
                return Err(Error::InvalidMapping);
            }
            if profiles.insert(id,Profile { item:id,yields:spec.yields.clone(),condition_scaled:spec.condition_scaled,unique:spec.unique }).is_some() {
                return Err(Error::InvalidMapping);
            }
        }
        Ok(ResolvedCatalog { materials,profiles })
    }
}

#[derive(Clone, Debug)]
pub struct Profile {
    pub item: FormId,
    pub yields: BTreeMap<Material, u32>,
    pub condition_scaled: bool,
    pub unique: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Selection {
    pub item: FormId,
    pub extra: Extra,
    pub quantity: u32,
}

/// Must be resolved from current World state, never from an old UI preview.
#[derive(Clone, Copy, Debug, Default)]
pub struct Protection {
    pub quest: bool,
    pub favorite: bool,
    pub unique_confirmed: bool,
    pub irreversible_confirmed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    MissingProfile, InvalidQuantity, Protected, Confirmation, AmbiguousInstance,
    InvalidMapping, UnsupportedAttachment, NoYield, Overflow, StaleInventory, MissingInventory, MissingCatalog,
    ScriptedOrOverridden, RecipeCycle,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Recovery {
    pub materials: BTreeMap<FormId, u32>,
    pub attachments: BTreeMap<FormId, u32>,
}

fn add_count(map: &mut BTreeMap<FormId,u32>, item: FormId, count: u32) -> Result<(),Error> {
    if count == 0 { return Ok(()); }
    let entry = map.entry(item).or_default();
    *entry = entry.checked_add(count).filter(|n| *n <= i32::MAX as u32).ok_or(Error::Overflow)?;
    Ok(())
}

/// Approved working multiplier, with no minimum Repair skill.
pub fn yield_one(base: u32, condition: Option<f32>, repair: f32, scaled: bool) -> Result<u32,Error> {
    if !scaled { return Ok(base); }
    let condition = condition.unwrap_or(1.0);
    if !condition.is_finite() || !repair.is_finite() { return Err(Error::InvalidMapping); }
    let c = f64::from(condition.clamp(0.0,1.0));
    let r = f64::from(repair.clamp(0.0,100.0))/100.0;
    Ok((f64::from(base)*(0.4+0.6*c)*(0.75+0.25*r)).floor() as u32)
}

/// A preview is an immutable plan for one exact inventory state. The candidate
/// is built on a clone and may be discarded without any side effect.
pub struct Candidate {
    before: Inventory,
    after: Inventory,
    recovery: Recovery,
}
impl Candidate {
    pub fn recovery(&self) -> &Recovery { &self.recovery }

    /// The caller validates World protections before publishing this inventory swap.
    pub fn apply_to(self, inventory: &mut Inventory) -> Result<Recovery,Error> {
        if *inventory != self.before { return Err(Error::StaleInventory); }
        *inventory = self.after;
        Ok(self.recovery)
    }
}

/// A single selection and its verified, current policy/record inputs.
pub struct BatchEntry<'a> {
    pub selection: Selection,
    pub profile: &'a Profile,
    pub slots: [Option<FormId>;3],
    pub protection: Protection,
}

/// Read-only plan for one group. Inputs must be exact current winning records.
/// The World adapter verifies weapon slot mappings against the loaded IMOD records.
/// Equipped and ambiguous inventory groups fail closed.
pub fn preview(
    inventory: &Inventory, selection: Selection, profile: &Profile,
    materials: &BTreeMap<Material,FormId>, slots: [Option<FormId>;3],
    repair: f32, protection: Protection,
) -> Result<Candidate,Error> {
    preview_batch(inventory, &[BatchEntry { selection, profile, slots, protection }], materials, repair)
}

/// Build one all-or-nothing candidate from the original inventory. Remove every
/// selected group before granting anything: a recovered attachment cannot become
/// an input to another row of the same batch. Repeated selections must still fit
/// the original owned quantity. The live World adapter is deliberately separate.
pub fn preview_batch(
    inventory: &Inventory, entries: &[BatchEntry<'_>],
    materials: &BTreeMap<Material,FormId>, repair: f32,
) -> Result<Candidate,Error> {
    if entries.is_empty() { return Err(Error::InvalidQuantity); }
    let mut after = inventory.clone();
    let mut recovery = Recovery::default();
    for entry in entries {
        let row = remove_and_recover(&mut after, entry.selection, entry.profile,
            materials, entry.slots, repair, entry.protection)?;
        for (id,n) in row.materials { add_count(&mut recovery.materials,id,n)?; }
        for (id,n) in row.attachments { add_count(&mut recovery.attachments,id,n)?; }
    }
    for (&id,&n) in recovery.materials.iter().chain(&recovery.attachments) {
        let n = i32::try_from(n).map_err(|_| Error::Overflow)?;
        let expected = after.count(id).checked_add(n).ok_or(Error::Overflow)?;
        if after.add(id,n) != expected { return Err(Error::Overflow); }
    }
    Ok(Candidate { before: inventory.clone(), after, recovery })
}

fn remove_and_recover(
    inventory: &mut Inventory, selection: Selection, profile: &Profile,
    materials: &BTreeMap<Material,FormId>, slots: [Option<FormId>;3],
    repair: f32, protection: Protection,
) -> Result<Recovery,Error> {
    if selection.item != profile.item { return Err(Error::MissingProfile); }
    let count = i32::try_from(selection.quantity).ok().filter(|n| *n > 0).ok_or(Error::InvalidQuantity)?;
    let e = selection.extra;
    if protection.quest || protection.favorite || inventory.is_equipped(selection.item) || e.equipped || e.live || e.owner.is_some() {
        return Err(Error::Protected);
    }
    if !protection.irreversible_confirmed || (profile.unique && !protection.unique_confirmed) {
        return Err(Error::Confirmation);
    }
    // Extra::magazine records a load count. Combat restores it from ammo
    // already carried, so dismantling must never grant a second copy.
    let material_ids: BTreeSet<_> = materials.values().copied().collect();
    if material_ids.len() != materials.len() || material_ids.contains(&FormId(0)) || material_ids.contains(&selection.item) {
        return Err(Error::InvalidMapping);
    }
    let available: i64 = inventory.groups().filter(|(id,extra,_)| *id == selection.item && *extra == e)
        .map(|(_,_,n)| i64::from(n)).sum();
    if available < i64::from(count) { return Err(Error::AmbiguousInstance); }
    let removed = inventory.take_at(selection.item,count,Pick::row(e.condition,e.mods));
    if removed.iter().map(|(_,n)| i64::from(*n)).sum::<i64>() != i64::from(count)
        || removed.iter().any(|(extra,_)| *extra != e) { return Err(Error::AmbiguousInstance); }

    let mut recovery = Recovery::default();
    for (&material,&base) in &profile.yields {
        let id = *materials.get(&material).ok_or(Error::InvalidMapping)?;
        let n = yield_one(base,e.condition,repair,profile.condition_scaled)?
            .checked_mul(selection.quantity).ok_or(Error::Overflow)?;
        add_count(&mut recovery.materials,id,n)?;
    }
    if e.mods & !0b111 != 0 { return Err(Error::UnsupportedAttachment); }
    let mut distinct = BTreeSet::new();
    for (index,slot) in slots.into_iter().enumerate() {
        if e.mods & (1 << index) == 0 { continue; }
        let id = slot.ok_or(Error::UnsupportedAttachment)?;
        if id == FormId(0) || id == selection.item || material_ids.contains(&id) || !distinct.insert(id) {
            return Err(Error::UnsupportedAttachment);
        }
        add_count(&mut recovery.attachments,id,selection.quantity)?;
    }
    if recovery.materials.is_empty() && recovery.attachments.is_empty() { return Err(Error::NoYield); }
    Ok(recovery)
}

/// Read-only player-inventory adapter. The supplied catalog must have been
/// resolved against this PlayData's current load order. No direct mutation,
/// no caller-supplied quest or favorite flags, and no fabricated durability.
/// All hotkeyed copies of a form are protected conservatively.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerPreview {
    pub recovery: Recovery,
    pub requires_unique_confirmation: bool,
}

fn hotkeyed(hotkeys: &crate::hotkeys::Hotkeys, id: FormId) -> bool {
    hotkeys.0.iter().flatten().any(|slot| slot.item == id.0)
}

fn protected_record(world: &fnv_sim::World<'_>, hotkeys: &crate::hotkeys::Hotkeys, id: FormId) -> bool {
    world.is_quest_item(id) || hotkeyed(hotkeys,id) || world.effective_non_playable(id)
}

fn eligible_source(world: &fnv_sim::World<'_>, id: FormId) -> bool {
    use fnv_sim::forms::ItemKind;
    let Some(item) = world.resolve_item(id) else { return false; };
    let Some(base) = world.forms.get(id) else { return false; };
    // Caps001 is the engine's documented caps record. Explicitly exclude the
    // currency EDIDs as well as native CMNY/CHIP kinds; catalog authors still
    // must audit any mod-defined currency represented as ordinary MISC.
    let currency = base.edid.as_deref().is_some_and(|edid| {
        ["Caps001","MoneyNCR5","MoneyNCR20","MoneyNCR100","MoneyLegion1","MoneyLegion25","MoneyLegion100"]
            .iter().any(|name| edid.eq_ignore_ascii_case(name))
    });
    !id.is_dynamic() && !currency && item.money.is_none() && !item.cant_drop
        && matches!(item.kind,ItemKind::Weapon|ItemKind::Armor|ItemKind::Misc|ItemKind::ItemMod)
}

fn player_candidate(
    play: &crate::PlayData, world: &fnv_sim::World<'_>, hotkeys: &crate::hotkeys::Hotkeys,
    catalog: &ResolvedCatalog, selections: &[Selection], repair: f32,
) -> Result<(Candidate,bool),Error> {
    let inv = world.inspect_inventory(FormId::PLAYER_REF).map_err(|_| Error::MissingInventory)?;
    let mut entries = Vec::new();
    let mut unique = false;
    for &selection in selections {
        let id = selection.item;
        let profile = catalog.profiles.get(&id).ok_or(Error::MissingProfile)?;
        if !eligible_source(world,id) || protected_record(world,hotkeys,id) { return Err(Error::Protected); }
        let slots = if world.forms.sig(id) == Some(*b"WEAP") {
            let item = world.resolve_item(id).ok_or(Error::InvalidMapping)?;
            let traits = item.weapon_traits.as_ref().ok_or(Error::UnsupportedAttachment)?;
            let record = fnv_actor::records::ActorForms::weapon_record(play.lo,play.schema,id)
                .ok_or(Error::UnsupportedAttachment)?;
            // Dynamic addons and runtime overrides have no verified recovery path yet.
            if !record.addons.is_empty() || (selection.extra.mods != 0 && world.item_override(id).is_some()) {
                return Err(Error::UnsupportedAttachment);
            }
            traits.mods
        } else {
            if selection.extra.mods != 0 { return Err(Error::UnsupportedAttachment); }
            [None;3]
        };
        for (index,slot) in slots.iter().enumerate() {
            if selection.extra.mods & (1 << index) == 0 { continue; }
            let id = slot.ok_or(Error::UnsupportedAttachment)?;
            if world.forms.sig(id) != Some(*b"IMOD") || !eligible_source(world,id) || protected_record(world,hotkeys,id) {
                return Err(Error::UnsupportedAttachment);
            }
        }
        unique |= profile.unique;
        // Confirmation is intentionally bypassed only to compute a read-only
        // preview. No Candidate or apply capability escapes this function.
        entries.push(BatchEntry { selection,profile,slots,protection:Protection {
            irreversible_confirmed:true,unique_confirmed:true,..Default::default()
        } });
    }
    let plan = preview_batch(inv,&entries,&catalog.materials,repair)?;
    for &id in plan.recovery().materials.keys() {
        if world.forms.sig(id) != Some(*b"MISC") || !eligible_source(world,id) || protected_record(world,hotkeys,id) {
            return Err(Error::InvalidMapping);
        }
    }
    Ok((plan,unique))
}

pub fn preview_player(
    play: &crate::PlayData, world: &fnv_sim::World<'_>, hotkeys: &crate::hotkeys::Hotkeys,
    catalog: &ResolvedCatalog, selections: &[Selection], repair: f32,
) -> Result<PlayerPreview,Error> {
    let (plan,unique)=player_candidate(play,world,hotkeys,catalog,selections,repair)?;
    Ok(PlayerPreview { recovery:plan.recovery().clone(),requires_unique_confirmation:unique })
}

/// The same live safety gate is used by the visible preview and commit.
/// A rejected recipe cycle or scripted record must not offer a confirm button.
fn validate_live_plan(game:&fnv_game::Game<'_>,selections:&[Selection],recovery:&Recovery)->Result<(),Error>{
    let affected=selections.iter().map(|s|s.item)
        .chain(recovery.materials.keys().copied())
        .chain(recovery.attachments.keys().copied());
    for id in affected {
        if game.data.script_of_base(id).is_some() || game.world.forms.get(id).is_none_or(|b|b.script.is_some())
            || game.world.item_override(id).is_some() || game.world.equip_lock(FormId::PLAYER_REF,id).is_some() {
            return Err(Error::ScriptedOrOverridden);
        }
    }
    let sources:BTreeSet<_>=selections.iter().map(|s|s.item).collect();
    if game.data.recipe_produces_any(&sources)!=Some(false) {return Err(Error::RecipeCycle);}
    Ok(())
}

pub(super) fn preview_player_checked(
    play:&crate::PlayData,game:&fnv_game::Game<'_>,hotkeys:&crate::hotkeys::Hotkeys,
    catalog:&ResolvedCatalog,selections:&[Selection],repair:f32,
)->Result<PlayerPreview,Error>{
    let preview=preview_player(play,&game.world,hotkeys,catalog,selections,repair)?;
    validate_live_plan(game,selections,&preview.recovery)?;
    Ok(preview)
}

fn verify_confirmation(expected:&PlayerPreview,recovery:&Recovery,unique:bool,unique_confirmed:bool)->Result<(),Error> {
    if unique && !unique_confirmed {return Err(Error::Confirmation);}
    if expected.requires_unique_confirmation!=unique || &expected.recovery!=recovery {
        return Err(Error::StaleInventory);
    }
    Ok(())
}

/// Rebuild and compare the complete recovery against the displayed preview.
/// Restrict the first live slice to unambiguously supported, unscripted
/// records; reject anything produced by a recipe until the whole cycle
/// (including multi-output recipes) has been audited. Existing engine inventory
/// observer sees OnAdd; no artificial drop or equipment event is generated.
#[allow(clippy::too_many_arguments)]
pub(super) fn commit_player(
    play:&crate::PlayData, game:&mut fnv_game::Game<'_>,
    hotkeys:&crate::hotkeys::Hotkeys,catalog:&ResolvedCatalog,selections:&[Selection],
    repair:f32,expected:&PlayerPreview,unique_confirmed:bool,
)->Result<Recovery,Error> {
    let (plan,unique)=player_candidate(play,&game.world,hotkeys,catalog,selections,repair)?;
    verify_confirmation(expected,plan.recovery(),unique,unique_confirmed)?;
    validate_live_plan(game,selections,plan.recovery())?;
    let inventory=game.world.inventory_mut(FormId::PLAYER_REF).map_err(|_|Error::MissingInventory)?;
    let result=plan.apply_to(inventory)?;
    game.world.prune_equip_locks(FormId::PLAYER_REF);
    Ok(result)
}

/// Base-record value comparison for local catalog auditing. Not actual vendor
/// prices (condition, perks and merchant multipliers are separate).
pub fn profile_base_values(world:&fnv_sim::World<'_>,catalog:&ResolvedCatalog,profile:&Profile)->Option<(u64,u64)> {
    let value=|id|world.resolve_item(id)?.value.and_then(|v|u64::try_from(v).ok());
    let source=value(profile.item)?;
    let mut recovery=0u64;
    for (material,count) in &profile.yields {
        let id=*catalog.materials.get(material)?;
        recovery=recovery.checked_add(value(id)?.checked_mul(u64::from(*count))?)?;
    }
    Some((source,recovery))
}

/// Reject a direct craft -> dismantle loop unless recovery is a strict subset
/// of the crafting inputs, for the same number of crafted units. Multi-recipe
/// conversion and vendor-economy audit is a separate required gate.
pub fn direct_cycle_loses_material(
    consumed: &BTreeMap<FormId,u32>, recovered: &BTreeMap<FormId,u32>,
) -> bool {
    recovered.iter().all(|(id,n)| *n <= consumed.get(id).copied().unwrap_or(0))
        && consumed.iter().any(|(id,n)| *n > recovered.get(id).copied().unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (Inventory,Selection,Profile,BTreeMap<Material,FormId>) {
        let item = FormId(1);
        let extra = Extra { condition: Some(0.5), mods: 1, ..Default::default() };
        let mut inventory = Inventory::default();
        inventory.add_extra(item,2,extra);
        let selection = Selection { item,extra,quantity:2 };
        let profile = Profile { item,yields:BTreeMap::from([(Material::ScrapMetal,10)]),condition_scaled:true,unique:false };
        (inventory,selection,profile,BTreeMap::from([(Material::ScrapMetal,FormId(2))]))
    }
    fn confirm() -> Protection { Protection { irreversible_confirmed:true,..Default::default() } }
    #[test]
    fn preview_recovers_mods_once_and_commit_matches() {
        let (mut inv,s,p,m) = fixture();
        let plan = preview(&inv,s,&p,&m,[Some(FormId(3)),None,None],100.0,confirm()).unwrap();
        assert_eq!(inv.count(s.item),2);
        assert_eq!(plan.recovery().materials[&FormId(2)],14);
        assert_eq!(plan.recovery().attachments[&FormId(3)],2);
        plan.apply_to(&mut inv).unwrap();
        assert_eq!(inv.count(s.item),0);
        assert_eq!(inv.count(FormId(2)),14);
        assert_eq!(inv.count(FormId(3)),2);
    }
    #[test]
    fn stored_magazine_never_grants_a_second_copy_of_carried_ammo() {
        let (_, selection, profile, materials) = fixture();
        let selection = Selection {
            extra: Extra { magazine: Some(5), ..selection.extra },
            ..selection
        };
        let ammo = FormId(4);
        let mut inventory = Inventory::default();
        inventory.add_extra(selection.item, 2, selection.extra);
        inventory.add(ammo, 12);
        let saved = serde_json::to_string(&inventory).unwrap();
        let mut inventory: Inventory = serde_json::from_str(&saved).unwrap();
        let slots = [Some(FormId(3)), None, None];

        let plan = preview(&inventory, selection, &profile, &materials, slots, 100.0, confirm()).unwrap();
        plan.apply_to(&mut inventory).unwrap();
        assert_eq!(inventory.count(selection.item), 0);
        assert_eq!(inventory.count(ammo), 12);
        assert_eq!(inventory.count(FormId(3)), 2);
        let saved = serde_json::to_string(&inventory).unwrap();
        let inventory: Inventory = serde_json::from_str(&saved).unwrap();
        assert_eq!(inventory.count(ammo), 12);
        assert!(matches!(
            preview(&inventory, selection, &profile, &materials, slots, 100.0, confirm()),
            Err(Error::AmbiguousInstance)
        ));
    }

    #[test]
    fn refuses_quest_favorite_stale_and_unknown_mods() {
        let (mut inv,s,p,m) = fixture();
        let slots = [Some(FormId(3)),None,None];
        assert!(matches!(preview(&inv,s,&p,&m,slots,100.0,Protection { quest:true,..confirm() }),Err(Error::Protected)));
        assert!(matches!(preview(&inv,s,&p,&m,slots,100.0,Protection { favorite:true,..confirm() }),Err(Error::Protected)));
        assert!(matches!(preview(&inv,s,&p,&m,[None;3],100.0,confirm()),Err(Error::UnsupportedAttachment)));
        let plan = preview(&inv,s,&p,&m,slots,100.0,confirm()).unwrap();
        inv.add(FormId(4),1);
        assert_eq!(plan.apply_to(&mut inv),Err(Error::StaleInventory));
        assert_eq!(inv.count(s.item),2);
    }
    #[test]
    fn bulk_preview_combines_rows_and_rejects_overselection_atomically() {
        let (mut inv,s,p,m) = fixture();
        let one = Selection { quantity:1,..s };
        let row = || BatchEntry { selection:one,profile:&p,slots:[Some(FormId(3)),None,None],protection:confirm() };
        let before = inv.clone();
        assert!(matches!(preview_batch(&inv,&[row(),row(),row()],&m,100.0),Err(Error::AmbiguousInstance)));
        assert_eq!(inv,before);
        let plan = preview_batch(&inv,&[row(),row()],&m,100.0).unwrap();
        assert_eq!(plan.recovery().materials[&FormId(2)],14);
        assert_eq!(plan.recovery().attachments[&FormId(3)],2);
        assert_eq!(inv,before);
        plan.apply_to(&mut inv).unwrap();
        assert_eq!(inv.count(s.item),0);
        assert_eq!(inv.count(FormId(3)),2);
    }
    #[test]
    fn bulk_cannot_consume_recovered_attachment_or_bypass_protection() {
        let (mut inv,s,p,m) = fixture();
        let mod_id = FormId(3);
        let loose = Profile { item:mod_id,yields:BTreeMap::from([(Material::ScrapMetal,1)]),condition_scaled:false,unique:false };
        let loose_selection = Selection { item:mod_id,extra:Extra::default(),quantity:1 };
        let weapon = || BatchEntry { selection:s,profile:&p,slots:[Some(mod_id),None,None],protection:confirm() };
        let attachment = |protection| BatchEntry { selection:loose_selection,profile:&loose,slots:[None;3],protection };
        let before = inv.clone();
        assert!(matches!(preview_batch(&inv,&[weapon(),attachment(confirm())],&m,100.0),Err(Error::AmbiguousInstance)));
        assert_eq!(inv,before);
        inv.add(mod_id,1);
        let before = inv.clone();
        assert!(matches!(preview_batch(&inv,&[weapon(),attachment(Protection { favorite:true,..confirm() })],&m,100.0),Err(Error::Protected)));
        assert_eq!(inv,before);
        let plan = preview_batch(&inv,&[weapon(),attachment(confirm())],&m,100.0).unwrap();
        plan.apply_to(&mut inv).unwrap();
        assert_eq!(inv.count(mod_id),2);
        assert_eq!(inv.count(FormId(2)),15);
    }
    #[test]
    fn bulk_overflow_leaves_original_inventory_untouched() {
        let (mut inv,s,p,m) = fixture();
        inv.add(FormId(2),i32::MAX-10);
        let before = inv.clone();
        let row = BatchEntry { selection:s,profile:&p,slots:[Some(FormId(3)),None,None],protection:confirm() };
        assert!(matches!(preview_batch(&inv,&[row],&m,100.0),Err(Error::Overflow)));
        assert_eq!(inv,before);
    }
    #[test]
    fn player_preview_policy_protects_all_copies_in_hotkey_slots() {
        let mut keys = crate::hotkeys::Hotkeys::default();
        keys.0[3] = Some(crate::hotkeys::Slot::new(42,1));
        assert!(hotkeyed(&keys,FormId(42)));
        assert!(!hotkeyed(&keys,FormId(43)));
        let catalog = ResolvedCatalog { materials:BTreeMap::from([(Material::ScrapMetal,FormId(2))]),profiles:BTreeMap::new() };
        assert_eq!(catalog.missing_materials().len(),24);
        assert!(!catalog.missing_materials().contains(&Material::ScrapMetal));
    }
    #[test]
    fn catalog_requires_explicit_record_identity_and_known_material_keys() {
        let text = r#"{"materials":{"ScrapMetal":{"plugin":"Example.esp","local":123}},"profiles":[]}"#;
        assert!(Catalog::from_json(text).is_ok());
        assert!(Catalog::from_json(&text.replace("ScrapMetal","Unknown")).is_err());
        assert!(Catalog::from_json(&text.replace("local","name")).is_err());
    }
    #[test]
    fn native_confirmation_checks_unique_and_exact_recovery() {
        let recovery=Recovery {materials:BTreeMap::from([(FormId(2),3)]),attachments:BTreeMap::new()};
        let expected=PlayerPreview {recovery:recovery.clone(),requires_unique_confirmation:true};
        assert_eq!(verify_confirmation(&expected,&recovery,true,false),Err(Error::Confirmation));
        assert_eq!(verify_confirmation(&expected,&recovery,true,true),Ok(()));
        assert_eq!(verify_confirmation(&expected,&recovery,false,true),Err(Error::StaleInventory));
        let mut changed=recovery.clone();
        changed.materials.insert(FormId(2),4);
        assert_eq!(verify_confirmation(&expected,&changed,true,true),Err(Error::StaleInventory));
    }
    #[test]
    fn named_junk_profiles_require_explicit_plugin_edid_and_material_keys() {
        let text=r#"{"materials":{},"profiles":[],"named_materials":{"ScrapMetal":{"plugin":"Example.esp","edid":"MaterialA"}},"named_junk":[{"item":{"plugin":"Example.esp","edid":"JunkA"},"yields":{"ScrapMetal":2},"unique":false}]}"#;
        let catalog=Catalog::from_json(text).unwrap();
        assert_eq!(catalog.named_junk.len(),1);
        assert!(Catalog::from_json(&text.replace("edid","name")).is_err());
        assert!(Catalog::from_json(&text.replace("ScrapMetal","Unknown")).is_err());
    }
    #[test]
    fn no_recursive_materials_or_direct_profitable_cycle() {
        let (inv,s,p,_) = fixture();
        let m = BTreeMap::from([(Material::ScrapMetal,s.item)]);
        assert!(matches!(preview(&inv,s,&p,&m,[None;3],100.0,confirm()),Err(Error::InvalidMapping)));
        let used = BTreeMap::from([(FormId(2),10)]);
        assert!(direct_cycle_loses_material(&used,&BTreeMap::from([(FormId(2),9)])));
        assert!(!direct_cycle_loses_material(&used,&used));
        assert!(!direct_cycle_loses_material(&used,&BTreeMap::from([(FormId(3),1)])));
        assert_eq!(Material::ALL.len(),25);
    }
}
