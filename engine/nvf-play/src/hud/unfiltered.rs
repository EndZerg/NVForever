//! Fallout Unfiltered native HUD — opt-in projective corner panels and compass.
//! Uses stock HUD readings and hands off ready widgets on the hand-built backend.
use super::{HudHidden, HudView};
use super::unfiltered_settings::Options;
use super::unfiltered_perspective::{self as perspective, Geometry, Silhouette};
use super::unfiltered_silhouettes;
use fnv_sim::FormId;
use nvf_assets::GameData;
use bevy::prelude::*;
use bevy::text::{FontSize, FontSource};
use bevy::window::PrimaryWindow;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Reading {
    current: f64,
    maximum: f64,
}

impl Reading {
    pub(super) fn new(current: f64, maximum: f64) -> Option<Self> {
        if !current.is_finite() || !maximum.is_finite() || maximum <= 0.0 {
            return None;
        }
        Some(Self { current: current.max(0.0), maximum })
    }

    pub(super) fn share(self) -> f32 {
        (self.current / self.maximum).clamp(0.0, 1.0) as f32
    }

    pub(super) fn label(self) -> String {
        format!("{:.0}/{:.0}", self.current, self.maximum)
    }
}

#[derive(Resource, Default)]
pub(super) struct Vitals {
    pub(super) hp: Option<Reading>,
    pub(super) ap: Option<Reading>,
    pub(super) magazine_capacity: Option<u32>,
    pub(super) weapon: Option<(FormId, u8)>,
}

#[derive(Component)]
pub(super) struct Panel;
#[derive(Component, Clone, Copy)]
enum Meter { Hp, Ap }

impl Meter {
    fn reading(self, vitals: &Vitals, hidden: &HudHidden) -> Option<Reading> {
        match self {
            Self::Hp if !hidden.on || !hidden.compass => vitals.hp,
            Self::Ap if !hidden.on || !hidden.ammo => vitals.ap,
            _ => None,
        }
    }

}

use crate::unfiltered_ui::hud_font_size;

/// Explicit, default-off selective replacement. XML/tile HUD remains untouched.
#[derive(Resource, Default)]
pub(super) struct Replacement {
    pub(super) hp: bool,
    pub(super) ap: bool,
    pub(super) ammo: bool,
    pub(super) condition: bool,
}

fn replace_allowed(requested: bool, tiles: bool, ready: bool) -> bool {
    requested && !tiles && ready
}

/// Never compete with a selected XML HUD in replacement mode, and keep the
/// experimental layout strictly singleplayer. Preview mode is deliberately additive.
fn native_allowed(enabled:bool, replace:bool, xml:bool, coop:bool)->bool {
    enabled && !coop && (!replace || !xml)
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node { position_type: PositionType::Absolute, left: Val::Percent(x),
        top: Val::Percent(y), width: Val::Percent(w), height: Val::Percent(h), ..default() }
}

fn panel_node(geo: Geometry, replace: bool) -> Node {
    Node { position_type: PositionType::Absolute, left: Val::Vh(geo.inset),
        bottom: Val::Vh(if replace { geo.bottom } else { geo.bottom.max(16.0) }),
        width: Val::Vh(25.0 * geo.scale), height: Val::Vh(9.375 * geo.scale), ..default() }
}

fn refresh_texture(images: &mut Assets<Image>, handle: &mut Handle<Image>, texture: Image) {
    if let Some(mut current) = images.get_mut(handle.id()) {
        *current = texture;
        return;
    }
    *handle = images.add(texture);
}

/// Position and display size affect the UI node, never the source pixels.
fn raster_geometry(geo:Geometry)->Geometry {
    Geometry{inset:0.0,bottom:0.0,scale:1.0,..geo}
}

type RasterReading = (String, u16);
pub(super) type VitalsKey = (Option<RasterReading>, Option<RasterReading>);

