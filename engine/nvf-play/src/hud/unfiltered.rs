//! Fallout Unfiltered native HUD 0.1.0 — opt-in HP/AP visual prototype.
//! Uses the stock HUD's actor-value sampling. Stock HUD remains intact until
//! selective replacement of both hand-built and XML tiles is verified.
use super::{HudHidden, HudView};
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

    fn share(self) -> f32 {
        (self.current / self.maximum).clamp(0.0, 1.0) as f32
    }

    fn label(self) -> String {
        format!("{:.0}/{:.0}", self.current, self.maximum)
    }
}

#[derive(Resource, Default)]
pub(super) struct Vitals {
    pub(super) hp: Option<Reading>,
    pub(super) ap: Option<Reading>,
    pub(super) magazine_capacity: Option<u32>,
}

#[derive(Component)]
struct Panel;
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

    fn name(self) -> &'static str {
        match self { Self::Hp => "HP", Self::Ap => "AP" }
    }
}

#[derive(Component)]
struct Fill(Meter);
#[derive(Component)]
struct ValueText(Meter);
#[derive(Component)]
struct Row(Meter);

use crate::unfiltered_ui::{INK, TRACK, PANEL, hud_font_size};

fn inward() -> UiTransform {
    // All descendants inherit this same affine transform, including glyphs.
    // True projective foreshortening is a later rendering task.
    UiTransform { rotation: Rot2::radians(-8.0_f32.to_radians()), ..default() }
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node { position_type: PositionType::Absolute, left: Val::Percent(x),
        top: Val::Percent(y), width: Val::Percent(w), height: Val::Percent(h), ..default() }
}

fn spawn(commands: &mut Commands, font: Handle<bevy::text::Font>) {
    commands.spawn((
        Panel, Name::new("Unfiltered HP/AP preview"),
        Node { position_type: PositionType::Absolute, left: Val::Vh(4.5),
            bottom: Val::Vh(16.0), width: Val::Vh(23.0), height: Val::Vh(8.5), ..default() },
        inward(), BackgroundColor(PANEL), Visibility::Hidden, Pickable::IGNORE,
    )).with_children(|panel| {
        for (meter, y) in [(Meter::Hp, 8.0), (Meter::Ap, 54.0)] {
            panel.spawn((Row(meter), rect(5.0, y, 90.0, 38.0), Pickable::IGNORE))
                .with_children(|row| {
                    let text_font = TextFont { font: FontSource::Handle(font.clone()), font_size: FontSize::Px(16.0), ..default() };
                    row.spawn((PreviewLabel, Text::new(meter.name()), text_font.clone(), TextColor(INK),
                        rect(0.0, 0.0, 25.0, 70.0), Pickable::IGNORE));
                    row.spawn((ValueText(meter), Text::new(""), text_font, TextColor(INK),
                        TextLayout::new(Justify::Right, LineBreak::NoWrap),
                        rect(25.0, 0.0, 75.0, 70.0), Pickable::IGNORE));
                    row.spawn((rect(0.0, 78.0, 100.0, 18.0), BackgroundColor(TRACK), Pickable::IGNORE))
                        .with_children(|track| {
                            track.spawn((Fill(meter), rect(0.0, 0.0, 0.0, 100.0),
                                BackgroundColor(INK), Pickable::IGNORE));
                        });
                });
        }
    });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn sync(
    mut commands: Commands,
    view: Res<HudView>,
    hidden: Res<HudHidden>,
    vitals: Res<Vitals>,
    mut fonts: Option<ResMut<Assets<bevy::text::Font>>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut enabled: Local<Option<bool>>,
    mut panels: Query<&mut Visibility, (With<Panel>, Without<Row>)>,
    mut rows: Query<(&Row, &mut Visibility), Without<Panel>>,
    mut fills: Query<(&Fill, &mut Node)>,
    mut texts: Query<(&ValueText, &mut Text)>,
    mut sizes: Query<&mut TextFont, Or<(With<ValueText>, With<PreviewLabel>)>>,
) {
    if !*enabled.get_or_insert_with(|| std::env::var("NVF_UNFILTERED_HUD_PREVIEW").as_deref() == Ok("1")) {
        return;
    }
    let hp = Meter::Hp.reading(&vitals, &hidden);
    let ap = Meter::Ap.reading(&vitals, &hidden);
    let shown = view.shown && (hp.is_some() || ap.is_some());
    if panels.is_empty() {
        if shown {
            if let Some(fonts) = fonts.as_deref_mut() {
                spawn(&mut commands, crate::vector_font::ensure_font(fonts));
            }
        }
        return;
    }
    for mut visibility in &mut panels {
        visibility.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
    }
    for (row, mut visibility) in &mut rows {
        visibility.set_if_neq(if row.0.reading(&vitals, &hidden).is_some() {
            Visibility::Inherited
        } else { Visibility::Hidden });
    }
    for (fill, mut node) in &mut fills {
        let width = Val::Percent(fill.0.reading(&vitals, &hidden).map_or(0.0, Reading::share) * 100.0);
        if node.width != width { node.width = width; }
    }
    for (value, mut text) in &mut texts {
        let label = value.0.reading(&vitals, &hidden).map_or_else(String::new, Reading::label);
        if **text != label { **text = label; }
    }
    if let Ok(window) = windows.single() {
        let size = hud_font_size(window.height());
        for mut font in &mut sizes {
            if font.font_size != FontSize::Px(size) { font.font_size = FontSize::Px(size); }
        }
    }
}

#[derive(Component)]
struct PreviewLabel;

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
    fn the_panel_has_a_non_identity_transform() {
        assert_ne!(inward(), UiTransform::IDENTITY);
    }
}

