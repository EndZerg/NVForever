//! Native movement observation, lean, prone and low vault.
use bevy::prelude::*;
use bevy::window::{CursorOptions,PrimaryWindow};
use fnv_collide::{Iso,Shape};
use fnv_phys::Filter;
use crate::{PlaySet, PlayState, bindings::{ControlInput,Control,GAME_CONTROLS}, control::{PlayerControl, ControlLocks}, player::{MoveIntent, ViewDriven, NoClip, PlayerToddler, Player,BodySet}, phys::PhysState, furniture::PlayerSeat};
use crate::wu_stance_core::{Controller, Context, Action, Route, Traversal, Tick, Stance as WuStance};
use fnv_phys::{Character, CharacterStep, PhysWorld, Owner};
use crate::wu_movement::WuMovement;

pub const MAX_LEAN_DEG:f32=12.0;
const PRONE_HOLSTER_TIMEOUT_SECS: f64 = 5.0;
#[derive(Resource, Default)]
pub struct NativeStance {
    pub controller: Controller,
    pub context: Context,
    pub travel_serial: Option<u64>,
    pub body_height: Option<f32>,
    pub traversal_ready: [f32;2],
    pub traversal_view_ok: bool,
    pub prone_view_ok: bool,
    // One bit per validated holstered pose (idle, forward, backward, left, right).
    pub prone_clip_mask: u8,
    pub prone_pose_context_ok: bool,
    pub prone_weapon_ready: Option<u32>,
    pub prone_holstered: bool,
    prone_entry_requested: Option<f64>,
    pub prone_exit_requested: bool,
    pub prone_settle:f32,
    prone_return_sneak: bool,
    pub traversal_pose: Option<(Action,f32)>,
    route: Option<(Route,Owner,f32,f32)>,
}
impl NativeStance {
    pub fn traversing(&self)->bool { self.route.is_some() }
    pub fn cancel_traversal(&mut self){
        if self.route.take().is_some(){self.controller.reset();}
        self.traversal_pose=None;
    }
    pub fn begin_frame(&mut self){
        if self.route.is_none(){self.traversal_pose=None;}
    }
    pub fn advance_traversal(&mut self,world:&mut PhysWorld,c:&mut Character,dt:f32,heading:f32)->Option<CharacterStep>{
        let (route,owner,surface,asked_heading)=self.route?;
        let Some(t)=self.controller.transition() else {self.cancel_traversal();return None};
        let delta=(heading-asked_heading+std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)-std::f32::consts::PI;
        if !dt.is_finite() || dt<=0.0 || dt>0.25 || c.swimming || delta.abs()>0.26
            || Vec3::from_array(c.feet).distance(Vec3::from_array(route.at(t.phase())))>1.0
            || !world.wu_fixed_owner(owner) || !support_still(world,c,route,owner,surface) {
            self.cancel_traversal();return None
        }
        let phase=(t.phase()+dt/route.duration).min(1.0);
        let finished=phase>=1.0;
        let Some(step)=world.wu_traversal_step(c,route.at(phase),finished) else{
            self.cancel_traversal();return None
        };
        let tick=self.controller.tick(dt,true,true,finished);
        self.traversal_pose=Some((route.action,phase));
        if matches!(tick,Tick::Finished(_)){self.route=None;}
        Some(step)
    }
}
fn support_filter(c:&Character)->Filter{
    Filter{exclude:vec![c.key()],no_actors:true,no_dynamic:true,exclude_layers:c.ignore_layers,..Default::default()}
}
fn support_still(world:&mut PhysWorld,c:&Character,route:Route,owner:Owner,z:f32)->bool{
    let f=support_filter(c);
    let at=[route.landing[0],route.landing[1],z+12.0];
    world.queries_no_hitvol().ray(at,[0.0,0.0,-1.0],20.0,&f)
        .is_some_and(|h|h.owner==owner && (h.point[2]-z).abs()<1.0 && h.normal[2]>=0.9)
}
// First prefer a short, low obstacle with a solid landing beyond it. The
// native capsule must clear the crest and both sides throughout the route.
fn plan_over(p:&mut PhysState,heading:f32,ready:[f32;2])->Option<(Route,Owner,f32,Traversal)>{
    let c=p.player.as_ref()?;
    if !c.grounded || c.swimming || !heading.is_finite() || ready[0]<=0.0{return None}
    let h=c.params.height;
    if h<fnv_phys::character::HEIGHT*0.9{return None}
    let start=Vec3::from_array(c.feet);
    let fwd=Vec3::new(heading.sin(),heading.cos(),0.0);
    let right=Vec3::new(heading.cos(),-heading.sin(),0.0);
    let r=c.params.radius;
    let filter=support_filter(c);
    // Gather candidates with the read-only scene query, then sweep outside
    // that borrow. A valid center ray alone is never sufficient.
    let (face_owner,crest,ratio,candidates)={
        let q=p.world.queries_no_hitvol();
        let face=q.ray((start+Vec3::Z*(c.params.step_height+3.0)).to_array(),fwd.to_array(),r+34.0,&filter)?;
        if face.normal[2].abs()>0.45 || Vec3::from_array(face.normal).dot(fwd)>-0.4{return None}
        let near=start+fwd*(face.distance+4.0);
        let top=q.ray((near+Vec3::Z*(h+12.0)).to_array(),[0.0,0.0,-1.0],h+10.0,&filter)?;
        if top.owner.key()!=face.owner.key() || top.normal[2]<0.9{return None}
        let rise=top.point[2]-start.z;
        let ratio=rise/h;
        if rise<=c.params.step_height+2.0 || ratio>0.35{return None}
        let crest=top.point[2]+c.params.rest_gap(top.shell)+1.0;
        let mut candidates=Vec::new();
        // Search a bounded distance beyond the obstacle. Require a walkable
        // footprint, no large drop, and no landing back on the obstacle top.
        for extra in [0.0,8.0,16.0,24.0,32.0,40.0,48.0,56.0,64.0]{
            let target=start+fwd*(face.distance+r+7.0+extra);
            let Some(hit)=q.ray((target+Vec3::Z*(h+12.0)).to_array(),[0.0,0.0,-1.0],h+12.0+c.params.step_height,&filter)else{continue};
            let z=hit.point[2];
            if hit.normal[2]<0.9 || z>=top.point[2]-8.0 || (z-start.z).abs()>c.params.step_height{continue}
            let broad=[fwd,-fwd,right,-right].into_iter().all(|v|{
                let at=Vec3::new(target.x,target.y,z+12.0)+v*r*0.65;
                q.ray(at.to_array(),[0.0,0.0,-1.0],20.0,&filter).is_some_and(|s|
                    s.owner.key()==hit.owner.key() && s.normal[2]>=0.9 && (s.point[2]-z).abs()<=2.0)
            });
            if broad{candidates.push((hit.owner,z,[target.x,target.y,z+c.params.rest_gap(hit.shell)+1.0]));}
        }
        (face.owner,crest,ratio,candidates)
    };
    if !p.world.wu_fixed_owner(face_owner){return None}
    for (owner,z,landing) in candidates {
        if !p.world.wu_fixed_owner(owner)||!p.ready_at(landing){continue}
        let Some(route)=Route::over(start.to_array(),landing,crest,ready[0],6.0)else{continue};
        let c=p.player.as_ref()?;
        if route.points().windows(2).any(|s|!p.world.wu_character_path_clear(c,s[0],s[1])){continue}
        return Some((route,owner,z,Traversal{height:ratio,vault_max:0.35,duration:ready[0],
            stable_support:true,landing_clear:true,swept_path_clear:true,vault_animation:true}))
    }
    None
}
// Broad, fixed, near-horizontal tops are the fallback. No loose objects or
// moving doors. Ordinary Jump is not intercepted.
fn plan_route(p:&mut PhysState,heading:f32,ready:[f32;2])->Option<(Route,Owner,f32,Traversal)>{
    let c=p.player.as_ref()?;
    if !c.grounded || c.swimming || !heading.is_finite(){return None}
    let h=c.params.height;
    if h<fnv_phys::character::HEIGHT*0.9{return None}
    let start=Vec3::from_array(c.feet);
    let fwd=Vec3::new(heading.sin(),heading.cos(),0.0);
    let right=Vec3::new(heading.cos(),-heading.sin(),0.0);
    let radius=c.params.radius;
    let filter=support_filter(c);
    let q=p.world.queries_no_hitvol();
    let face=q.ray((start+Vec3::Z*(c.params.step_height+3.0)).to_array(),fwd.to_array(),radius+34.0,&filter)?;
    if face.normal[2].abs()>0.45 || Vec3::from_array(face.normal).dot(fwd)>-0.4{return None}
    let target=start+fwd*(face.distance+radius+7.0);
    let top=q.ray((target+Vec3::Z*(h+12.0)).to_array(),[0.0,0.0,-1.0],h+10.0,&filter)?;
    if top.normal[2]<0.9 || top.owner.key()!=face.owner.key(){return None}
    let rise=top.point[2]-start.z;
    let fraction=rise/h;
    // 0.35: low-obstacle boundary observed in Mantle; maximum is provisional.
    if rise<=c.params.step_height+2.0 || fraction>0.35{return None}
    for v in [fwd,-fwd,right,-right]{
        let at=Vec3::new(target.x,target.y,top.point[2]+12.0)+v*radius*0.65;
        let s=q.ray(at.to_array(),[0.0,0.0,-1.0],20.0,&filter)?;
        if s.owner.key()!=top.owner.key() || s.normal[2]<0.9 || (s.point[2]-top.point[2]).abs()>2.0{return None}
    }
    let kind=Action::Vault;
    let duration=ready[0];
    let landing=[target.x,target.y,top.point[2]+c.params.rest_gap(top.shell)+1.0];
    let route=Route::new(start.to_array(),landing,duration,kind,6.0)?;
    if !p.world.wu_fixed_owner(face.owner) || !p.world.wu_fixed_owner(top.owner) || !p.ready_at(landing){return None}
    let c=p.player.as_ref()?;
    if route.points().windows(2).any(|s|!p.world.wu_character_path_clear(c,s[0],s[1])){return None}
    let candidate=Traversal{height:fraction,vault_max:0.35,duration,
        stable_support:true,landing_clear:true,swept_path_clear:true,
        vault_animation:ready[0]>0.0};
    Some((route,top.owner,top.point[2],candidate))
}
pub fn register(app: &mut App) {
    app.init_resource::<NativeStance>()
        .add_systems(Update, observe.in_set(PlaySet::Physics).after(crate::player::log_status).before(BodySet));
}
// Sample conservative spheres along the upright body's torso/head/arms. A true
// sweep is used, not a ray. This is a conservative approximation, not a new
// articulated player collider. Errors and overlaps fail closed.
fn side_clear(p:&mut PhysState,feet:Vec3,heading:f32,height:f32,sign:f32)->f32{
    let Some(c)=p.player.as_ref() else {return 0.0};
    // Ignore detailed hit volumes, but keep other characters' solid capsules.
    // Excluding the player's own key avoids colliding with our own character.
    let filter=Filter{exclude:vec![c.key()],exclude_layers:fnv_phys::layers::character_ignores().union(fnv_phys::layers::actor_volumes()),..Default::default()};
    let forward=Vec3::new(heading.sin(),heading.cos(),0.0);
    let right=Vec3::new(heading.cos(),-heading.sin(),0.0);
    let angle=MAX_LEAN_DEG.to_radians()*sign;
    let turn=Quat::from_axis_angle(forward,angle);
    let queries=p.world.queries_no_hitvol();
    let mut limit=1.0_f32;
    for (z,ahead,radius) in [(0.22,0.0,12.0),(0.48,0.0,12.0),(0.72,0.0,14.0),(0.94,0.0,10.0),(0.68,25.0,10.0)]{
        let local=Vec3::Z*(height*z)+forward*ahead;
        let origin=feet+local;
        let delta=turn*local-local;
        // The chord approximates the short arc; extra sphere radius and contact
        // margin give conservative clearance for small angles.
        let shape=Shape::Sphere{radius:radius+3.0};
        let at=Iso{translation:origin.to_array(),..Iso::IDENTITY};
        let motion=if delta.dot(right)*sign<0.0 {return 0.0}else{delta.to_array()};
        // Reject an already obstructed envelope, including a nearby NPC capsule.
        // Query errors fail closed, rather than allowing a camera-only lean.
        match queries.overlap(&shape,&at,&filter) {
            Ok(owners) if owners.is_empty()=>{},
            _=>return 0.0,
        }
        match queries.sweep(&shape,&at,motion,&filter){
            Ok(None)=>{},
            Ok(Some(h))=>limit=limit.min((h.fraction-0.1).clamp(0.0,1.0)),
            Err(_)=>return 0.0,
        }
    }
    limit
}
fn key(input:&ControlInput,k:KeyCode)->bool{
    !GAME_CONTROLS.iter().any(|(c,_,_)|input.bindings.get(*c).key==Some(k))
        && !input.blocked.as_ref().is_some_and(|b|b.keys.contains(&k))
        && input.keys.pressed(k)
}
#[allow(clippy::too_many_arguments)]
fn observe(
    mut native: ResMut<NativeStance>,
    state: Option<Res<State<PlayState>>>,
    mut phys: Option<ResMut<PhysState>>,
    player: Option<Res<Player>>,
    mut control: Option<ResMut<PlayerControl>>,
    intent: Option<Res<MoveIntent>>,
    locks: Option<Res<ControlLocks>>,
    (seat,driven,noclip,toddler,wu): (Option<Res<PlayerSeat>>,Option<Res<ViewDriven>>,Option<Res<NoClip>>,Option<Res<PlayerToddler>>,Option<Res<WuMovement>>),
    input: Option<ControlInput>,
    cursor:Query<&CursorOptions,With<PrimaryWindow>>,
    time:Res<Time>,
) {
    let (Some(p), Some(c), Some(input)) = (phys.as_deref_mut(), control.as_deref_mut(), input) else {
        *native = NativeStance::default();
        return;
    };
    if native.travel_serial!=Some(p.travel_serial) {
        native.cancel_traversal();
        native.controller.reset();
        native.traversal_ready=[0.0;2];
        native.traversal_view_ok=false;
        native.prone_view_ok=false;
        native.prone_clip_mask=0;
        native.prone_pose_context_ok=false;
        native.prone_weapon_ready=None;
        native.prone_holstered=false;
        native.prone_entry_requested=None;
        native.prone_exit_requested=false;
        native.prone_settle=0.0;
        native.travel_serial=Some(p.travel_serial);
    }
    // The collider is authoritative. Even when a setting is turned off, an
    // obstructed player stays prone until actual standing clearance is available.
    let prone=p.player.as_ref().is_some_and(PhysWorld::wu_is_prone);
    native.prone_settle=(native.prone_settle-time.delta_secs().clamp(0.0,0.25)).max(0.0);
    let prone_pressed = input.just_pressed(Control::WuProne);
    let prone_conflict = input.bindings.wu_binding_conflicts(Control::WuProne);
    let prone_toggle = prone_pressed && !prone_conflict && !input.controller()
        && crate::player::look_input_on(&cursor, false);
    let prone_allowed=wu.as_deref().is_some_and(|w|w.prone_enabled&&w.armor_id.is_none())
        &&state.as_deref().is_some_and(|s|*s.get()==PlayState::Playing)
        &&native.prone_view_ok&&!c.cinematic&&!c.scene_cam&&!c.wheel
        &&!c.sprint_held&&c.talk_camera==0.0
        &&!locks.as_deref().is_some_and(|l|l.any())
        &&!seat.as_deref().is_some_and(|s|s.hold.is_some())
        &&!driven.as_deref().is_some_and(|d|d.0)&&!noclip.as_deref().is_some_and(|n|n.0)
        &&!toddler.as_deref().is_some_and(|t|t.active)
        &&p.player.as_ref().is_some_and(|ch|ch.grounded&&!ch.swimming);
    if prone || !prone_allowed || native.traversing() || input.suppressed()
        || input.controller() || !crate::player::look_input_on(&cursor,false) {
        native.prone_entry_requested = None;
    } else if prone_toggle {
        native.prone_entry_requested = native.prone_entry_requested.is_none().then(|| time.elapsed_secs_f64());
        if native.prone_entry_requested.is_some() && (c.weapon_out || !native.prone_holstered) {
            info!("WU prone: waiting for the native holster animation");
        }
    } else if native.prone_entry_requested.is_some_and(|at| time.elapsed_secs_f64() - at >= PRONE_HOLSTER_TIMEOUT_SECS) {
        native.prone_entry_requested = None;
        info!("WU prone: holster did not complete; entry cancelled");
    }
    // Report only a deliberate key edge, never every frame. This separates
    // input admission, animation readiness, control state and physical clearance.
    if prone_pressed {
        info!("WU prone request: admitted_input={} allowed={} active={} clips={:05b} pose_context={} holstered={} weapon_out={} aiming={} trigger={} reload={} enabled={} armor={} playing={} grounded={} swimming={} locks={} suppressed={} controller={} key_conflict={}",
            prone_toggle,prone_allowed,prone,native.prone_clip_mask,native.prone_pose_context_ok,
            native.prone_holstered,c.weapon_out,c.aiming,c.trigger,c.reload,
            wu.as_deref().is_some_and(|w|w.prone_enabled),wu.as_deref().is_some_and(|w|w.armor_id.is_some()),
            state.as_deref().is_some_and(|s|*s.get()==PlayState::Playing),
            p.player.as_ref().is_some_and(|ch|ch.grounded),p.player.as_ref().is_some_and(|ch|ch.swimming),
            locks.as_deref().is_some_and(|l|l.any()),input.suppressed(),input.controller(),
            prone_conflict);
    }
    if prone {
        if prone_toggle||!prone_allowed {native.prone_exit_requested=true;}
        if native.prone_exit_requested{
            // Finish holstering before switching to upright animation/collision.
            c.weapon_out=false;c.aiming=false;c.trigger=false;c.reload=false;
            if native.prone_holstered {
                if let Some(ch)=p.player.as_mut() {
                    if p.world.wu_set_prone(ch,None) {
                        c.sneak=native.prone_return_sneak;
                        native.controller.reset();
                        native.prone_exit_requested=false;
                        native.prone_settle=0.0;
                        native.prone_weapon_ready=None;
                        info!("WU prone: restored upright collision");
                    } else if prone_allowed {
                        native.prone_exit_requested=false;
                        info!("WU prone: cannot rise, clearance blocked");
                    }
                }
            }
        }
        if p.player.as_ref().is_some_and(PhysWorld::wu_is_prone) {
            c.sneak=true;
            native.cancel_traversal();
            native.controller.stance=WuStance::Prone;
            native.context=Context::default();
            native.body_height=p.player.as_ref().map(|ch|ch.params.height);
            return
        }
    } else if native.prone_entry_requested.is_some() {
        c.weapon_out = false;
        c.aiming = false;
        c.trigger = false;
        c.reload = false;
        if let (true, Some(pl), Some(ch)) = (native.prone_holstered, player.as_deref(), p.player.as_mut()) {
            native.prone_entry_requested = None;
            if p.world.wu_set_prone(ch,Some(pl.heading)) {
                native.prone_return_sneak=c.sneak;
                native.prone_exit_requested=false;
                native.prone_settle=0.25;
                native.prone_weapon_ready=None;
                c.sneak=true;
                native.controller.reset();
                native.controller.stance=WuStance::Prone;
                native.body_height=Some(ch.params.height);
                info!("WU prone: horizontal collider accepted");
                return
            } else {
                info!("WU prone: entry refused by native horizontal collider clearance or dimensions");
            }
        }
    }
    let ch=p.player.as_ref();
    native.body_height=ch.map(|ch|ch.params.height);
    let grounded=ch.is_some_and(|ch|ch.grounded);
    let swimming=ch.is_some_and(|ch|ch.swimming);
    let h=ch.map_or(0.0,|ch|ch.params.height);
    let locked=locks.as_deref().is_some_and(|l|l.movement||l.sneaking||l.looking||l.fighting)
        || seat.as_deref().is_some_and(|s|s.hold.is_some())
        || driven.as_deref().is_some_and(|d|d.0) || noclip.as_deref().is_some_and(|n|n.0)
        || toddler.as_deref().is_some_and(|t|t.active) || c.cinematic || c.scene_cam || c.wheel;
    let live=state.as_deref().is_some_and(|s|*s.get()==PlayState::Playing) && ch.is_some();
    let crouched=intent.as_deref().is_some_and(|i|i.sneak)||c.sneak;
    let lean_gait=crate::wu_stance_core::lean_locomotion_allowed(intent.as_deref().is_some_and(|i|i.jump),c.sprint_held);
    let enabled=wu.as_deref().is_some_and(|w|w.lean_enabled);
    let armored=wu.as_deref().is_some_and(|w|w.armor_id.is_some());
    native.context=Context {
        live,grounded,swimming,locked,
        power_armor:armored,
        prone_space:false, rise_space:false, prone_animation:false,
        lean_animation:enabled&&!armored&&lean_gait&&!c.third_person_view()
            &&c.talk_camera==0.0&&!input.suppressed()&&!input.controller()&&!input.held(Control::Use)
            &&crate::player::look_input_on(&cursor,false),
    };
    if !live || swimming || locked {native.cancel_traversal();native.controller.reset();}
    native.controller.sync_native(crouched);
    let ctx=native.context;
    let lean = |ctl| input.pressed(ctl) && !input.bindings.wu_binding_conflicts(ctl);
    let requested = (i32::from(lean(Control::WuLeanRight)) - i32::from(lean(Control::WuLeanLeft))) as f32;
    let mut left=0.0;let mut right=0.0;
    if ctx.live&&ctx.grounded&&!ctx.swimming&&!ctx.locked&&ctx.lean_animation {
        if let Some(pl)=player.as_deref().filter(|_|h>0.0) {
            // When the native sneak collider is not shortened, use its visual height.
            let h=if crouched {h.min(fnv_phys::character::HEIGHT*fnv_phys::character::CROUCH_HEIGHT_SCALE)}else{h};
            let old=native.controller.lean();
            let at=Vec3::from_array(pl.feet);
            let v=p.player.as_ref().map_or([0.0;2],|c|c.velocity);
            let predict=at+Vec3::new(v[0],v[1],0.0)*time.delta_secs().clamp(0.0,0.1);
            // Revalidate at the actual current feet and the next short movement
            // segment. The render is clamped immediately if either side closes.
            if requested<0.0||old<0.0 {
                left=side_clear(p,at,pl.heading,h,-1.0);
                if predict.distance(at)>0.1{left=left.min(side_clear(p,predict,pl.heading,h,-1.0));}
            }
            if requested>0.0||old>0.0 {
                right=side_clear(p,at,pl.heading,h,1.0);
                if predict.distance(at)>0.1{right=right.min(side_clear(p,predict,pl.heading,h,1.0));}
            }
        }
    }
    native.controller.update_lean(requested,left,right,ctx,time.delta_secs());
    let traversal_enabled=wu.as_deref().is_some_and(|w|w.traversal_enabled);
    let traversal_allowed=traversal_enabled && live && !swimming && !locked && !armored
        && !c.sneak && !c.weapon_out && !c.aiming && !c.sprint_held && !c.third_person_view()
        && !c.trigger && !c.reload && c.talk_camera==0.0 && !input.suppressed()
        && !input.controller() && !input.held(Control::Use)
        && native.traversal_view_ok && crate::player::look_input_on(&cursor,false);
    if !traversal_allowed {native.cancel_traversal();return}
    if grounded && !native.traversing() && key(&input,KeyCode::Numpad8) && input.keys.just_pressed(KeyCode::Numpad8) {
        if let Some(pl)=player.as_deref() {
            if let Some((route,owner,z,candidate))=plan_over(p,pl.heading,native.traversal_ready).or_else(||plan_route(p,pl.heading,native.traversal_ready)){
                if native.controller.request_traversal(candidate,ctx).is_ok(){
                    native.route=Some((route,owner,z,pl.heading));
                    native.traversal_pose=Some((route.action,0.0));
                    info!("WU traversal: admitted {:?} ({:.2} s)",route.action,route.duration);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use bevy::window::CursorGrabMode;

    fn movement_scene() -> App {
        let mut phys = PhysState::default();
        let mut ch = phys.world.add_character(1, Default::default(), [0.0, 0.0, 2.0]);
        ch.grounded = true;
        phys.player = Some(ch);
        let mut wu = WuMovement::default();
        wu.prone_enabled = true;
        wu.lean_enabled = true;
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .insert_state(PlayState::Playing)
            .insert_resource(phys)
            .insert_resource(NativeStance {
                travel_serial: Some(0), prone_view_ok: true, prone_clip_mask: 0b11111, ..Default::default()
            })
            .insert_resource(wu)
            .insert_resource(Player {
                heading: 0.0, pitch: 0.0, eye_height: 112.0, feet: [0.0, 0.0, 2.0],
                body_eye: None, body_view: None, placed: None,
            })
            .insert_resource(PlayerControl { weapon_out: true, ..Default::default() })
            .init_resource::<crate::bindings::Bindings>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<Time>()
            .add_systems(Update, observe);
        app.world_mut().spawn((PrimaryWindow, CursorOptions { grab_mode: CursorGrabMode::Confined, ..Default::default() }));
        app
    }

    #[test]
    fn wu_prone_entry_waits_for_holstering_and_cancels_when_blocked() {
        for cancel in [false, true] {
            let mut app = movement_scene();
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyC);
            app.update();
            assert!(!app.world().resource::<PlayerControl>().weapon_out);
            assert!(app.world().resource::<NativeStance>().prone_entry_requested.is_some());
            assert!(!app.world().resource::<PhysState>().player.as_ref().is_some_and(PhysWorld::wu_is_prone));
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset(KeyCode::KeyC);
            if cancel {
                app.insert_resource(ControlLocks { movement: true, ..Default::default() });
                app.update();
                app.world_mut().remove_resource::<ControlLocks>();
            }
            app.world_mut().resource_mut::<NativeStance>().prone_holstered = true;
            app.update();
            assert_eq!(app.world().resource::<PhysState>().player.as_ref().is_some_and(PhysWorld::wu_is_prone), !cancel);
            assert!(app.world().resource::<NativeStance>().prone_entry_requested.is_none());
        }
    }

    #[test]
    fn wu_prone_releases_a_stalled_holster_request() {
        let mut app = movement_scene();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyC);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset(KeyCode::KeyC);
        app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f64(PRONE_HOLSTER_TIMEOUT_SECS));
        app.update();
        assert!(app.world().resource::<NativeStance>().prone_entry_requested.is_none());
    }

    #[test]
    fn wu_lean_stays_active_with_ground_movement_and_yields_to_glance() {
        let mut app = movement_scene();
        app.insert_resource(MoveIntent { forward: 1.0, right: -1.0, ..Default::default() });
        app.world_mut().resource_mut::<PhysState>().player.as_mut().unwrap().velocity = [20.0, 10.0];
        app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(0.1));
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyE);
        app.update();
        assert!(app.world().resource::<NativeStance>().controller.lean() > 0.0);
        app.insert_resource(crate::bindings::ControlHold { glance: true, ..Default::default() });
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(app.world().resource::<NativeStance>().controller.lean(), 0.0);
    }
}
