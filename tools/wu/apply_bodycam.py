"""Apply Wasteland Unfiltered Bodycam v0.1 to the pinned NVForever 0.9.2 source."""
from pathlib import Path
import subprocess
root = Path(__file__).resolve().parents[2]
def edit(file, old, new, count=1):
    p=root/file
    s=p.read_text(encoding="utf-8")
    n=s.count(old)
    if n != count:
        raise RuntimeError(f"{file}: expected {count}, found {n}: {old[:80]}")
    p.write_text(s.replace(old,new), encoding="utf-8")
base="engine/nvforever/src/"
p=root/(base+"tactical_bodycam.rs")
assert not p.exists()
p.write_text(r"""//! Wasteland Unfiltered Tactical Bodycam v0.1.
//! Only extra render rotation; native gameplay and sprint remain unchanged.
use std::f32::consts::{PI, TAU};
const YAW_LIMIT: f32 = 6.0 * PI / 180.0;
const PITCH_LIMIT: f32 = 3.0 * PI / 180.0;
const ROLL_LIMIT: f32 = 2.5 * PI / 180.0;
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Offsets { pub yaw: f32, pub pitch: f32, pub roll: f32 }
#[derive(Debug, Default)]
pub(crate) struct Bodycam {
    previous: Option<(f32, f32)>,
    target_yaw: f32,
    target_pitch: f32,
    out: Offsets,
    weight: f32,
}
fn smooth(t: f32) -> f32 { t*t*(3.0-2.0*t) }
fn wrap(a: f32) -> f32 { (a+PI).rem_euclid(TAU)-PI }
impl Bodycam {
    pub fn reset(&mut self) { *self=Self::default(); }
    pub fn update(&mut self, heading:f32, pitch:f32, lateral:f32, dt:f32,
        eligible:bool, aiming:bool) -> Offsets {
        if !eligible || !heading.is_finite() || !pitch.is_finite() || !lateral.is_finite()
            || !dt.is_finite() || dt < 0.0 || dt > 0.25 {
            self.reset(); return Offsets::default();
        }
        if dt == 0.0 { return Offsets::default(); }
        let Some((last_yaw,last_pitch)) = self.previous.replace((heading,pitch)) else {
            self.weight=if aiming {0.0} else {1.0}; return Offsets::default();
        };
        let dy=wrap(heading-last_yaw); let dp=pitch-last_pitch;
        if dy.abs()>0.8 || dp.abs()>0.6 {
            self.reset(); self.previous=Some((heading,pitch)); return Offsets::default();
        }
        let duration=if aiming {0.32} else {0.40};
        let direction=if aiming {-1.0} else {1.0};
        self.weight=(self.weight+direction*dt/duration).clamp(0.0,1.0);
        let decay=(-1.8*dt).exp();
        let input=if aiming {0.0} else {0.60};
        self.target_yaw=((self.target_yaw-dy*input)*decay).clamp(-YAW_LIMIT,YAW_LIMIT);
        self.target_pitch=((self.target_pitch-dp*input)*decay).clamp(-PITCH_LIMIT,PITCH_LIMIT);
        let alpha=1.0-(-dt/0.065).exp();
        let roll_target=if aiming {0.0} else {
            ((dy/dt).clamp(-8.0,8.0)*0.012+lateral.clamp(-400.0,400.0)*0.000075).clamp(-ROLL_LIMIT,ROLL_LIMIT)
        };
        self.out.yaw+=(self.target_yaw-self.out.yaw)*alpha;
        self.out.pitch+=(self.target_pitch-self.out.pitch)*alpha;
        self.out.roll+=(roll_target-self.out.roll)*alpha;
        let steep=1.0-smooth(((pitch.abs().to_degrees()-65.0)/20.0).clamp(0.0,1.0));
        let w=smooth(self.weight)*steep;
        if w==0.0 && aiming {
            self.target_yaw=0.0; self.target_pitch=0.0; self.out=Offsets::default();
        }
        Offsets {yaw:self.out.yaw*w,pitch:self.out.pitch*w,roll:self.out.roll*w}
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn step(b:&mut Bodycam,yaw:f32,aim:bool)->Offsets { b.update(yaw,0.0,0.0,1.0/120.0,true,aim) }
    #[test] fn off_and_reset() {
        let mut b=Bodycam::default(); step(&mut b,0.0,false);
        assert!(step(&mut b,0.2,false).yaw<0.0);
        assert_eq!(b.update(0.2,0.0,0.0,0.01,false,false),Offsets::default());
        assert_eq!(step(&mut b,0.2,false),Offsets::default());
    }
    #[test] fn bounded_and_settles() {
        let mut b=Bodycam::default();
        for i in 0..400 {
            let o=b.update(i as f32*0.03,(i as f32*0.04).sin(),400.0,0.008,true,false);
            assert!(o.yaw.abs()<=YAW_LIMIT+1e-6 && o.pitch.abs()<=PITCH_LIMIT+1e-6 && o.roll.abs()<=ROLL_LIMIT+1e-6);
        }
        let mut o=Offsets::default(); for _ in 0..1200 {o=step(&mut b,12.0,false);}
        assert!(o.yaw.abs()+o.pitch.abs()+o.roll.abs()<1e-4);
    }
    #[test] fn ads_and_wrap() {
        let mut b=Bodycam::default(); step(&mut b,TAU-0.02,false);
        let o=step(&mut b,0.02,false); assert!(o.yaw<0.0 && o.yaw.abs()<0.01);
        for i in 0..60 {step(&mut b,0.02+i as f32*0.002,true);}
        assert_eq!(step(&mut b,0.14,true),Offsets::default());
        assert_eq!(b.update(0.14,89.0_f32.to_radians(),0.0,0.01,true,false),Offsets::default());
    }
    #[test] fn gap_and_invalid_input() {
        let mut b=Bodycam::default(); step(&mut b,0.0,false);step(&mut b,0.3,false);
        assert_eq!(b.update(0.3,0.0,0.0,0.3,true,false),Offsets::default());
        assert_eq!(b.update(f32::NAN,0.0,0.0,0.01,true,false),Offsets::default());
    }
}
""",encoding="utf-8")
edit(base+"main.rs","mod head_bob;\n","mod head_bob;\nmod tactical_bodycam;\n")
f=base+"player_body.rs"
edit(f,"    sprint: crate::sprint_view::SprintView,\n","    sprint: crate::sprint_view::SprintView,\n    bodycam: crate::tactical_bodycam::Bodycam,\n")
edit(f,"            sprint: crate::sprint_view::SprintView::default(),\n","            sprint: crate::sprint_view::SprintView::default(),\n            bodycam: crate::tactical_bodycam::Bodycam::default(),\n")
edit(f,"    pub head_bob: bool,\n    /// Lower the first-person weapon","    pub head_bob: bool,\n    pub tactical_bodycam: bool,\n    pub tactical_bodycam_installed: bool,\n    /// Lower the first-person weapon")
edit(f,"impl Plugin for PlayerBodyPlugin {",r"""// The marker is resolved through the same mounted GameData VFS as normal mods.
fn load_wu_bodycam(mut body: ResMut<PlayerBody>, data: Option<Res<nvf_assets::GameData>>) {
    let installed = data.and_then(|d| d.read("config\\wastelandunfiltered\\bodycam.ini")).is_some();
    body.tactical_bodycam_installed = installed;
    body.tactical_bodycam = installed;
    info!("WU Bodycam v0.1: module {}", if installed {"present"} else {"absent"});
}

impl Plugin for PlayerBodyPlugin {""")
edit(f,"            .init_resource::<crate::furniture::BodyOverride>()","            .add_systems(Startup, load_wu_bodycam)\n            .init_resource::<crate::furniture::BodyOverride>()")
edit(f,"    (mut driven, parents, mut toddler): (ResMut<nvf_play::player::ViewDriven>, Query<&ChildOf>, Option<ResMut<nvf_play::player::PlayerToddler>>),","    (mut driven, parents, mut toddler, play_state, free_cam): (ResMut<nvf_play::player::ViewDriven>, Query<&ChildOf>, Option<ResMut<nvf_play::player::PlayerToddler>>, Option<Res<State<nvf_play::PlayState>>>, Option<Res<nvf_play::free_cam::FreeCam>>),")
edit(f,"    let Some(body) = state.body.as_mut() else {\n        player.body_eye = None;","    let Some(body) = state.body.as_mut() else {\n        state.motion.bodycam.reset();\n        player.body_eye = None;")
edit(f,"    if death.down() || knock.ragdolled() {\n        // Dead or knocked down:","    if death.down() || knock.ragdolled() {\n        state.motion.bodycam.reset();\n        // Dead or knocked down:")
edit(f,"    if let Some(o) = furniture.0.as_ref() {\n        // On furniture:","    if let Some(o) = furniture.0.as_ref() {\n        m.bodycam.reset();\n        // On furniture:")
edit(f,"    state.script_view = script_turn.is_some();\n    m.events = events;",r"""    state.script_view = script_turn.is_some();
    let bodycam_on = state.tactical_bodycam_installed && state.tactical_bodycam
        && !third_view && !control.own_third_person()
        && control.talk_camera == 0.0 && !control.wheel && !driven.0
        && !paused.as_deref().is_some_and(|p| p.0) && !pip.shown() && pipboy.is_none()
        && idles.held.is_none() && !idles.first.covers() && first_eye.is_some()
        && first.and_then(|(_, v)| v).is_none() && script_turn.is_none()
        && !vats.as_deref().is_some_and(|v| v.holds_input())
        && !scope.as_deref().is_some_and(|s| s.on)
        && play_state.as_deref().is_some_and(|s| *s.get() == nvf_play::PlayState::Playing)
        && !free_cam.as_deref().is_some_and(|f| f.on)
        && !photo.as_deref().is_some_and(|p| p.on) && !hidden && !swimming;
    let extra = m.bodycam.update(player.heading, player.pitch, m.velocity.x,
        time.delta_secs(), bodycam_on, control.aiming);
    if extra != crate::tactical_bodycam::Offsets::default() {
        let base = player.body_view.unwrap_or_else(||
            crate::sprint_view::rolled_view(player.heading, player.pitch, 0.0));
        player.body_view = Some(Quat::from_rotation_z(-extra.yaw) * base
            * Quat::from_rotation_x(extra.pitch) * Quat::from_rotation_y(extra.roll));
    }
    m.events = events;""")