fn raster_key(hp: Option<Reading>, ap: Option<Reading>) -> VitalsKey {
    let value = |r: Reading| (r.label(), (f32::from(perspective::VITAL_BAR_WIDTH) * r.share()).round() as u16);
    (hp.map(value), ap.map(value))
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn sync(
    mut commands: Commands,
    view: Res<HudView>,
    hidden: Res<HudHidden>,
    vitals: Res<Vitals>,
    mut replacement: ResMut<Replacement>,
    tiles: Option<Res<crate::tiles::vanilla::TileMenus>>,
    mut images: Option<ResMut<Assets<Image>>>,
    options: Res<Options>,
    mut cached: Local<Option<(VitalsKey, Geometry)>>,
    mut warp:Local<perspective::WarpCache>,
    mut panels: Query<(&mut Visibility, &mut ImageNode, &mut Node), With<Panel>>,
    coop:Option<Res<crate::lobby::CoopSwitch>>,
) {
    *replacement = Replacement::default();
    let (enabled, requested, geo) = (options.vitals, options.replace, options.geometry);
    let hp = Meter::Hp.reading(&vitals, &hidden);
    let ap = Meter::Ap.reading(&vitals, &hidden);
    let xml_hud = tiles.as_ref().is_none_or(|t| t.hud);
    let shown = native_allowed(enabled,requested,xml_hud,coop.as_ref().is_some_and(|c|c.on))
        && view.shown && (hp.is_some() || ap.is_some());
    let Some(images) = images.as_deref_mut() else {
        for (mut visibility,_,_) in &mut panels {visibility.set_if_neq(Visibility::Hidden);}
        return;
    };
    let allowed = replace_allowed(requested, xml_hud, true);
    if panels.is_empty() {
        *cached = None;
        if shown {
            if let Some(texture) = perspective::vitals(hp, ap, geo,&mut warp) {
                commands.spawn((Panel, Name::new("Unfiltered projective HP/AP"),
                    panel_node(geo, allowed), ImageNode::new(images.add(texture)),
                    Visibility::Hidden, Pickable::IGNORE));
                *cached = Some((raster_key(hp, ap), raster_geometry(geo)));
            }
        }
        // Never hide original widgets before the new panel exists.
        return;
    }
    for (mut visibility, mut image, mut node) in &mut panels {
        if !shown {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        let key = (raster_key(hp, ap), raster_geometry(geo));
        if cached.as_ref() != Some(&key) || images.get(&image.image).is_none() {
            let Some(texture) = perspective::vitals(hp, ap, geo,&mut warp) else {
                visibility.set_if_neq(Visibility::Hidden);
                continue;
            };
            refresh_texture(images, &mut image.image, texture);
            *cached = Some(key);
        }
        let ready = images.get(&image.image).is_some();
        let replaces = replace_allowed(requested, xml_hud, ready);
        let target = panel_node(geo, replaces);
        if *node != target { *node = target; }
        visibility.set_if_neq(if ready { Visibility::Inherited } else { Visibility::Hidden });
        replacement.hp = replaces && hp.is_some();
        replacement.ap = replaces && ap.is_some();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn readings_use_actual_maximum_and_clamp_only_fill() {
        let reading = Reading::new(155.0, 200.0).unwrap();
        assert_eq!(reading.label(), "155/200");
        assert_eq!(reading.share(), 0.775);
        let boosted = Reading::new(210.0, 200.0).unwrap();
        assert_eq!(boosted.label(), "210/200");
        assert_eq!(boosted.share(), 1.0);
        assert_eq!(Reading::new(-1.0, 10.0).unwrap().share(), 0.0);
    }
    #[test]
    fn invalid_samples_do_not_display_fake_full_bars() {
        assert!(Reading::new(1.0, 0.0).is_none());
        assert!(Reading::new(f64::NAN, 1.0).is_none());
        assert!(Reading::new(1.0, f64::INFINITY).is_none());
    }
    #[test]
    fn stock_hide_groups_apply_to_individual_rows() {
        let vitals = Vitals { hp: Reading::new(50.0, 100.0), ap: Reading::new(20.0, 50.0), ..default() };
        let hidden = HudHidden { on: true, compass: true, ..default() };
        assert!(Meter::Hp.reading(&vitals, &hidden).is_none());
        assert!(Meter::Ap.reading(&vitals, &hidden).is_some());
        assert!(Meter::Hp.reading(&vitals, &HudHidden::default()).is_some());
    }
    #[test]
    fn subpixel_regeneration_does_not_rebuild_the_texture() {
        let a = Reading::new(100.01, 200.0);
        let b = Reading::new(100.02, 200.0);
        assert_eq!(raster_key(a, None), raster_key(b, None));
        assert_ne!(raster_key(a, None), raster_key(Reading::new(101.0, 200.0), None));
    }
    #[test]
    fn panel_texture_reuses_live_handle_and_restores_missing_asset() {
        let mut images = Assets::<Image>::default();
        let mut handle = images.add(Image::default());
        let original = handle.id();

        let mut updated = Image::default();
        updated.texture_descriptor.size.width = 2;
        refresh_texture(&mut images, &mut handle, updated);
        assert_eq!(handle.id(), original);
        assert_eq!(images.get(&handle).unwrap().texture_descriptor.size.width, 2);

        assert!(images.remove(original).is_some());
        refresh_texture(&mut images, &mut handle, Image::default());
        assert_ne!(handle.id(), original);
        assert!(images.get(&handle).is_some());
    }
    #[test]
    fn replacement_is_opt_in_and_never_touches_tile_hud() {
        assert!(replace_allowed(true, false, true));
        assert!(!replace_allowed(true, true, true));
        assert!(!replace_allowed(false, false, true));
        assert!(!replace_allowed(true, false, false));
    }
}

#[derive(Component)]
pub(super) struct CompassPanel;
#[derive(Component)]
pub(super) struct CompassRail;
#[derive(Component)]
pub(super) struct BearingTick(i32);
#[derive(Component)]
pub(super) struct BearingLabel(i32);
#[derive(Component)]
pub(super) struct AmmoPanel;

// A 15-degree grid centered on the current view, not on the player's body.
fn bearing(heading: f32, index: i32) -> (f32, &'static str) {
    let heading = heading.rem_euclid(360.0);
    let center = (heading / 15.0).round() as i32;
    let absolute = (center + index) * 15;
    let offset = absolute as f32 - heading;
    let name = match absolute.rem_euclid(360) {
        0 => "N", 45 => "NE", 90 => "E", 135 => "SE",
        180 => "S", 225 => "SW", 270 => "W", 315 => "NW", _ => "",
    };
    (offset, name)
}

fn compass_degrees() -> f32 { crate::compass::COMPASS_VISIBLE * 360.0 / super::STRIP.x }

fn tick_position(offset: f32) -> (f32, f32) {
    let x = offset / compass_degrees();
    (50.0 + 48.0 * x, crate::compass::unfiltered_arc_y(x))
}

fn ammo_string(view: &HudView, vitals: &Vitals) -> Option<String> {
    let (loaded, reserve) = view.weapon.ammo?;
    let capacity = vitals.magazine_capacity?;
    Some(format!("{loaded}/{capacity} | {reserve}"))
}

fn spawn_compass(commands: &mut Commands, font: Handle<bevy::text::Font>, rail: Handle<Image>,ink:Color) {
    commands.spawn((CompassPanel, Node { position_type: PositionType::Absolute,
        left: Val::Percent(50.0), margin: UiRect::left(Val::Vh(-38.0)),
        width: Val::Vh(76.0), top: Val::Vh(1.6),
        height: Val::Vh(5.0), ..default() }, Pickable::IGNORE, Visibility::Hidden))
        .with_children(|panel| {
            panel.spawn((CompassRail,rect(0.0, 0.0, 100.0, 126.0), ImageNode::new(rail), Pickable::IGNORE));
            for i in -5..=5 {
                panel.spawn((BearingTick(i), rect(50.0, 20.0, 0.35, 14.0),
                    BackgroundColor(ink), Pickable::IGNORE));
                panel.spawn((BearingLabel(i), Text::new(""), TextFont { font: FontSource::Handle(font.clone()),
                    font_size: FontSize::Px(14.0), ..default() }, TextColor(ink),
                    TextLayout::new(Justify::Center, LineBreak::NoWrap),
                    rect(46.0, 40.0, 8.0, 50.0), Pickable::IGNORE));
            }
            panel.spawn((rect(49.8, 0.0, 0.4, 17.0), BackgroundColor(ink), Pickable::IGNORE));
            panel.spawn((crate::compass::UnfilteredMarkerLayer, rect(0.0, 0.0, 100.0, 100.0), Pickable::IGNORE));
        });
}

// Each additional stage has a separate, default-off preview switch. Keep all original
// compass markers and ammo widgets until their selective replacement is tested.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn sync_secondary(
    mut commands: Commands,
    view: Res<HudView>,
    hidden: Res<HudHidden>,
    mut fonts: Option<ResMut<Assets<bevy::text::Font>>>,
    mut images: Option<ResMut<Assets<Image>>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    options: Res<Options>,
    tiles: Option<Res<crate::tiles::vanilla::TileMenus>>,
    mut compass: Query<(Entity,&mut Visibility), (With<CompassPanel>, Without<AmmoPanel>)>,
    rails: Query<&ImageNode, With<CompassRail>>,
    mut ticks: Query<(&BearingTick, &mut Node), Without<BearingLabel>>,
    mut labels: Query<(&BearingLabel, &mut Node, &mut Text, &mut TextFont), Without<BearingTick>>,
    coop:Option<Res<crate::lobby::CoopSwitch>>,
) {
    let compass_on = native_allowed(options.compass,options.replace,tiles.as_ref().is_none_or(|t|t.hud),coop.as_ref().is_some_and(|c|c.on));
    let size = windows.single().map_or(16.0, |w| hud_font_size(w.height()));
    let heading_valid = view.heading.is_finite();
    let compass_shown = compass_on && view.shown && heading_valid && (!hidden.on || !hidden.compass);
    if compass_shown && compass.is_empty() {
        if let (Some(fonts), Some(images)) = (fonts.as_deref_mut(), images.as_deref_mut()) {
            spawn_compass(&mut commands,crate::vector_font::ensure_font(fonts),
                images.add(perspective::compass_rail(options.geometry.ink)),options.hud_ink());
        }
    }
    let rail_ready=rails.single().is_ok_and(|rail|images.as_ref().is_some_and(|images|images.get(&rail.image).is_some()));
    let labels_ready=fonts.as_ref().is_some_and(|fonts|labels.iter().all(|(_,_,_,font)|
        matches!(&font.font,FontSource::Handle(handle) if fonts.get(handle).is_some())));
    let ready=rail_ready && labels_ready;
    for (entity,mut visibility) in &mut compass {
        if compass_shown && !ready {
            visibility.set_if_neq(Visibility::Hidden);
            commands.entity(entity).despawn();
        } else {
            visibility.set_if_neq(if compass_shown { Visibility::Inherited } else { Visibility::Hidden });
        }
    }
    if compass_shown && ready {
        for (tick, mut node) in &mut ticks {
            let (offset, direction) = bearing(view.heading, tick.0);
            let (x, y) = tick_position(offset);
            node.display = if offset.abs() <= compass_degrees() { Display::Flex } else { Display::None };
            let width=if direction.is_empty(){0.23}else{0.35};
            node.left=Val::Percent(x-width/2.0);
            node.top=Val::Percent(y);
            node.width=Val::Percent(width);
            node.height=Val::Percent(if direction.is_empty(){8.0}else{14.0});
        }
        for (label, mut node, mut text, mut font) in &mut labels {
            let (offset, name) = bearing(view.heading, label.0);
            let (x, y) = tick_position(offset);
            node.display = if !name.is_empty() && offset.abs()<=compass_degrees() {Display::Flex}else{Display::None};
            node.left = Val::Percent(x - 4.0);
            node.top = Val::Percent(y + 17.0);
            if **text != name { **text = name.to_owned(); }
            if font.font_size != FontSize::Px(size * 0.875) { font.font_size = FontSize::Px(size * 0.875); }
        }
    }

}

/// A missing marker asset must not display two compasses. The original
/// remains visible until the complete native layer can render.
pub(super) fn finalize_compass(
    options:Res<Options>,
    ready:Option<Res<crate::compass::UnfilteredCompassReady>>,
    mut compass:Query<&mut Visibility,With<CompassPanel>>,
){
    if options.replace && !ready.as_ref().is_some_and(|r|r.0){
        for mut visibility in &mut compass {visibility.set_if_neq(Visibility::Hidden);}
    }
}

#[derive(Default)]
pub(super) struct WeaponCache {
    loaded: Option<((FormId, u8), bool)>,
    mask: Option<Silhouette>,
    rendered: Option<WeaponRasterKey>,
    warp:perspective::WarpCache,
    scaled:perspective::MaskScaleCache,
    recent:RecentMasks,
}
type WeaponIdentity=(FormId,u8);
const MASK_CACHE_LIMIT:usize=8;
#[derive(Default)]
struct RecentMasks {
    entries:std::collections::VecDeque<(WeaponIdentity,Option<Silhouette>)>,
}
impl RecentMasks {
    fn get_or_load(&mut self,identity:WeaponIdentity,load:impl FnOnce()->Option<Silhouette>)->Option<Silhouette>{
        let hit=self.entries.iter().position(|(id,_)|*id==identity);
        let entry=hit.and_then(|i|self.entries.remove(i)).unwrap_or_else(||(identity,load()));
        let mask=entry.1.clone();
        self.entries.push_front(entry);
        self.entries.truncate(MASK_CACHE_LIMIT);
        mask
    }
    fn clear(&mut self){self.entries.clear();}
}

#[derive(Clone, PartialEq)]
struct WeaponRasterKey {
    identity: (FormId, u8),
    ammo: Option<String>,
    condition: Option<u16>,
    geo: Geometry,
}

fn weapon_node(geo: Geometry, replace: bool) -> Node {
    Node { position_type: PositionType::Absolute, right: Val::Vh(geo.inset),
        bottom: Val::Vh(if replace { geo.bottom } else { geo.bottom.max(16.0) }), width: Val::Vh(25.0 * geo.scale),
        height: Val::Vh(9.375 * geo.scale), ..default() }
}

/// Render the actual equipped weapon key's art and stock counts into one mirrored
/// projective texture. Replace stock readouts when the native image is ready.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn sync_weapon(
    mut commands: Commands,
    view: Res<HudView>,
    hidden: Res<HudHidden>,
    vitals: Res<Vitals>,
    play: Option<Res<crate::PlayWorld>>,
    data: Option<Res<GameData>>,
    mut images: Option<ResMut<Assets<Image>>>,
    options: Res<Options>,
    tiles: Option<Res<crate::tiles::vanilla::TileMenus>>,
    mut replacement: ResMut<Replacement>,
    mut cache: Local<WeaponCache>,
    mut panels: Query<(&mut Visibility, &mut ImageNode, &mut Node), With<AmmoPanel>>,
    coop:Option<Res<crate::lobby::CoopSwitch>>,
) {
    let cache=&mut *cache;
    // Do not retain local masks across a replaced or unloaded game data set.
    let available=play.is_some() && data.is_some();
    let was_available=cache.loaded.is_some_and(|(_,available)|available);
    if (!available && was_available) || play.as_ref().is_some_and(|p|p.is_added())
        || data.as_ref().is_some_and(|d|d.is_added()) {
        cache.recent.clear();
        cache.loaded=None;
        cache.rendered=None;
    }
    let (enabled, geo) = (options.weapon, options.geometry);
    let xml_hud=tiles.as_ref().is_none_or(|t|t.hud);
    let allowed=native_allowed(enabled,options.replace,xml_hud,coop.as_ref().is_some_and(|c|c.on));
    let identity = vitals.weapon.filter(|_| allowed && view.shown && (!hidden.on || !hidden.ammo));
    let Some(identity) = identity else {
        for (mut visibility, _, _) in &mut panels { visibility.set_if_neq(Visibility::Hidden); }
        return;
    };
    let Some(images) = images.as_deref_mut() else {
        for (mut visibility,_,_) in &mut panels {visibility.set_if_neq(Visibility::Hidden);}
        return;
    };
    let loaded = (identity, available);
    if cache.loaded != Some(loaded) {
        cache.mask = play.as_ref().zip(data.as_ref()).and_then(|(play,data)|
            cache.recent.get_or_load(identity,||
                unfiltered_silhouettes::path(play.lo,identity.0,identity.1)
                    .and_then(|path|unfiltered_silhouettes::load(data,&path))
                    .or_else(||unfiltered_silhouettes::model_mask(&play.0,data,identity.0,identity.1))
                    .and_then(Silhouette::trimmed)));

        cache.loaded = Some(loaded);
        cache.rendered = None;
        cache.scaled=perspective::MaskScaleCache::default();
    }
    let ammo = ammo_string(&view, &vitals);
    let condition = view.weapon.condition.filter(|c| options.weapon_condition && c.is_finite())
        .map(|c| (c.clamp(0.0, 1.0) * 100.0).round() as u16);
    let key = WeaponRasterKey { identity, ammo, condition, geo:raster_geometry(geo) };
    let replaces = replace_allowed(options.replace, xml_hud, true);
    if panels.is_empty() {
        if let Some(texture) = perspective::weapon(key.ammo.as_deref(), key.condition, cache.mask.as_ref(), geo,&mut cache.warp,&mut cache.scaled) {
            commands.spawn((AmmoPanel, Name::new("Unfiltered projective weapon"),
                weapon_node(geo, replaces), ImageNode::new(images.add(texture)),
                Visibility::Hidden, Pickable::IGNORE));
            cache.rendered = Some(key);
        }
        return;
    }
    for (mut visibility, mut image, mut node) in &mut panels {
        let target = weapon_node(geo, replaces);
        if *node != target { *node = target; }
        if cache.rendered.as_ref() != Some(&key) || images.get(&image.image).is_none() {
            let Some(texture) = perspective::weapon(key.ammo.as_deref(), key.condition, cache.mask.as_ref(), geo,&mut cache.warp,&mut cache.scaled) else {
                visibility.set_if_neq(Visibility::Hidden);
                continue;
            };
            refresh_texture(images, &mut image.image, texture);
            cache.rendered = Some(key.clone());
        }
        let ready=images.get(&image.image).is_some();
        visibility.set_if_neq(if ready {Visibility::Inherited}else{Visibility::Hidden});
        replacement.ammo = replaces && ready && key.ammo.is_some();
        // The approved compact panel deliberately omits CND by default.
        // If the optional CND row is enabled, hide the stock one only when
        // the actual condition has been rendered.
        replacement.condition = replaces && ready && (!options.weapon_condition || key.condition.is_some());
    }
}

#[cfg(test)]
mod secondary_tests {
    use super::*;
    #[test]
    fn weapon_masks_are_bounded_and_attachment_specific() {
        let mut cache=RecentMasks::default();
        let mask=||Some(Silhouette{width:1,height:1,alpha:vec![255]});
        assert!(cache.get_or_load((FormId(1),0),mask).is_some());
        assert!(cache.get_or_load((FormId(1),1),||None).is_none());
        assert!(cache.get_or_load((FormId(1),0),||panic!("cache miss")).is_some());
        assert!(cache.get_or_load((FormId(1),1),||panic!("negative cache miss")).is_none());
        for i in 2..=10 {assert!(cache.get_or_load((FormId(i),0),mask).is_some());}
        assert_eq!(cache.entries.len(),MASK_CACHE_LIMIT);
        assert!(cache.get_or_load((FormId(1),0),||None).is_none());
        cache.clear();
        assert!(cache.get_or_load((FormId(1),0),mask).is_some());
    }
    #[test]
    fn movement_and_size_do_not_invalidate_raster_pixels() {
        let geo=Geometry::default();
        assert_eq!(raster_geometry(geo),raster_geometry(Geometry{scale:1.4,inset:9.0,bottom:10.0,..geo}));
        assert_ne!(raster_geometry(geo),raster_geometry(Geometry{depth:0.35,..geo}));
    }
    #[test]
    fn native_hud_never_replaces_xml_or_runs_in_coop() {
        assert!(native_allowed(true,true,false,false));
        assert!(native_allowed(true,false,true,false));
        assert!(!native_allowed(true,true,true,false));
        assert!(!native_allowed(true,false,false,true));
        assert!(!native_allowed(false,true,false,false));
    }
    #[test]
    fn compass_wraps_north_and_uses_a_symmetric_arc() {
        assert_eq!(bearing(359.0, 0), (1.0, "N"));
        assert_eq!(bearing(1.0, 0), (-1.0, "N"));
        assert_eq!(bearing(90.0, 0), (0.0, "E"));
        assert_eq!(tick_position(-60.0).1, tick_position(60.0).1);
    }
    #[test]
    fn ammo_uses_existing_reserve_and_actual_capacity() {
        let mut view = HudView::default();
        view.weapon.ammo = Some((15, 90));
        view.weapon.abbrev=Some("AP".into());
        let mut vitals = Vitals { magazine_capacity: Some(15), ..default() };
        assert_eq!(ammo_string(&view, &vitals).as_deref(), Some("15/15 | 90"));
        vitals.magazine_capacity = None;
        assert!(ammo_string(&view, &vitals).is_none());
    }
}