#[derive(Component)]
struct CompassPanel;
#[derive(Component)]
struct BearingTick(i32);
#[derive(Component)]
struct BearingLabel(i32);
#[derive(Component)]
struct AmmoPanel;
#[derive(Component)]
struct AmmoReadout;

fn enabled_flag(name: &str) -> bool {
    std::env::var(name).as_deref() == Ok("1")
}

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

fn tick_position(offset: f32) -> (f32, f32) {
    let x = offset / 90.0;
    (50.0 + 48.0 * x, 20.0 + 35.0 * x * x)
}

fn ammo_string(view: &HudView, vitals: &Vitals) -> Option<String> {
    let (loaded, reserve) = view.weapon.ammo?;
    let capacity = vitals.magazine_capacity?;
    Some(format!("{loaded}/{capacity} | {reserve}"))
}

fn spawn_compass(commands: &mut Commands, font: Handle<bevy::text::Font>) {
    commands.spawn((CompassPanel, Node { position_type: PositionType::Absolute,
        left: Val::Percent(35.0), width: Val::Percent(30.0), top: Val::Vh(3.0),
        height: Val::Vh(5.0), ..default() }, Pickable::IGNORE, Visibility::Hidden))
        .with_children(|panel| {
            for i in -5..=5 {
                panel.spawn((BearingTick(i), rect(50.0, 20.0, 0.35, 14.0),
                    BackgroundColor(INK), Pickable::IGNORE));
                panel.spawn((BearingLabel(i), Text::new(""), TextFont { font: FontSource::Handle(font.clone()),
                    font_size: FontSize::Px(14.0), ..default() }, TextColor(INK),
                    TextLayout::new(Justify::Center, LineBreak::NoWrap),
                    rect(46.0, 40.0, 8.0, 50.0), Pickable::IGNORE));
            }
            panel.spawn((rect(49.8, 0.0, 0.4, 17.0), BackgroundColor(INK), Pickable::IGNORE));
        });
}

fn spawn_ammo(commands: &mut Commands, font: Handle<bevy::text::Font>) {
    commands.spawn((AmmoPanel, Node { position_type: PositionType::Absolute,
        right: Val::Vh(4.5), bottom: Val::Vh(16.0), width: Val::Vh(23.0),
        height: Val::Vh(5.0), ..default() },
        UiTransform { rotation: Rot2::radians(8.0_f32.to_radians()), ..default() },
        BackgroundColor(PANEL), Visibility::Hidden, Pickable::IGNORE))
        .with_children(|panel| {
            panel.spawn((AmmoReadout, Text::new(""), TextFont { font: FontSource::Handle(font), font_size: FontSize::Px(18.0), ..default() },
                TextColor(INK), TextLayout::new(Justify::Center, LineBreak::NoWrap),
                rect(4.0, 20.0, 92.0, 60.0), Pickable::IGNORE));
        });
}

