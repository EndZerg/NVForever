//! Native persistent Unfiltered settings, using NVForever's own settings registry.
use super::unfiltered_perspective::Geometry;
use crate::settings::{self, Setting, Slider};
use bevy::prelude::*;

#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub(crate) struct Options {
    pub vitals: bool,
    pub replace: bool,
    pub compass: bool,
    pub weapon: bool,
    pub weapon_condition: bool,
    pub workbench: bool,
    pub(super) geometry: Geometry,
}
fn flag(name: &str) -> bool { std::env::var(name).as_deref() == Ok("1") }
impl Default for Options {
    fn default() -> Self {
        Self {
            vitals: flag("NVF_UNFILTERED_HUD_PREVIEW"),
            replace: flag("NVF_UNFILTERED_HUD_REPLACE"),
            compass: flag("NVF_UNFILTERED_COMPASS_PREVIEW"),
            weapon: flag("NVF_UNFILTERED_AMMO_PREVIEW"),
            weapon_condition: flag("NVF_UNFILTERED_HUD_CND"),
            workbench: flag("NVF_UNFILTERED_WORKBENCH_PREVIEW"),
            geometry: Geometry::from_env(),
        }
    }
}

impl Options {
    pub(crate) fn hud_ink(&self)->Color {
        let [r,g,b]=self.geometry.ink;
        Color::srgb(f32::from(r)/255.0,f32::from(g)/255.0,f32::from(b)/255.0)
    }
}

fn fraction(v: f32, low: f32, high: f32) -> f32 {
    ((v-low)/(high-low)).clamp(0.0, 1.0)
}
fn amount(v: f32, low: f32, high: f32) -> f32 {
    low + v.clamp(0.0,1.0)*(high-low)
}
const GROUP: &str = "Unfiltered";
pub(super) fn register(app: &mut App) {
    app.init_resource::<Options>();
    macro_rules! toggle {
        ($field:ident, $key:literal, $label:literal, $note:literal) => {
            settings::add_setting(app, Setting {
                key: $key, group: GROUP, label: $label, note: $note, switches: "",
                get: |w| w.resource::<Options>().$field,
                set: |w,v| w.resource_mut::<Options>().$field = v,
                slider: None,
            });
        }
    }
    toggle!(vitals, "unfiltered-vitals-v1", "HP/AP preview", "Show the native perspective health and action point panel.");
    toggle!(replace, "unfiltered-replace-v1", "Replace stock readouts", "Replace ready native HP/AP, compass, ammo and condition on the hand-built HUD.");
    toggle!(compass, "unfiltered-compass-v1", "Compass preview", "Show the curved compass. The original remains available.");
    toggle!(weapon, "unfiltered-weapon-v1", "Weapon preview", "Show the equipped weapon and its ammunition in the mirrored panel.");
    toggle!(weapon_condition, "unfiltered-weapon-condition-v1", "Optional weapon condition", "Off: approved compact silhouette and ammo layout. On: add CND to the native weapon panel. The stock HUD is retained when replacement cannot render.");
    toggle!(workbench, "unfiltered-workbench-v1", "Modern Workbench", "Use the experimental native recipe layout when XML menus are inactive.");
    macro_rules! slider {
        ($field:ident, $key:literal, $label:literal, $note:literal, $low:expr, $high:expr, $steps:expr) => {
            settings::add_setting(app, Setting::slider($key, GROUP, $label, $note,
                Slider::choice($steps,
                    |w| fraction(w.resource::<Options>().geometry.$field, $low, $high),
                    |w,v| w.resource_mut::<Options>().geometry.$field = amount(v, $low, $high),
                    |v| format!("{:.2}", amount(v, $low, $high)))));
        }
    }
    slider!(depth, "unfiltered-depth-v1", "Perspective depth", "Depth of both corner panels.", 0.0, 0.35, 36);
    slider!(lift, "unfiltered-lift-v1", "Perspective lift", "Inward rise of both corner panels.", 0.0, 0.12, 13);
    slider!(opacity, "unfiltered-opacity-v1", "Panel opacity", "Opacity of the dark background.", 0.0, 1.0, 101);
    slider!(scale, "unfiltered-scale-v1", "Panel size", "Size of both perspective panels.", 0.75, 1.5, 76);
    slider!(inset, "unfiltered-inset-v1", "Horizontal inset", "Distance from the outside screen edge, in viewport-height units.", 2.0, 10.0, 17);
    slider!(bottom, "unfiltered-bottom-v1", "Vertical offset", "Distance from the bottom. Preview mode keeps the stock corner clear.", 3.0, 20.0, 35);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_options_register_and_update() {
        let mut app = App::new();
        register(&mut app);
        let i = app.world().resource::<settings::Settings>().index("unfiltered-opacity-v1").unwrap();
        let row = &app.world().resource::<settings::Settings>().list()[i];
        let set = row.slider.unwrap().set;
        set(app.world_mut(), 0.25);
        assert_eq!(app.world().resource::<Options>().geometry.opacity, 0.25);
        assert!((fraction(amount(0.4,0.75,1.5),0.75,1.5)-0.4).abs() < 1e-6);
    }
}
