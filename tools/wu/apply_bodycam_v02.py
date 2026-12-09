"""Build v0.2 on the exact v0.1 source integration. No edits to upstream main."""
from pathlib import Path
import runpy
root = Path(__file__).resolve().parents[2]
runpy.run_path(str(root / "tools/wu/apply_bodycam.py"))
def edit(file, old, new, count=1):
    p=root/file
    s=p.read_text(encoding="utf-8")
    n=s.count(old)
    if n != count:
        raise RuntimeError(f"{file}: expected {count}, found {n}: {old[:100]}")
    p.write_text(s.replace(old,new), encoding="utf-8")
base="engine/nvforever/src/"
(root/(base+"tactical_bodycam.rs")).write_text(r"""//! WU Tactical Bodycam v0.2: bounded camera-only free aim with the B+ reference
//! motion law. Native player aim is unchanged; hip-fire direction is handled
//! by the combat bridge when an eligible weapon supplies an animated barrel ray.
use std::f32::consts::{PI, TAU};

#[derive(Debug, Clone, Copy)]
pub(crate) struct Config {
    pub enabled: bool,
    pub directional: bool,
    pub yaw: f32, pub pitch: f32, pub roll: f32,
    pub follow: f32, pub return_scale: f32,
    pub ads_enter: f32, pub ads_exit: f32,
}
impl Default for Config {
    fn default() -> Self {
        Self {enabled:true, directional:true, yaw:12.0_f32.to_radians(),
            pitch:5.0_f32.to_radians(), roll:4.0_f32.to_radians(),
            follow:1.0, return_scale:1.0, ads_enter:0.32, ads_exit:0.40}
    }
}
impl Config {
    pub fn from_ini(bytes: &[u8]) -> Self {
        let mut c=Self::default();
        let text=String::from_utf8_lossy(bytes);
        for line in text.lines() {
            let line=line.split([';', '#']).next().unwrap_or("").trim().trim_start_matches('\u{feff}');
            let Some((key, raw))=line.split_once('=') else {continue};
            let Ok(v)=raw.trim().parse::<f32>() else {continue};
            if !v.is_finite() {continue}
            match key.trim().to_ascii_lowercase().as_str() {
                "enabled" => c.enabled=v!=0.0,
                "directionalshooting" => c.directional=v!=0.0,
                "yawdegrees" => c.yaw=v.clamp(0.0,20.0).to_radians(),
                "pitchdegrees" => c.pitch=v.clamp(0.0,10.0).to_radians(),
                "rolldegrees" => c.roll=v.clamp(0.0,8.0).to_radians(),
                "followpercent" => c.follow=v.clamp(10.0,200.0)/100.0,
                "returnpercent" => c.return_scale=v.clamp(10.0,300.0)/100.0,
                "adsenterms" => c.ads_enter=v.clamp(50.0,1500.0)/1000.0,
                "adsexitms" => c.ads_exit=v.clamp(50.0,1500.0)/1000.0,
                _=>{}
            }
        }
        c
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Offsets {pub yaw:f32,pub pitch:f32,pub roll:f32}
#[derive(Debug, Default)]
pub(crate) struct Bodycam {
    previous:Option<(f32,f32)>,
    target_yaw:f32, target_pitch:f32,
    yaw:f32,pitch:f32,vy:f32,vp:f32,roll:f32,weight:f32,
}
fn smooth(t:f32)->f32 {t*t*(3.0-2.0*t)}
fn wrap(a:f32)->f32 {(a+PI).rem_euclid(TAU)-PI}
fn spring(x:&mut f32,v:&mut f32,target:f32,dt:f32,limit:f32,w:f32) {
    *v+=(w*w*(target-*x)-1.9*w* *v)*dt;
    *x+=*v*dt;
    if *x>limit {*x=limit;*v=(*v).min(0.0);}
    if *x < -limit {*x= -limit;*v=(*v).max(0.0);}
}
impl Bodycam {
    pub fn reset(&mut self) {*self=Self::default();}
    pub fn update(&mut self, heading:f32,pitch:f32,lateral:f32,dt:f32,
        eligible:bool,aiming:bool,c:Config)->Offsets {
        if !eligible || !heading.is_finite() || !pitch.is_finite() || !lateral.is_finite()
            || !dt.is_finite() || dt<0.0 || dt>0.25 {
            self.reset(); return Offsets::default();
        }
        if dt==0.0 {return Offsets::default();}
        let Some((last_yaw,last_pitch))=self.previous.replace((heading,pitch)) else {
            self.weight=if aiming {0.0}else{1.0}; return Offsets::default();
        };
        let dy=wrap(heading-last_yaw);let dp=pitch-last_pitch;
        if dy.abs()>0.8 || dp.abs()>0.6 {
            self.reset();self.previous=Some((heading,pitch));return Offsets::default();
        }
        let duration=if aiming {c.ads_enter}else{c.ads_exit};
        self.weight=(self.weight+if aiming {-dt/duration}else{dt/duration}).clamp(0.0,1.0);
        let decay=(-0.75*c.return_scale*dt).exp();
        let input=if aiming {0.0}else{0.98};
        self.target_yaw=((self.target_yaw-dy*input)*decay).clamp(-c.yaw,c.yaw);
        self.target_pitch=((self.target_pitch-dp*input)*decay).clamp(-c.pitch,c.pitch);
        let mut left=dt;
        while left>0.0 {
            let h=left.min(0.008);
            spring(&mut self.yaw,&mut self.vy,self.target_yaw,h,c.yaw,6.5*c.follow);
            spring(&mut self.pitch,&mut self.vp,self.target_pitch,h,c.pitch,6.5*c.follow);
            left-=h;
        }
        let roll_target=if aiming {0.0}else{
            ((dy/dt).clamp(-8.0,8.0)*0.012+lateral.clamp(-400.0,400.0)*0.000075).clamp(-c.roll,c.roll)
        };
        self.roll+=(roll_target-self.roll)*(1.0-(-dt/0.065).exp());
        let steep=1.0-smooth(((pitch.abs().to_degrees()-65.0)/20.0).clamp(0.0,1.0));
        let w=smooth(self.weight)*steep;
        if self.weight==0.0 && aiming {
            self.target_yaw=0.0;self.target_pitch=0.0;
            self.yaw=0.0;self.pitch=0.0;self.vy=0.0;self.vp=0.0;self.roll=0.0;
        }
        Offsets {
            yaw:(0.75*self.target_yaw+0.25*self.yaw).clamp(-c.yaw,c.yaw)*w,
            pitch:(0.75*self.target_pitch+0.25*self.pitch).clamp(-c.pitch,c.pitch)*w,
            roll:self.roll.clamp(-c.roll,c.roll)*w,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn step(b:&mut Bodycam,yaw:f32,pitch:f32,ads:bool)->Offsets{
        b.update(yaw,pitch,0.0,1.0/120.0,true,ads,Config::default())
    }
    #[test] fn config_values_and_invalid_input(){
        let c=Config::from_ini(b"[Bodycam]\nYawDegrees=12\nPitchDegrees=5\nRollDegrees=4\nDirectionalShooting=0\nFollowPercent=NaN\nReturnPercent=200\nAdsEnterMs=0");
        assert!((c.yaw.to_degrees()-12.0).abs()<1e-5);
        assert!((c.pitch.to_degrees()-5.0).abs()<1e-5);
        assert!((c.roll.to_degrees()-4.0).abs()<1e-5);
        assert!(!c.directional); assert_eq!(c.follow,1.0); assert_eq!(c.return_scale,2.0);
        assert_eq!(c.ads_enter,0.05);
    }
    #[test] fn bounds_and_increased_motion(){
        let c=Config::default(); let mut b=Bodycam::default();
        step(&mut b,0.0,0.0,false);
        let o=step(&mut b,0.35,0.18,false);
        assert!(o.yaw.abs().to_degrees()>8.0);
        assert!(o.pitch.abs().to_degrees()>3.5);
        for i in 0..400 {
            let o=b.update(i as f32*0.03,(i as f32*0.04).sin(),400.0,0.008,true,false,c);
            assert!(o.yaw.abs()<=c.yaw+1e-6&&o.pitch.abs()<=c.pitch+1e-6&&o.roll.abs()<=c.roll+1e-6);
        }
    }
    #[test] fn ads_reset_and_disable(){
        let mut b=Bodycam::default();step(&mut b,0.0,0.0,false);
        assert!(step(&mut b,0.2,0.1,false).yaw<0.0);
        for _ in 0..60{step(&mut b,0.2,0.1,true);}
        assert_eq!(step(&mut b,0.2,0.1,true),Offsets::default());
        assert_eq!(b.update(0.2,0.1,0.0,0.01,false,false,Config::default()),Offsets::default());
        assert_eq!(step(&mut b,0.2,0.1,false),Offsets::default());
    }
    #[test] fn wrap_gap_and_settles(){
        let mut b=Bodycam::default();step(&mut b,TAU-0.02,0.0,false);
        let o=step(&mut b,0.02,0.0,false);
        assert!(o.yaw<0.0&&o.yaw.abs()<0.05);
        let mut o=Offsets::default();
        for _ in 0..2400{o=step(&mut b,0.02,0.0,false);}
        assert!(o.yaw.abs()<1e-5);
        assert_eq!(b.update(0.02,0.0,0.0,0.3,true,false,Config::default()),Offsets::default());
    }
}
""",encoding="utf-8")
f=base+"player_body.rs"
edit(f,"    pub tactical_bodycam_installed: bool,\n","    pub tactical_bodycam_installed: bool,\n    bodycam_config: crate::tactical_bodycam::Config,\n")
edit(f,r"""    let installed = data.and_then(|d| d.read("config\\wastelandunfiltered\\bodycam.ini")).is_some();
    body.tactical_bodycam_installed = installed;
    body.tactical_bodycam = installed;
    info!("WU Bodycam v0.1: module {}", if installed {"present"} else {"absent"});""",r"""    let bytes = data.and_then(|d| d.read("config\\wastelandunfiltered\\bodycam.ini"));
    body.tactical_bodycam_installed = bytes.is_some();
    body.bodycam_config = bytes.as_deref().map(crate::tactical_bodycam::Config::from_ini).unwrap_or_default();
    body.tactical_bodycam = body.tactical_bodycam_installed && body.bodycam_config.enabled;
    info!("WU Bodycam v0.2: installed={} enabled={} config={:?}", body.tactical_bodycam_installed, body.tactical_bodycam, body.bodycam_config);""")