// Each additional stage has a separate, default-off preview switch. Keep all original
// compass markers and ammo widgets until their selective replacement is tested.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn sync_secondary(
    mut commands: Commands,
    view: Res<HudView>,
    hidden: Res<HudHidden>,
    vitals: Res<Vitals>,
    mut fonts: Option<ResMut<Assets<bevy::text::Font>>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut flags: Local<Option<(bool, bool)>>,
    mut compass: Query<&mut Visibility, (With<CompassPanel>, Without<AmmoPanel>)>,
    mut ammo: Query<&mut Visibility, (With<AmmoPanel>, Without<CompassPanel>)>,
    mut ticks: Query<(&BearingTick, &mut Node), Without<BearingLabel>>,
    mut labels: Query<(&BearingLabel, &mut Node, &mut Text, &mut TextFont), (Without<BearingTick>, Without<AmmoReadout>)>,
    mut rounds: Query<(&mut Text, &mut TextFont), (With<AmmoReadout>, Without<BearingLabel>)>,
) {
    let (compass_on, ammo_on) = *flags.get_or_insert_with(|| (
        enabled_flag("NVF_UNFILTERED_COMPASS_PREVIEW"),
        enabled_flag("NVF_UNFILTERED_AMMO_PREVIEW"),
    ));
    let size = windows.single().map_or(16.0, |w| hud_font_size(w.height()));
    let heading_valid = view.heading.is_finite();
    let compass_shown = compass_on && view.shown && heading_valid && (!hidden.on || !hidden.compass);
    if compass_shown && compass.is_empty() {
        if let Some(fonts) = fonts.as_deref_mut() {
            spawn_compass(&mut commands, crate::vector_font::ensure_font(fonts));
        }
    }
    for mut visibility in &mut compass {
        visibility.set_if_neq(if compass_shown { Visibility::Inherited } else { Visibility::Hidden });
    }
    if compass_shown {
        for (tick, mut node) in &mut ticks {
            let (offset, _) = bearing(view.heading, tick.0);
            let (x, y) = tick_position(offset);
            node.left = Val::Percent(x);
            node.top = Val::Percent(y);
        }
        for (label, mut node, mut text, mut font) in &mut labels {
            let (offset, name) = bearing(view.heading, label.0);
            let (x, y) = tick_position(offset);
            node.left = Val::Percent(x - 4.0);
            node.top = Val::Percent(y + 17.0);
            if **text != name { **text = name.to_owned(); }
            if font.font_size != FontSize::Px(size * 0.875) { font.font_size = FontSize::Px(size * 0.875); }
        }
    }

    let reading = ammo_string(&view, &vitals);
    let ammo_shown = ammo_on && view.shown && reading.is_some() && (!hidden.on || !hidden.ammo);
    if ammo_shown && ammo.is_empty() {
        if let Some(fonts) = fonts.as_deref_mut() {
            spawn_ammo(&mut commands, crate::vector_font::ensure_font(fonts));
        }
    }
    for mut visibility in &mut ammo {
        visibility.set_if_neq(if ammo_shown { Visibility::Inherited } else { Visibility::Hidden });
    }
    for (mut text, mut font) in &mut rounds {
        let value = reading.as_deref().unwrap_or("");
        if **text != value { **text = value.to_owned(); }
        if font.font_size != FontSize::Px(size * 1.125) { font.font_size = FontSize::Px(size * 1.125); }
    }
}

#[cfg(test)]
mod secondary_tests {
    use super::*;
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
        let mut vitals = Vitals { magazine_capacity: Some(15), ..default() };
        assert_eq!(ammo_string(&view, &vitals).as_deref(), Some("15/15 | 90"));
        vitals.magazine_capacity = None;
        assert!(ammo_string(&view, &vitals).is_none());
    }
}
