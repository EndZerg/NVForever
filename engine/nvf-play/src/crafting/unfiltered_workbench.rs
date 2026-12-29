//! Opt-in native Modern Workbench first slice: actual station recipes, verified
//! WMI compatibility search, native input/quantity/transaction path. Repair and
//! salvage are not yet wired and stay visibly disabled.
use super::{at, recipe_window, spawn_prompt, text, wrapped, RecipeButton, RecipeLook, RecipeMenu, RecipeRoot, View};
use crate::unfiltered_ui::{INK, PANEL, TRACK};
use crate::ui_pointer::{Button, PointerState};
use bevy::input::{ButtonState, keyboard::KeyboardInput};
use bevy::prelude::*;
use fnv_game::crafting::RecipeDef;
use fnv_sim::{FormId, forms::FormStore};
use nvf_assets::GameData;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tab { Weapons, Ammo, Gear, Repair, Salvage }
impl Tab {
    const ALL: [Self; 5] = [Self::Weapons, Self::Ammo, Self::Gear, Self::Repair, Self::Salvage];
    fn name(self) -> &'static str {
        match self { Self::Weapons => "Weapons", Self::Ammo => "Ammo", Self::Gear => "Gear",
            Self::Repair => "Repair", Self::Salvage => "Salvage" }
    }
    fn enabled(self) -> bool { matches!(self, Self::Weapons | Self::Ammo | Self::Gear) }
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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Snapshot {
    pub(super) active: bool,
    tab: Option<Tab>,
    ammo_mode: AmmoMode,
    query: String,
    editing: bool,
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
    aliases: BTreeMap<FormId, Vec<String>>,
    basic_recipes: BTreeMap<FormId,RecipeDef>,
}
impl Filter {
    pub(super) fn editing(&self) -> bool { self.snapshot.editing }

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
        if self.snapshot.query.is_empty() { return; }
        for (&id, base) in &forms.bases {
            if &base.sig != b"WEAP" { continue; }
            let Some(item) = forms.item(id) else { continue; };
            let Some(weapon) = item.weapon_traits.as_ref() else { continue; };
            let Some(form) = forms.get(id) else { continue; };
            let mut names: Vec<String> = form.name.iter().chain(form.edid.iter()).cloned().collect();
            // Use explicit NAM0 links and actual FLST members, never guessed caliber.
            if let Some(ammo) = weapon.ammo {
                let mut pending = vec![ammo];
                let mut seen = std::collections::BTreeSet::new();
                while let Some(ammo) = pending.pop() {
                    if !seen.insert(ammo) { continue; }
                    match forms.sig(ammo).as_ref() {
                        Some(b"AMMO") => {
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
    }

    pub(super) fn matches(&self, recipe: &RecipeDef, forms: &FormStore) -> bool {
        if !self.snapshot.active { return true; }
        if let Some(tab) = self.snapshot.tab {
            if tab == Tab::Ammo {
                if ammo_mode(recipe, |id| forms.sig(id)) != Some(self.snapshot.ammo_mode) { return false; }
            } else if !recipe.outputs.iter().any(|(id, n)| *n > 0 && output_tab(forms.sig(*id)) == Some(tab)) { return false; }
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
fn search_matches(query: &str, values: &[String]) -> bool {
    let hay: Vec<_> = values.iter().map(|s| normalize(s)).collect();
    query.split_whitespace().map(normalize).filter(|s| !s.is_empty())
        .all(|q| hay.iter().any(|s| s.contains(&q)))
}

#[derive(Component, Clone, Copy)]
pub(super) enum ModernButton { Search, Clear, Reset, Tab(Tab), AmmoMode(AmmoMode) }

/// Search owns the physical input while focused, preventing W/A/S/E/Enter from
/// navigating, crafting or closing the recipe menu while typing. The original
/// menu continues to own all actual crafting.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn input(
    mut menu: ResMut<RecipeMenu>,
    sim: Res<crate::sim::SimState>,
    script: Option<Res<crate::script::ScriptState>>,
    tiles: Option<Res<crate::tiles::vanilla::TileMenus>>,
    tiled: Option<Res<crate::tiles::recipe_menu::RecipeTiles>>,
    console: Option<Res<crate::console::Console>>,
    keyboard: Option<Res<Messages<KeyboardInput>>>,
    mut cursor: Local<bevy::ecs::message::MessageCursor<KeyboardInput>>,
    buttons: Query<(&PointerState, &ModernButton), Changed<PointerState>>,
    options: Option<Res<crate::hud::unfiltered_settings::Options>>,
    (play,assets):(Option<Res<crate::PlayWorld>>,Option<Res<GameData>>),
) {
    let events: Vec<_> = match keyboard.as_deref() {
        Some(messages) => cursor.read(messages).collect(),
        None => Vec::new(),
    };
    let Some(open) = menu.0.as_mut() else { return; };
    let active = options.as_ref().is_some_and(|o| o.workbench)
        && tiles.as_ref().is_some_and(|t| !t.recipe) && tiled.as_ref().is_none_or(|t| t.menu.is_none());
    let filter = &mut open.modern;
    filter.consumed = false;
    if filter.snapshot.active != active {
        *filter = Filter::default();
        filter.snapshot.active = active;
        if let (true,Some(play),Some(assets),Some(rt))=(active,play.as_ref(),assets.as_ref(),script.as_ref().and_then(|s|s.rt.as_ref())) {
            filter.load_skill_policy(&play.0,assets,rt.game.data);
        }
        if !active {
            open.selected = 0;
            open.first = 0;
            open.quantity = None;
        }
        open.drawn = None;
    }
    if !active || open.quantity.is_some() || !crate::console::no_console(console) { return; }
    let before = filter.snapshot.clone();
    let before_filter = open.filter;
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
            ModernButton::Tab(tab) if tab.enabled() => {
                filter.snapshot.tab = if filter.snapshot.tab == Some(tab) { None } else { Some(tab) };
                filter.snapshot.editing = false;
                open.filter = 0;
            }
            ModernButton::Tab(_) => {},
            ModernButton::AmmoMode(mode) => {
                filter.snapshot.ammo_mode = mode;
                filter.snapshot.editing = false;
                open.filter = 0;
            }
        }
    }
    if filter.snapshot.editing {
        filter.consumed = true;
        for event in events {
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
        filter.rebuild(sim.forms, script.as_ref().and_then(|s| s.rt.as_ref().map(|rt| rt.game.data)));
        open.selected = 0;
        open.first = 0;
        open.pointer_pick = false;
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

/// All row/action IDs refer to the unchanged native View and normal-service guard.
/// Oversized ingredient lists retain stock UI instead of clipping required data.
pub(super) fn supports_layout(v: &View, look: &RecipeLook) -> bool {
    let amount = v.quantity.map_or(1, |(amount, _)| amount.max(1) as u32);
    (v.modern.tab != Some(Tab::Ammo) || (v.modern_outputs.len() <= 4 && v.modern_outputs.iter().all(|(id,name,have,made)| look.row.width(name) <= 235.0
        && look.row.width(&output_line(v,*id,*have,*made,amount))<=235.0))) && v.ingredients.len() <= 7 && v.ingredients.iter().all(|(_, name, have, need)| {
        look.row.width(&format!("{name}  {have}/{}", quantity_need(*need, amount))) <= 355.0
    })
}

pub(super) fn fallback_controls(root: &mut ChildSpawnerCommands, look: &RecipeLook) {
    let node = Node { position_type: PositionType::Absolute, left: Val::Percent(2.0),
        top: Val::Percent(2.0), width: crate::interface::u(450.0),
        height: crate::interface::u(45.0), ..default() };
    root.spawn((Button, ModernButton::Reset, node, BackgroundColor(PANEL)))
        .with_children(|p| text(p, &look.row, "Stock detail / reset search", 10.0, 5.0, INK));
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn(
    commands: &mut Commands, look: &RecipeLook, v: &View,
    guard: crate::menu::normal_services::Guard, words: &[String;2],
    kit: &mut crate::menu::look::Kit, data: Option<&GameData>, images: &mut Assets<Image>,
    bc: bool, glyphs: &crate::pad::PadGlyphs,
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
                let color = if tab.enabled() { INK } else { MUTED };
                let mut entity = m.spawn((node, BorderColor::all(if active { INK } else { TRACK }),
                    BackgroundColor(if active { TRACK } else { Color::NONE })));
                if tab.enabled() { entity.insert((Button, ModernButton::Tab(tab))); }
                entity.with_children(|b| text(b, &look.row, tab.name(), 14.0, 5.0, color));
            }
            let query = if v.modern.query.is_empty() { "Search recipes or weapons" } else { &v.modern.query };
            m.spawn((Button, ModernButton::Search, Node { overflow: Overflow::clip(), ..panel(24.0, 124.0, 397.0, 43.0) },
                BorderColor::all(if v.modern.editing { INK } else { TRACK }))).with_children(|b|
                    text(b, &look.row, query, 8.0, 4.0, INK));
            m.spawn((Button, ModernButton::Clear, panel(427.0, 124.0, 44.0, 43.0), BorderColor::all(TRACK)))
                .with_children(|b| text(b, &look.row, "X", 12.0, 4.0, INK));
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
                if let Some(icon) = v.icon.as_deref() {
                    let path = format!("textures\\{}", icon.trim_start_matches("textures\\").trim_start_matches("Textures\\"));
                    if let Some((img, _)) = data.and_then(|d| crate::interface::texture(&path, d, images, bc)) {
                        m.spawn((at(770.0, 181.0, 125.0, 125.0), ImageNode { color: INK, ..ImageNode::new(img) }));
                    }
                }
                text(m, &look.row, "Materials", 508.0, 319.0, INK);
                text(m, &look.row, "Skill Requirements", 883.0, 319.0, INK);
                let amount = v.quantity.map_or(1, |(amount, _)| amount.max(1) as u32);
                for (i, (_, name, have, need)) in v.ingredients.iter().enumerate() {
                    let total = quantity_need(*need, amount);
                    let value = format!("{name}  {have}/{total}");
                    let top = 357.0 + i as f32 * 40.0;
                    m.spawn(Node { overflow: Overflow::clip(), ..at(508.0, top, 365.0, 39.0) })
                        .with_children(|p| { wrapped(p, &look.row, &value, 0.0, 0.0, 355.0, tint(*have, total)); });
                }
                if let Some((name, have, need)) = &v.skill {
                    wrapped(m, &look.row, &format!("{name} {have}/{need}"), 883.0, 357.0, 253.0, tint(*have, u64::from(*need)));
                } else { text(m, &look.row, "None", 883.0, 357.0, MUTED); }
                if v.modern.tab == Some(Tab::Ammo) {
                    let heading = if v.modern.ammo_mode == AmmoMode::Breakdown { "Recovered" } else { "Output" };
                    text(m, &look.row, heading, 883.0, 407.0, INK);
                    for (i,(id,name,have,made)) in v.modern_outputs.iter().enumerate() {
                        let top = 444.0+i as f32*48.0;
                        text(m,&look.row,name,883.0,top,INK);
                        text(m,&look.row,&output_line(v,*id,*have,*made,amount),883.0,top+22.0,GOOD);
                    }
                }
                if let Some((amount, most)) = v.quantity {
                    text(m, &look.row, &format!("Quantity {amount}/{most}"), 508.0, 665.0, INK);
                } else {
                    text(m, &look.row, &format!("Max craft: {}", v.modern_max), 508.0, 665.0, INK);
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
            if v.modern.tab==Some(Tab::Ammo) {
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
        assert!(!Tab::Repair.enabled() && !Tab::Salvage.enabled());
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
