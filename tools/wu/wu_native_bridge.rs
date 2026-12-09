//! Read-only native stance/physics bridge. It never requests movement or fakes pose assets.
use bevy::prelude::*;
use crate::{PlaySet, PlayState, control::{PlayerControl, ControlLocks}, player::{MoveIntent, ViewDriven, NoClip, PlayerToddler}, phys::PhysState, furniture::PlayerSeat};
use crate::wu_stance_core::{Controller, Context};
use crate::wu_movement::WuMovement;

#[derive(Resource, Default)]
pub struct NativeStance {
    pub controller: Controller,
    pub context: Context,
    pub travel_serial: Option<u64>,
    pub body_height: Option<f32>,
}
pub fn register(app: &mut App) {
    app.init_resource::<NativeStance>()
        .add_systems(Update, observe.after(PlaySet::Physics).before(PlaySet::Activation));
}
fn observe(
    mut native: ResMut<NativeStance>,
    state: Option<Res<State<PlayState>>>,
    phys: Option<Res<PhysState>>,
    control: Option<Res<PlayerControl>>,
    intent: Option<Res<MoveIntent>>,
    locks: Option<Res<ControlLocks>>,
    (seat,driven,noclip,toddler,wu): (Option<Res<PlayerSeat>>,Option<Res<ViewDriven>>,Option<Res<NoClip>>,Option<Res<PlayerToddler>>,Option<Res<WuMovement>>),
) {
    let (Some(p),Some(c))=(phys.as_deref(),control.as_deref()) else {
        *native=NativeStance::default(); return
    };
    if native.travel_serial!=Some(p.travel_serial) {
        native.controller.reset();
        native.travel_serial=Some(p.travel_serial);
    }
    let ch=p.player.as_ref();
    native.body_height=ch.map(|ch|ch.params.height);
    let locked=locks.as_deref().is_some_and(|l|l.movement||l.sneaking||l.looking||l.fighting)
        || seat.as_deref().is_some_and(|s|s.hold.is_some())
        || driven.as_deref().is_some_and(|d|d.0) || noclip.as_deref().is_some_and(|n|n.0)
        || toddler.as_deref().is_some_and(|t|t.active) || c.cinematic || c.scene_cam || c.wheel;
    native.context=Context {
        live: state.as_deref().is_some_and(|s|*s.get()==PlayState::Playing) && ch.is_some(),
        grounded: ch.is_some_and(|ch|ch.grounded),
        swimming: ch.is_some_and(|ch|ch.swimming),
        locked,
        power_armor: wu.as_deref().is_some_and(|w|w.armor_id.is_some()),
        // These are false until actual swept collision and rig availability are verified.
        prone_space:false, rise_space:false, prone_animation:false, lean_animation:false,
    };
    if !native.context.live || native.context.swimming || native.context.locked {
        native.controller.reset();
    }
    native.controller.sync_native(intent.as_deref().is_some_and(|i|i.sneak)||c.sneak);
}
