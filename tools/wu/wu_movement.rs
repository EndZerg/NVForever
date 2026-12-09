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
    pub lean_enabled: bool,
    pub traversal_enabled: bool,
    pub prone_enabled: bool,
    pub crawl_pace: f32,
    pub noise_enabled: bool,
    pub crouch_noise: f32,
    pub sprint_noise: f32,
    pub armor_movement: bool,
    pub armor_id: Option<u32>,
    pub armor_weight: f32,
    pub armor_inertia: f32,
    pub armor_pace: f32,
    pub armor_ap: f32,
    pub armor_follow: f32,
}
impl Default for WuMovement {
    fn default() -> Self {
        Self { crouch: true, crouch_spread: 0.75, crouch_recoil: 0.8,
            weight: false, load_ratio: 0.0, max_slowdown: 0.3, max_extra_ap: 0.5, injury: true, lean_enabled: false, traversal_enabled: false, prone_enabled: false, crawl_pace: 0.45, noise_enabled: false, crouch_noise: 0.65, sprint_noise: 1.4, armor_movement: false, armor_id: None, armor_weight:0.0, armor_inertia:0.5, armor_pace: 0.90, armor_ap: 0.80, armor_follow: 0.80 }
    }
}
impl WuMovement {
    pub fn stance(&self, grounded: bool, swimming: bool, sneaking: bool) -> (f32,f32) {
        (math::crouch_factor(self.crouch,grounded,swimming,sneaking,self.crouch_spread),
         math::crouch_factor(self.crouch,grounded,swimming,sneaking,self.crouch_recoil))
    }
    pub fn set_load(&mut self, weight: f64, capacity: f64) { self.load_ratio = math::load_ratio(weight,capacity); }
    pub fn load(&self) -> (f32,f32) { math::load_factors(self.weight,self.load_ratio,self.max_slowdown,self.max_extra_ap) }
    pub fn noise_factor(&self, grounded: bool, swimming: bool, sneaking: bool, sprint_share: f32) -> f32 {
        math::movement_noise(self.noise_enabled,grounded,swimming,sneaking,sprint_share,self.crouch_noise,self.sprint_noise)
    }
    pub fn powered(&self) -> bool { self.armor_movement && self.armor_id.is_some() }
    pub fn armor_inertia_time(&self)->f32 {math::armor_inertia(self.powered(),self.armor_weight,self.armor_inertia)}
    pub fn armor_factors(&self) -> (f32,f32,f32) {
        if self.powered() {(self.armor_pace.clamp(0.5,1.0),self.armor_ap.clamp(0.2,1.0),self.armor_follow.clamp(0.2,1.0))}
        else {(1.0,1.0,1.0)}
    }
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
    toggle!("wu-armor","Power armor movement (experimental)","Extra shared power armor movement profile. Off by default.",armor_movement);
    slider!("wu-armor-pace","Power armor pace","Additional ground pace multiplier while wearing a power armor suit.",armor_pace,0.5_f32,1.0_f32);
    slider!("wu-armor-ap","Power armor servo AP","Sprint AP multiplier while wearing a power armor suit.",armor_ap,0.2_f32,1.0_f32);
    slider!("wu-armor-inertia","Power armor inertia","Extra acceleration and braking time, scaled by the actual suit weight up to 100 game weight units.",armor_inertia,0.0_f32,1.0_f32);
    slider!("wu-armor-follow","Power armor camera follow","Bodycam follow strength multiplier in power armor.",armor_follow,0.2_f32,1.0_f32);
    toggle!("wu-lean","Lean (experimental)","Hold Num 4 or Num 6 while stationary, weapon at hip. Requires Bodycam and Directional Shooting. Off by default.",lean_enabled);
    toggle!("wu-prone","Prone crawl (experimental)","Num 2 to enter holstered, either view. Compatible pistols and rifles may draw after the native KF set is validated. Off by default.",prone_enabled);
    slider!("wu-crawl-pace","Prone crawl pace","Additional speed multiplier on the native walking/sneaking gait.",crawl_pace,0.1_f32,1.0_f32);
    toggle!("wu-traversal","Vault and climb (experimental)","Num 8 with weapon holstered in first person. Requires local compatible KF assets. Off by default.",traversal_enabled);
    toggle!("wu-movement-noise","Movement noise (experimental)","Modify only the movement contribution to native AI hearing; does not change gunshots. Off by default.",noise_enabled);
    slider!("wu-crouch-noise","Crouch movement noise","Native movement noise multiplier while crouched.",crouch_noise,0.1_f32,1.0_f32);
    slider!("wu-sprint-noise","Sprint movement noise","Native movement noise multiplier at full sprint.",sprint_noise,1.0_f32,3.0_f32);
    crate::wu_native_bridge::register(app);
}
