# Camera & Movement development status
First source integration (not release):
- Native Wasteland Unfiltered category; live Bodycam toggle/directional and seven sliders, using native settings persistence. Vertical slider capped at 5 degrees per user.
- Optional grounded crouch actor-spread and view-recoil modifiers for player. Working defaults 0.75/0.8, not final balance. Does not replace weapon minimum spread. Noise and full pose stability remain pending.
- Reuse native crippled-leg speed/jump penalties with WU toggle. Visual limp native, no custom medical integration yet.
- Experimental optional carried-load ratio affecting ground pace and sprint AP cost; OFF by default pending recovered original equipment weight rules. Illustrative maximum 30% slowdown and 50% extra AP. This measures inventory load relative to capacity, not specifically worn gear; must be reconciled before finalizing.
- No changes to native ADS, sprint camera, jump, swim, VATS, or core accepted Bodycam motion.
- Preflight only (source anchors and pure math / Bodycam standalone tests), not full Windows compile. Native settings menu and ECS integrations remain uncompiled and untested in game.
Still pending: actual prone, lean, vault, climb + lawful animation assets and collision/transition integration, Power Armor profile, noise and full stance stability, custom preset manager, final equipment rules and full test/build/package.

## Stance/traversal foundation
- Added pure state controller with native stance synchronization, prone requests and safe rise, animation/context gating, traversal classification, cancellation and collision-limited lean shares. Tested separately; not yet wired to actual player physics/rig/input.
- Added local animation inventory helper, source/permission notes and adapter requirements. No external assets bundled. See WU_STANCE_INTEGRATION.md.

## Native observation, armor profile, preset slots
- Added read-only native stance bridge after physics: reads grounded/swimming, collider height, native crouch, control locks, travel, furniture, noclip and power armor. No live new movement requests yet; asset/clearance gates intentionally false.
- Optional shared Power Armor profile detects worn torso suit via native flag + upper-body slot, applies adjustable ground pace, sprint AP and Bodycam follow factors. Off by default; generic working numbers 90/80/80 percent, no per-model profiles, new servo audio or animation yet.
- Native Bodycam preset manager with three numbered snapshots, load/save/delete/restore default, single-line native INI serialization; no custom names or export/import yet. Does not write MO2 assets. Native settings integration not compiled.
- Standalone preset roundtrip and invalid data tests added to preflight. Full engine compile and runtime verification still pending.

## User-provided asset inspection (2026-12-09)
All five archives opened locally. Enhanced Movement 1.43: 1028 KF, including 279 EM_Prone, 8 EM_Prone_Move, 8 EM_Prone_Move360 and 24 EM_Prone_Move360Weap. All four prone sets are under _male; no separately named first-person prone set was found. Example prone idle has named pelvis, feet, head and hand targets, not Camera1st; full first-person compatibility is unverified.
Mantle 1.0.1: three SpecialIdle_ClimbUp.kf files (Base, Low Obstacle, Sprint), each Gamebryo 20.2.0.7 with Camera1st and arm target names. Climbing ESPless 1.1.0: one SpecialIdle_ClimbUp.kf with Camera1st and arm target names. B42 True Leaning 0.20b: only scripts/config, no KF; uses procedural node transforms, not a dedicated animation. Mantle INI: no KF.
New explicit path catalogue and one-time diagnostic in drive_body decode 14 selected candidates via ActorCtx.clip and report duration and skeleton track matches for first/third rig. This is diagnostic only; not pose playback, no asset gates enabled. The native integration is not yet compiled. No external KF, original scripts, ESP, or audio copied to GitHub. User-installed asset-only dependencies and permission review remain required.