edit(f,"    player.body_view = None;\n    // Set again below while","    player.body_view = None;\n    anim.wu_barrel = None;\n    // Set again below while")
edit(f,"        time.delta_secs(), bodycam_on, control.aiming);","        time.delta_secs(), bodycam_on, control.aiming, state.bodycam_config);")
edit(f,"    state.weapon_aim = if m.hands.in_hand { seen.weapon_aim_at(root) } else { None };\n","""    state.weapon_aim = if m.hands.in_hand { seen.weapon_aim_at(root) } else { None };
    // Use the actually posed first-person rig rather than the camera or the third-person
    // body root. Reset at the start of every drive_body, including early-return paths.
    if bodycam_on && state.bodycam_config.directional && !control.aiming && m.hands.in_hand && has_first {
        anim.wu_barrel = seen.posed_root.and_then(|r| seen.weapon_aim_at(r));
    }
""")
f="engine/nvf-play/src/combat.rs"
edit(f,"    pub muzzle: Option<[f32; 3]>,\n","    pub muzzle: Option<[f32; 3]>,\n    /// WU: muzzle and barrel ray from the current eligible first-person pose.\n    pub wu_barrel: Option<([f32; 3], [f32; 3])>,\n")
edit(f,"                    let leaving = shot::leaving(&world, eye, aim, anim.muzzle, reach, Some(PLAYER), control.third_person_view());","""                    // WU Directional Shooting: hip-fire starts at the animated barrel,
                    // not the render camera. Preserve the native shot for ADS, VATS,
                    // thrown/self-ammo weapons, invalid rig data or a clipped barrel.
                    let directional = if vats_shot.is_none() && !c.self_ammo && !control.aiming && !control.third_person_view() {
                        anim.wu_barrel.and_then(|(muzzle, barrel)| {
                            let d = vec::sub(muzzle, eye);
                            if !muzzle.iter().chain(barrel.iter()).all(|v| v.is_finite())
                                || vec::len(d) > 160.0 || vec::len(barrel) < 0.5
                                || vec::dot(vec::normalize(barrel), gun_dir) < 0.5
                                || world.ray(eye, muzzle, &[PLAYER]).is_some() {
                                return None;
                            }
                            Some(shot::leaving(&world, muzzle, barrel, None, reach, Some(PLAYER), false))
                        })
                    } else { None };
                    let leaving = directional.unwrap_or_else(|| shot::leaving(&world, eye, aim, anim.muzzle, reach, Some(PLAYER), control.third_person_view()));""")
edit(f,"Some(m) if arcing && !leaving.covered && world.ray(eye, m, &[PLAYER]).is_none()","Some(m) if directional.is_none() && arcing && !leaving.covered && world.ray(eye, m, &[PLAYER]).is_none()")
print("WU Bodycam v0.2 integrated.")
