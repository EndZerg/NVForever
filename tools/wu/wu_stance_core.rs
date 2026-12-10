//! WU movement state core. No physics or rendering calls here.
//! The engine adapter must supply verified capsule/pose clearance and animation
//! availability. An accepted request is NOT a teleport or a completed animation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stance { #[default] Stand, Crouch, Prone }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action { Lower, Rise, Vault, Climb }
/// Lean remains available for every ordinary grounded gait. Do not treat
/// always-run, strafe, backpedal or diagonal input as a special action.
/// The native adapter separately checks grounded state and swept clearance.
pub fn lean_locomotion_allowed(jump:bool,sprint:bool)->bool {
    !jump && !sprint
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Context {
    pub live: bool,
    pub grounded: bool,
    pub swimming: bool,
    pub locked: bool,
    pub power_armor: bool,
    pub prone_space: bool,
    pub rise_space: bool,
    pub prone_animation: bool,
    pub lean_animation: bool,
}
impl Context {
    fn accepts(self) -> bool { self.live && self.grounded && !self.swimming && !self.locked }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal { Busy, Context, MissingAnimation, Blocked, Invalid, NoChange }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transition {
    pub action: Action,
    pub from: Stance,
    pub to: Stance,
    pub duration: f32,
    elapsed: f32,
}
impl Transition {
    pub fn phase(self) -> f32 { (self.elapsed/self.duration).clamp(0.0,1.0) }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tick { Idle, Running(f32), Finished(Action), Cancelled(Action) }
#[derive(Clone, Copy, Debug, Default)]
pub struct Controller {
    pub stance: Stance,
    transition: Option<Transition>,
    lean: f32,
}
impl Controller {
    pub fn transition(&self) -> Option<Transition> { self.transition }
    pub fn lean(&self) -> f32 { self.lean }
    // Mirror native stand/crouch only when not controlling a prone or special pose.
    pub fn sync_native(&mut self, crouched: bool) {
        if self.transition.is_none() && self.stance != Stance::Prone {
            self.stance=if crouched {Stance::Crouch}else{Stance::Stand};
        }
    }
    pub fn reset(&mut self) { *self=Self::default(); }
    pub fn request_stance(&mut self, to: Stance, ctx: Context, duration: f32) -> Result<(),Refusal> {
        if self.transition.is_some() {return Err(Refusal::Busy)}
        if self.stance==to {return Err(Refusal::NoChange)}
        if !ctx.accepts() {return Err(Refusal::Context)}
        // The native crouch/stand route remains the engine's responsibility.
        if self.stance!=Stance::Prone && to!=Stance::Prone {return Err(Refusal::Invalid)}
        if !ctx.prone_animation {return Err(Refusal::MissingAnimation)}
        if to==Stance::Prone {
            if ctx.power_armor {return Err(Refusal::Context)}
            if !ctx.prone_space {return Err(Refusal::Blocked)}
        } else if !ctx.rise_space {return Err(Refusal::Blocked)}
        let action=if to==Stance::Prone {Action::Lower}else{Action::Rise};
        self.begin(action,to,duration)
    }
    fn begin(&mut self, action: Action, to: Stance, duration: f32) -> Result<(),Refusal> {
        if !duration.is_finite() || !(0.1..=8.0).contains(&duration) {return Err(Refusal::Invalid)}
        self.lean=0.0;
        self.transition=Some(Transition{action,from:self.stance,to,duration,elapsed:0.0});
        Ok(())
    }
    // Obstacle classification is supplied by the adapter. A ray alone is not clearance.
    pub fn request_traversal(&mut self, candidate: Traversal, ctx: Context) -> Result<(),Refusal> {
        if self.transition.is_some(){return Err(Refusal::Busy)}
        if !ctx.accepts() || ctx.power_armor || self.stance==Stance::Prone {return Err(Refusal::Context)}
        let action=candidate.classify()?;
        self.begin(action,self.stance,candidate.duration)
    }
    // elapsed only advances when physics and animation agree. The adapter owns swept
    // motion, collision recovery and committing the final capsule/pose.
    pub fn tick(&mut self, dt: f32, valid: bool, path_clear: bool, pose_committed: bool) -> Tick {
        let Some(mut t)=self.transition else {return Tick::Idle};
        if !valid || !path_clear || !dt.is_finite() || dt<0.0 || dt>0.25 {
            self.transition=None;
            self.lean=0.0;
            return Tick::Cancelled(t.action);
        }
        t.elapsed=(t.elapsed+dt).min(t.duration);
        if t.elapsed>=t.duration && pose_committed {
            self.stance=t.to;
            self.transition=None;
            return Tick::Finished(t.action);
        }
        self.transition=Some(t);
        Tick::Running(t.phase())
    }
    // Signed share, limited by independently collision-tested space on each side.
    // Adapter must apply this same share to body, weapon and camera, and recheck
    // the swept pose. If blocked, immediately clamp even during the ease-out.
    pub fn update_lean(&mut self, requested: f32, left_clear: f32, right_clear: f32, ctx: Context, dt: f32) -> f32 {
        if !ctx.accepts() || !ctx.lean_animation || self.transition.is_some()
            || self.stance==Stance::Prone || !dt.is_finite() || !(0.0..=0.25).contains(&dt) {
            self.lean=0.0; return 0.0
        }
        let bounded=|x:f32| if x.is_finite(){x.clamp(0.0,1.0)}else{0.0};
        let l=bounded(left_clear); let r=bounded(right_clear);
        let target=if requested.is_finite(){requested.clamp(-l,r)}else{0.0};
        self.lean=(self.lean+(target-self.lean)*(1.0-(-14.0*dt).exp())).clamp(-l,r);
        self.lean
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Traversal {
    // All values are dimensionless fractions of standing collider height, not world units.
    pub height: f32,
    pub vault_max: f32,
    pub climb_max: f32,
    pub duration: f32,
    pub stable_support: bool,
    pub landing_clear: bool,
    pub swept_path_clear: bool,
    pub vault_animation: bool,
    pub climb_animation: bool,
}
impl Traversal {
    pub fn classify(self)->Result<Action,Refusal> {
        if ![self.height,self.vault_max,self.climb_max,self.duration].iter().all(|v|v.is_finite())
            || self.height<=0.0 || self.vault_max<=0.0 || self.climb_max<=self.vault_max
            || self.height>self.climb_max || !(0.1..=8.0).contains(&self.duration) {return Err(Refusal::Invalid)}
        if !self.stable_support || !self.landing_clear || !self.swept_path_clear {return Err(Refusal::Blocked)}
        if self.height<=self.vault_max {
            if self.vault_animation {Ok(Action::Vault)}else{Err(Refusal::MissingAnimation)}
        } else if self.climb_animation {Ok(Action::Climb)}else{Err(Refusal::MissingAnimation)}
    }
}
/// Bounded three-leg mantle route in game units. Native physics must sweep the
/// actual capsule before admission and again during every fixed step.
#[derive(Clone, Copy, Debug)]
pub struct Route {
    pub start: [f32;3],
    pub landing: [f32;3],
    pub duration: f32,
    pub action: Action,
    pub clearance: f32,
    // Top of the obstacle, independent of the landing height for a vault.
    crest: f32,
}
impl Route {
    pub fn new(start:[f32;3],landing:[f32;3],duration:f32,action:Action,clearance:f32)->Option<Self>{
        if !start.iter().chain(landing.iter()).all(|n|n.is_finite())
            || !duration.is_finite() || !(0.3..=4.0).contains(&duration)
            || !clearance.is_finite() || !(2.0..=12.0).contains(&clearance)
            || !matches!(action,Action::Vault|Action::Climb)
            || landing[2]<=start[2]
            || (landing[0]-start[0]).hypot(landing[1]-start[1])<1.0 {
            return None;
        }
        Some(Self{start,landing,duration,action,clearance,crest:landing[2]})
    }
    /// A low obstacle with a landing on the opposite side, potentially at
    /// the original ground level. The adapter supplies the measured obstacle top.
    pub fn over(start:[f32;3],landing:[f32;3],crest:f32,duration:f32,clearance:f32)->Option<Self>{
        if !crest.is_finite() || crest<=start[2] || crest<=landing[2]
            || !landing.iter().all(|n|n.is_finite()){return None}
        // Reuse ordinary route validation for finite coordinates and timing.
        let mut r=Self::new(start,[landing[0],landing[1],crest],duration,Action::Vault,clearance)?;
        r.landing=landing;
        Some(r)
    }
    pub fn points(self)->[[f32;3];4] {
        let z=self.crest+self.clearance;
        [self.start,[self.start[0],self.start[1],z],[self.landing[0],self.landing[1],z],self.landing]
    }
    pub fn at(self,phase:f32)->[f32;3]{
        let p=if phase.is_finite(){phase.clamp(0.0,1.0)}else{0.0};
        let pts=self.points();
        let (i,t)=if p<0.40{(0,p/0.40)}else if p<0.85{(1,(p-0.40)/0.45)}else{(2,(p-0.85)/0.15)};
        let t=t.clamp(0.0,1.0);
        let t=t*t*(3.0-2.0*t);
        std::array::from_fn(|j|pts[i][j]+(pts[i+1][j]-pts[i][j])*t)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn context()->Context {Context{live:true,grounded:true,prone_space:true,rise_space:true,prone_animation:true,lean_animation:true,..Default::default()}}
    fn candidate()->Traversal {Traversal{height:0.6,vault_max:0.7,climb_max:1.4,duration:1.0,stable_support:true,landing_clear:true,swept_path_clear:true,vault_animation:true,climb_animation:true}}
    #[test] fn no_pose_commit_no_stance_change(){
        let mut c=Controller::default();
        c.request_stance(Stance::Prone,context(),0.5).unwrap();
        assert_eq!(c.tick(0.25,true,true,false),Tick::Running(0.5));
        assert_eq!(c.tick(0.25,true,true,false),Tick::Running(1.0));
        assert_eq!(c.stance,Stance::Stand);
        assert_eq!(c.tick(0.0,true,true,true),Tick::Finished(Action::Lower));
        assert_eq!(c.stance,Stance::Prone);
        assert_eq!(c.request_stance(Stance::Crouch,Context{rise_space:false,..context()},0.5),Err(Refusal::Blocked));
        c.request_stance(Stance::Crouch,context(),0.5).unwrap();
        assert_eq!(c.tick(0.25,true,false,false),Tick::Cancelled(Action::Rise));
        assert_eq!(c.stance,Stance::Prone);
    }
    #[test] fn guards_and_no_camera_only_fallback(){
        let mut c=Controller::default();
        for ctx in [Context{swimming:true,..context()},Context{locked:true,..context()},Context{power_armor:true,..context()},Context{grounded:false,..context()}] {
            assert_eq!(c.request_stance(Stance::Prone,ctx,0.5),Err(Refusal::Context));
        }
        assert_eq!(c.request_stance(Stance::Prone,Context{prone_animation:false,..context()},0.5),Err(Refusal::MissingAnimation));
        assert_eq!(c.request_stance(Stance::Prone,Context{prone_space:false,..context()},0.5),Err(Refusal::Blocked));
        assert_eq!(c.request_stance(Stance::Prone,context(),f32::NAN),Err(Refusal::Invalid));
    }
    #[test] fn traversal_requires_path_support_and_animation(){
        let mut c=Controller::default();
        assert_eq!(candidate().classify(),Ok(Action::Vault));
        assert_eq!(Traversal{height:1.0,..candidate()}.classify(),Ok(Action::Climb));
        assert_eq!(Traversal{height:1.8,..candidate()}.classify(),Err(Refusal::Invalid));
        assert_eq!(Traversal{swept_path_clear:false,..candidate()}.classify(),Err(Refusal::Blocked));
        assert_eq!(Traversal{stable_support:false,..candidate()}.classify(),Err(Refusal::Blocked));
        assert_eq!(Traversal{landing_clear:false,..candidate()}.classify(),Err(Refusal::Blocked));
        assert_eq!(Traversal{vault_animation:false,..candidate()}.classify(),Err(Refusal::MissingAnimation));
        assert_eq!(c.request_traversal(candidate(),context()),Ok(()));
        assert_eq!(c.request_traversal(candidate(),context()),Err(Refusal::Busy));
        assert_eq!(c.tick(0.01,false,true,false),Tick::Cancelled(Action::Vault));
        assert!(c.transition().is_none());
    }
    #[test] fn lean_persists_across_ground_gait_changes(){
        let mut c=Controller::default();
        for crouched in [false,false,true,true,false] {
            c.sync_native(crouched);
            let ctx=Context{lean_animation:lean_locomotion_allowed(false,false),..context()};
            assert!(c.update_lean(1.0,1.0,1.0,ctx,0.1)>0.0);
        }
        // Jump or dedicated sprint is still a valid cancellation.
        for (jump,sprint) in [(true,false),(false,true),(true,true)] {
            let ctx=Context{lean_animation:lean_locomotion_allowed(jump,sprint),..context()};
            assert_eq!(c.update_lean(1.0,1.0,1.0,ctx,0.1),0.0);
        }
        assert!(c.update_lean(-1.0,1.0,1.0,context(),0.1)<0.0);
        assert_eq!(c.update_lean(-1.0,0.0,1.0,context(),0.1),0.0);
    }
    #[test] fn lean_respects_obstacles_and_missing_assets(){
        let mut c=Controller::default();
        let a=c.update_lean(1.0,1.0,0.4,context(),0.1);
        assert!(a>0.0 && a<=0.4);
        assert_eq!(c.update_lean(1.0,1.0,0.0,context(),0.1),0.0);
        assert!(c.update_lean(-1.0,0.2,1.0,context(),0.1)<0.0);
        assert_eq!(c.update_lean(-1.0,1.0,1.0,Context{lean_animation:false,..context()},0.1),0.0);
        assert_eq!(c.update_lean(1.0,1.0,1.0,context(),f32::NAN),0.0);
    }
    #[test] fn route_never_moves_across_below_clearance(){
        let r=Route::new([0.0,0.0,0.0],[0.0,60.0,40.0],0.8,Action::Vault,6.0).unwrap();
        assert_eq!(r.at(0.0),r.start);
        assert_eq!(r.at(0.2)[1],0.0);
        assert!((r.at(0.6)[2]-46.0).abs()<0.001);
        assert!((r.at(0.95)[1]-60.0).abs()<0.001);
        assert!((r.at(1.0)[2]-40.0).abs()<0.001);
        assert!(Route::new(r.start,r.landing,f32::NAN,Action::Vault,6.0).is_none());
        assert!(Route::new(r.start,[0.0,60.0,-1.0],0.8,Action::Vault,6.0).is_none());
    }
    #[test] fn low_vault_keeps_crest_even_with_ground_level_landing(){
        let r=Route::over([0.0,0.0,0.0],[0.0,90.0,0.0],35.0,1.0,6.0).unwrap();
        assert_eq!(r.at(0.0),r.start);
        assert_eq!(r.at(1.0),r.landing);
        assert!((r.at(0.6)[2]-41.0).abs()<0.001);
        assert!(Route::over(r.start,r.landing,-1.0,1.0,6.0).is_none());
        assert!(Route::over(r.start,[0.0,90.0,40.0],35.0,1.0,6.0).is_none());
    }
    #[test] fn reset_and_native_stance(){
        let mut c=Controller::default();
        c.sync_native(true);
        assert_eq!(c.stance,Stance::Crouch);
        c.request_traversal(candidate(),context()).unwrap();
        c.reset();
        assert_eq!(c.stance,Stance::Stand);
        assert!(c.transition().is_none());
    }
}