## Experimental live leaning and integrated check
- Added opt-in stationary hip-fire leaning (Num 4/6, rejected if already assigned to a native game control), conditional on Bodycam/Directional Shooting, normal first-person gameplay, not swimming, sprinting, aiming or in power armor.
- Native bridge now observes after physics step before body pose. Uses conservative swept spheres for upper-body/eye/forward arm clearance; no actor collision checks or new articulated character collider. Applies common tilt to first/third rig and view; native weapon muzzle derives from posed rig. No camera-only fallback. Whole rig tilts around its root; dedicated upper-body IK and exact animated collision are not implemented. Default off; 12 degrees provisional.
- Added first integrated Windows cargo check workflow (not a release build, no EXE/artifact). Prior standalone checks do not establish native integration compiles. Prone, vault and climb remain unavailable pending actual physics and clip playback.

## Combined package continuation
- Added optional native movement noise tuning, with separate crouch and eased sprint factors. The exact same player-specific settings are used by AI detection and the sneak gauge; gunshot/action terms, other actors, and sound-cover rules are preserved. Off by default; 65% crouch and 140% sprint are provisional and configurable. Pure math tests added. Native compile and gameplay verification pending.
- Lean clearance now includes other characters' solid capsules (detailed actor hit volumes excluded), and fails closed if the sample volume starts overlapped. This remains a conservative stationary lean, not full animated body collision. Needs in-game verification.
- No separate release build for these changes. Prone, vault and climbing still require actual rig playback, swept motion and safe transitions; keep those actions unavailable until they are integrated.

## Named preset continuation
- Added WU2 native INI schema with WU1 migration, named custom slots, overwrite/delete/load/restore default, and validated Windows .wupreset import/export. Rename is an explicit clipboard action (bounded ASCII names), not a new text editor. Existing files are never silently overwritten on export. File dialogs unavailable outside Windows; three slots retained. Core tests include schema migration, rename and invalid import preserving the existing slot. Integrated check and runtime verification remain pending.

## Local asset staging and grouped build policy
- Added `stage_movement_assets.py` and tests to stage user-local KF files only, from extracted mod directories, in a private meshes/wu/movement namespace outside Git. Conflicting copies are rejected; original mods and the repository are not overwritten. Diagnostics prefer staged paths; the earlier paths remain a diagnostic fallback. No third-party assets are in this commit. This does not yet enable pose playback or actual traversal.
- The expensive integrated Windows check now runs manually or on changes to the explicit PACKAGE_READY marker. Ordinary development uses lightweight preflight; do not create or change the marker until all package implementation gates are satisfied. No release binary was generated.

## First-person native mantle trial
- Six re-uploaded archives inspected. Four mantle/climb clips carry Camera1st and both hand bone names; prone candidates are full third-person body clips and lack Camera1st in inspected samples. Original Mantle uses 0.35 player-height boundary for its low clip; WU adopts it as a working value (0.95 maximum rise provisional). No third-party data was committed.
- Added experimental, opt-in first-person holstered low mantle/climb on Num 8. Uses broad fixed support, full native character-shape path casts, per-fixed-step validation, kinematic steps with no teleport fallback, and a single physics-driven actual KF pose for camera and arms. Ordinary Jump is untouched. No thin-obstacle drop-over vault, sprint mantle, third-person body traversal or controller input yet. Unanimated third rig hidden only during action. Missing or incompatible assets refuse admission.
- Source changes have not been integrated-compiled or runtime-tested. Collision, pose and transitions need validation before enabling by default or releasing. Prone remains disabled pending compatible first-person pose and real horizontal collider integration.

## Prone collider foundation and traversal hardening
- Verified actual archive entries for prone idle and forward/back/left/right crawl: each contains head, pelvis, hands and feet names, but no Camera1st. This is a byte/name inspection, not proof of KF decoding or rig binding.
- Added native horizontal capsule shape API (long axis along heading), conservative full transition/turn clearance and restoration of original jump/step/height values. Added a physics regression test for blocked rise beneath a low ceiling. The new API is not yet connected to the active player stance; no gameplay prone toggle is exposed. Native pose adapter, firing/crawl behavior, transition synchronization, travel handling and actual test execution remain required.
- Traversal cancellation also guards scripted placement and knockback; traversal visual camera is not fed back as idle ending aim. No change to recoil. No integrated release build.