edit(base+"settings.rs",'        nvf_play::settings::set_older_key(app, "camera-motion", "head-bob");',r"""        add_setting(app, Setting {
            key: "tactical-bodycam",
            group: GROUP_PICTURE,
            label: "Tactical Bodycam (WU)",
            note: "Requires the WU Bodycam MO2 module. Off keeps the original view.",
            switches: "",
            get: |w| { let b=w.resource::<PlayerBody>(); b.tactical_bodycam_installed && b.tactical_bodycam },
            set: |w, on| { let mut b=w.resource_mut::<PlayerBody>(); b.tactical_bodycam = b.tactical_bodycam_installed && on; },
            slider: None,
        });
        nvf_play::settings::set_older_key(app, "camera-motion", "head-bob");""")
f="crates/nvf-settings-layout/src/lib.rs"
edit(f,"pub const NVF_FEATURES_KEYS: [&str; 19]","pub const NVF_FEATURES_KEYS: [&str; 20]")
edit(f,'    "camera-motion",\n    "grass-fire",','    "camera-motion",\n    "tactical-bodycam",\n    "grass-fire",')
edit(f,'&["weapon-inertia", "animation-smoothing", "camera-motion"]','&["weapon-inertia", "animation-smoothing", "camera-motion", "tactical-bodycam"]')
f="engine/nvf-play/src/settings_layout.rs"
edit(f,'        ("camera-motion", "Display"),','        ("camera-motion", "Display"),\n        ("tactical-bodycam", "Display"),')
edit(f,'"animation-smoothing", "camera-motion", "", "[World Interaction]"','"animation-smoothing", "camera-motion", "tactical-bodycam", "", "[World Interaction]"',2)
print("WU Bodycam v0.1 source integration applied.")
