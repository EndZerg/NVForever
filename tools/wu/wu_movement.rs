//! WU first movement integration: shared native settings and movement factors.
use bevy::prelude::*;
use crate::settings::{add_setting, Setting, Slider};
#[path = "wu_movement_math.rs"]
mod math;

#[derive(Resource, Debug)]
pub struct WuMovement {
    pub crouch: bool,
    pub crouch_spread: f32,
    pub crouch_recoil: f32,
    pub weight: bool,
    pub load_ratio: f32,
    pub max_slowdown: f32,
    pub max_extra_ap: f32,
    pub injury: bool,
}
impl Default for WuMovement {
    fn default() -> Self {
        Self { crouch: true, crouch_spread: 0.75, crouch_recoil: 0.8,
            weight: false, load_ratio: 0.0, max_slowdown: 0.3, max_extra_ap: 0.5, injury: true }
    }
}
impl WuMovement {
    pub fn stance(&self, grounded: bool, swimming: bool, sneaking: bool) -> (f32,f32) {
        (math::crouch_factor(self.crouch,grounded,swimming,sneaking,self.crouch_spread),
         math::crouch_factor(self.crouch,grounded,swimming,sneaking,self.crouch_recoil))
    }
    pub fn set_load(&mut self, weight: f64, capacity: f64) { self.load_ratio = math::load_ratio(weight,capacity); }
    pub fn load(&self) -> (f32,f32) { math::load_factors(self.weight,self.load_ratio,self.max_slowdown,self.max_extra_ap) }
}
pub fn register(app: &mut App) {
    app.init_resource::<WuMovement>();
    let group = crate::pause::GROUP_MENUS;
    macro_rules! toggle {
        ($key:literal,$label:literal,$note:literal,$field:ident) => {
            add_setting(app, Setting { key:$key,group,label:$label,note:$note,switches:"",
                get:|w|w.resource::<WuMovement>().$field,
                set:|w,on|w.resource_mut::<WuMovement>().$field=on,slider:None });
        }
    }
    macro_rules! slider {
        ($key:literal,$label:literal,$note:literal,$field:ident,$min:expr,$max:expr) => {
            add_setting(app, Setting { key:$key,group,label:$label,note:$note,switches:"",
                get:|_|false,set:|_,_|{},slider:Some(Slider {
                    get:|w|w.resource::<WuMovement>().$field/$max,
                    set:|w,v|w.resource_mut::<WuMovement>().$field=(v*$max).clamp($min,$max),
                    min:$min/$max,step:0.01,
                    shown:Some(|v|format!("{:.0}%",v*$max*100.0)),
                }) });
        }
    }
    toggle!("wu-crouch","Crouch stability","Additional player stance modifiers while grounded and crouched.",crouch);
    slider!("wu-crouch-spread","Crouch spread","Multiplier on the player's existing actor spread, not the weapon minimum.",crouch_spread,0.1_f32,1.0_f32);
    slider!("wu-crouch-recoil","Crouch recoil","Multiplier on view kick while crouched.",crouch_recoil,0.1_f32,1.0_f32);
    toggle!("wu-load","Carried weight (experimental)","Optional carried-load movement and sprint AP multipliers. Off by default.",weight);
    slider!("wu-load-slow","Maximum load slowdown","Extra slowdown at full carrying capacity.",max_slowdown,0.0_f32,0.6_f32);
    slider!("wu-load-ap","Maximum load AP cost","Additional sprint AP cost at full carrying capacity.",max_extra_ap,0.0_f32,2.0_f32);
    toggle!("wu-injury","Leg injury movement","Use native crippled-leg speed and jump penalties.",injury);
}