- Native prone regression added to the gated integrated Windows check (not the lightweight preflight). The collision probe uses the same world-level intersection API as existing engine overlap queries. Latest standalone preflight for e967e7b succeeded; native physics compile/test is still pending.

## Experimental third-person prone crawl integration
- Added opt-in Num 2 prone for third person, holstered/unarmed movement only, using the native horizontal collider and staged idle + four directional full-body KF clips. All six named critical bones must bind in the actual third-person rig for admission. Actual movement direction selects the clip; native walking/sneak speed is additionally scaled by a configurable 0.45 provisional factor. Native crouch resizing, jump and sprint cannot overwrite the prone collider. Turning uses conservative clearance; blocked rise keeps the actual collider. Combat inputs are suppressed while prone. The lower/rise visual is a provisional blend, not a bespoke transition animation. First-person prone shooting/ADS/reloads, authored transitions, full travel/menu/furniture recovery and native runtime validation are still not complete. Default off. No release build.

- Disable recovery: if the prone switch is turned off under an obstruction, preserve the ability to crawl out using the validated pose until standing clearance returns. A settings toggle must not freeze a player permanently under a ceiling.

## Combined settings and prone camera integration
- Registered the six missing movement rows in the existing dedicated Wasteland Unfiltered NVF Features section, its allowlist, layout expectations and settings reference. New switches remain off by default.
- Experimental holstered prone now admits first person as well as third person, using the head/eye of the actual animated full-body rig in first person, hiding the head and ordinary first-person arms. Native look remains available; Bodycam offsets and lean are suppressed in prone. No fabricated Camera1st animation or standing camera offset. Actual view clearance/pose alignment must be tested. Weapon handling in prone remains unavailable pending verified weapon pose and ADS integration.
- Reviewed native armour audio: upstream already plays FSTArmorPowerL/R from the Power Armor flag via anim_sounds.rs and fnv-actor ArmourStep, so no duplicate step playback was added. Existing configurable generic servo/AP/pace/follow tuning remains provisional. Per-model motion calibration is still outstanding. Equipment weight historical thresholds remain unrecovered; existing configurable continuous load tuning is retained, not a final balance decision.

- Requested one combined native Windows check after the successful d4a8b2c preflight. CHECK_REQUEST is distinct from PACKAGE_READY; the check does not authorize or produce a release. It covers the accumulated physics, pose, controls, presets, detection and settings edits. Remaining design/animation/runtime gates are open.

- Integrated check 48357443095 stopped before engine type-check: fnv-phys belongs to the root workspace rather than the engine workspace. Fixed the workflow to run physics regression separately from Windows cargo check, so a failed physics test no longer skips the engine check. No release produced.

- Fixed native physics E0597 from the root workspace check: bind the result of the shape intersection to a local boolean so the iterator drops before its filter. Also exclude native keyframed references (e.g. moving doors, represented as fixed bodies upstream) from traversal supports. Both need regression verification.

- Added optional mass-sensitive Power Armor acceleration/braking response through the existing native movement inertia spring, not a second spring. The actual equipped suit's game weight is read with the existing Power Armor flag/slot detection. Maximum additional inertia time is configurable; default 50% at 100 weight units (provisional), no effect with the armor feature disabled. Native armor footsteps retained. No claim that distinct per-model profiles or final balance are validated. Requested a combined non-release check after the compiler fix.

## Low-obstacle vault extension
- Added a measured crest independent of landing height to the shared traversal route, with pure regression tests for same-level landing. The native planner now first searches a bounded set of landing footprints on the far side of low obstacles; validates fixed support, full capsule sweeps on all three segments, rejects steep/narrow/large-drop landings, and falls back to existing mantle-on-top behavior. The low mantle KF remains the provisional visual clip. No direct teleport. The native physics regression at fbf71fa succeeded, but this new planner has not yet been integrated-compiled or played. No release.

