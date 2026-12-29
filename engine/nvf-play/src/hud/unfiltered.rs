//! Fallout Unfiltered native HUD 0.1.0 — opt-in HP/AP visual prototype.
//! Uses the stock HUD's actor-value sampling. Stock HUD remains intact until
//! selective replacement of both hand-built and XML tiles is verified.
use super::{HudHidden, HudView};
use bevy::prelude::*;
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

// Shared visual tokens for the native HUD. Working values, not a final screenshot match.
const INK: Color = Color::srgb(0.79, 0.61, 0.32);
const TRACK: Color = Color::srgba(0.79, 0.61, 0.32, 0.19);
const PANEL: Color = Color::srgba(0.035, 0.03, 0.022, 0.54);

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
                    let text_font = TextFont { font: font.clone(), font_size: 16.0, ..default() };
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
        let size = (16.0 * window.height() / 1080.0).max(8.0);
        for mut font in &mut sizes {
            if font.font_size != size { font.font_size = size; }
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
        let vitals = Vitals { hp: Reading::new(50.0, 100.0), ap: Reading::new(20.0, 50.0) };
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
