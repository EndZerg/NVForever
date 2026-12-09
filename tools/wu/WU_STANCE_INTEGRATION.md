# WU stance and traversal integration – development notes

## Candidate external assets (not bundled)
- Enhanced Movement (https://www.nexusmods.com/newvegas/mods/85459): animated prone framework and leaning. Original mod uses NVSE/kNVSE; WU needs compatible KF assets, not its DLLs/scripts. Verify permissions, asset names, rig compatibility.
- B42 True Leaning (https://www.nexusmods.com/newvegas/mods/81872): reference for visual leaning. No asset use assumed.
- Mantle (https://www.nexusmods.com/newvegas/mods/99083): climbing reference. Original scripts and dependencies not assumed compatible.
- Climbing ESPless (https://www.nexusmods.com/newvegas/mods/92898): possible first-person climb animation source, attribution/rights require verification.
- Psychor Beta Animations (https://www.nexusmods.com/newvegas/mods/84263): third-person prone/climb animations; explicit author permission required before using assets. Do not copy into repository or distributed package without permission.

No third-party animations were downloaded, copied, or redistributed. Local archive listing helper: python tools/wu/inspect_movement_assets.py PATH. Listing only; it does not prove animation compatibility. User can provide archives or an extracted inventory for inspection. Keep original downloads separate in MO2; a compatibility patch may reference user-installed assets where permission allows.

## Native bridge work required
- Existing player_body.rs resolves clips with ClipKey and fnv_actor::player_clips::Stance; existing stand/sneak/swim pose paths remain untouched. New stance needs explicit clip routing, including movement, transitions, idle, aim, attack, reload, and weapon-dependent cases. Use both first and third rig where available, including head, hands and muzzle transforms.
- player.rs sync_sneak_heights uses world.set_character_height and refuses growth when blocked. A short upright capsule alone does not represent a prone body. Need horizontal footprint/swept clearance in addition to height, and safe rise handling.
- phys.rs ray excludes player capsule; single ray is not a swept shape check. Traversal adapter must verify static/support surface, full path clearance and safe landing, and drive native collision-tested movement. No direct teleport fallback.
- Input gate must respect modal state, script locks, furniture, death, travel, swimming, airborne, and animation ownership. Reuse existing jump if traversal request refused. Never suppress ordinary jump without a valid action.
- Lean needs matched rig/camera/muzzle transformation, with collision-tested side clearance and existing Bodycam composition. Do not rotate camera alone.
- Controller is a standalone tested logical core, copied into nvf-play source on apply. No live input, pose, collision, or movement adapter wired yet; all four features remain unavailable in game.
- Thresholds in tests are artificial test fixtures, not accepted gameplay values. No new release build until integration and assets complete.

## User-provided asset inspection (2026-12-09)
All five archives opened locally. Enhanced Movement 1.43: 1028 KF, including 279 EM_Prone, 8 EM_Prone_Move, 8 EM_Prone_Move360 and 24 EM_Prone_Move360Weap. All four prone sets are under _male; no separately named first-person prone set was found. Example prone idle has named pelvis, feet, head and hand targets, not Camera1st; full first-person compatibility is unverified.
Mantle 1.0.1: three SpecialIdle_ClimbUp.kf files (Base, Low Obstacle, Sprint), each Gamebryo 20.2.0.7 with Camera1st and arm target names. Climbing ESPless 1.1.0: one SpecialIdle_ClimbUp.kf with Camera1st and arm target names. B42 True Leaning 0.20b: only scripts/config, no KF; uses procedural node transforms, not a dedicated animation. Mantle INI: no KF.
New explicit path catalogue and one-time diagnostic in drive_body decode 14 selected candidates via ActorCtx.clip and report duration and skeleton track matches for first/third rig. This is diagnostic only; not pose playback, no asset gates enabled. The native integration is not yet compiled. No external KF, original scripts, ESP, or audio copied to GitHub. User-installed asset-only dependencies and permission review remain required.