## Native armed prone clip selection
- Added strict native third-rig prone clip resolution by existing ClipKey roles (idle/move/aim/attack/reload/equip/turn), clearing posture caches on collider transitions. No standing/crouch body-action fallback. Weapon actions use the existing ClipInfo timings/text keys and native animation layering instead of competing with the previous high-priority full-body overlay. Compatible pistol/rifle prefixes 1hp/2hr/2ha only; actual equipped weapon requires both hip/aim attack clips, equip/unequip keys, aim variants, four directional clips, its reload/open/jam clips where applicable and a real muzzle before controls enable firing. Entry and exit are holstered; exit requests finish holstering before the collider changes. In first person the visible full-body rig supplies eye, muzzle and weapon. A real sight node may supply first-person ADS eye/rotation only with a bounded clear sweep; otherwise native zoom remains, not false true-sight alignment. Native scope lens is not asserted in prone. New code remains opt-in and requires integrated compile, pose/timing/collision tests, and game validation; unsupported weapons remain holstered.

## Combined stance tuning, expanded lean and defaults
- Added independent prone spread/recoil sliders applied only to actual grounded horizontal collider, after existing crouch factors; provisional 70%/75%. Preserved all non-prone recoil behavior. Brief 0.25s entry settle suppresses movement and combat while native pose changes; safe rise remains full-envelope gated. Native full-body pose is maintained for actual prone collider.
- Lean now accepts stationary or walking/crouched movement and aiming, with lateral collision probes at current and short predicted feet, extra lower-body sample, inverse rolled rig direction for native true sights, and view roll about the actual pitched forward axis. Lean-only muzzle/casing use the posed rig root. No claim of tested visual alignment; conservative approximation and first-person Bodycam integration remain.
- Added native restore-WU-movement-defaults row using existing per-setting persistence APIs; camera presets are retained. Updated layout allowlist and tests. Latest armed-prone preflight passed. All subsequent changes require combined integrated verification before release.

## Per-suit Power Armor settings
- Added bounded, versioned per-suit profiles persisted in native settings: capture the four generic pace, AP, inertia and camera-follow sliders for the actual worn upper-body powered suit, or remove the override. Key uses its editor ID and plugin-local record number (not high load-order byte). Invalid keys/configs fail closed, profiles are inactive with WU armor off, and generic movement defaults retain saved custom profiles. No hardcoded recovered balance values; ordinary native mechanical footstep records remain. Standalone roundtrip tests added. New integration requires verification.

## Combined test candidate
- Integrated Windows check and native collision regression for aca8bb7 succeeded (run 48361013509); 6089f51 per-suit profiles passed preflight (48361680921).
- A single guarded test artifact workflow checks the exact combined revision, then builds once only if verification and Windows type-check pass. Includes MO2 config, local asset staging helper and acceptance instructions. Stable v0.2 unchanged. No stable release declaration. Third-person full-body traversal, advanced sprint traversal, unsupported weapon poses, provisional balance and in-game acceptance remain limitations.

## Combined candidate feedback: lean gait gate
- Removed the normal-movement rejection from lean admission after the user's report. Ordinary grounded gait no longer resets the lean state solely because movement input is nonzero and walk is false. Existing swept clearance at present and predicted feet, dedicated sprint/jump restrictions and pose composition preserved. Added standalone state regression and updated settings description. Not yet Windows-compiled or game-tested; batch with approved keyboard changes.

## Prone runtime diagnostic revision
- User log confirms correct local asset installation and decode for all five basic prone clips (54/54 idle, 25/25 each crawl). No successful collider entry logged. Added request-edge diagnostic and pose-validation mask; explicit native collider refusal. This is diagnostic instrumentation, not a confirmed gameplay fix. No separate build requested.

## Scope correction — remove Climbing
- Removed high-ledge climbing admission, action variant, clip loading and staging dependency. Only low Vault (maximum 35% of standing collider height, provisional existing boundary) remains, including the low mantle-on-top fallback. Preserved setting key wu-traversal for existing INI compatibility. Regression tests reject high ledges and climb-only assets. Existing local staged files need not be removed; the engine no longer selects them. Source-only change, no release.
