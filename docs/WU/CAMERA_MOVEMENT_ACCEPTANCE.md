# WU Package 01 — Camera & Movement acceptance

> **Scope update — 2026-12-20:** Bodycam is reported complete by the owner; preserve it and accepted recoil, verify regressions. Prone and leaning are to be removed from the playable build. Vault and other advanced movement work are deferred, not acceptance gates.
> [First playable roadmap](FIRST_PLAYABLE_ROADMAP.md) is authoritative for the next release. The material below is retained as historical design and implementation evidence; superseded gates are not active requirements.

This is a release gate for the native NVForever fork, not a declaration that the package is finished.

## Baseline and constraints
- Work on `wu-dev`. Preserve the accepted recoil system and Bodycam baseline.
- Existing native sprint, ADS, swim, jump and scripted camera behavior must not regress.
- The package is delivered as one combined Windows test build, not separate releases for each feature.
- No third-party KF files, NVSE scripts or DLLs are redistributed without permission. Asset availability and rig compatibility must be established before enabling an animation-dependent action.
- Provisional weights, Power Armor factors and crouch modifiers are not final balance decisions.

## Implementation and verification gate
- [x] Identify original integrated check failure (private `player::Status` in the scheduling signature).
- [x] Commit visibility fix (`1ff627d`) and expand CI path triggers (`146c810`).
- [ ] Integrated Windows cargo check passes on the full package source.
- [ ] Verify first-person and third-person lean composition, including weapon muzzle, cancellation, wall/door clearance and input conflicts. Current implementation is stationary hip-fire only and opt-in.
- [ ] Verify available prone clips in both rigs; route idle, transitions, movement, weapon pose, ADS and reload appropriately. Safe lower/rise must use actual clearance and collision; a short upright capsule alone is insufficient.
- [ ] Implement native vault/climb detection, path sweep, landing validation and synchronized pose playback. Preserve normal jump when traversal is refused. No teleport fallback.
- [ ] Validate crouch stability, leg injury handling, equipment/load movement, noise and Power Armor behavior. Resolve remaining original equipment-weight rules before final balance.
- [ ] Validate Bodycam settings and preset roundtrip, restore-default and restart persistence.
- [ ] Verify input suppression and cancellation in menu, furniture, swimming, airborne, travel, free camera and script-locked states; verify save/load.
- [ ] Run source preflight and integrated Windows check after final code changes.
- [ ] Create one combined test build only after all implementation gates are satisfied.
- [ ] User validates the combined package in game before marking it complete.

## Recovery
See `tools/wu/CAMERA_MOVEMENT_PROGRESS.md` and `tools/wu/WU_STANCE_INTEGRATION.md` for the earlier technical history. The five original mod archives remain separate dependencies/reference material. As of the recovery session the file library lists the archives, but raw-byte retrieval is unavailable. The current native source and diagnostic catalogue are preserved in Git. Do not mark pose playback, prone, vault or climb complete based on standalone controller tests.

## Batch-only delivery
Movement-noise source and conservative actor-aware lean clearance have been added to the combined source. They are not yet runtime-validated. Do not cut separate release binaries for these individual changes. A successful old check is not evidence that the final combined revision compiles.

Original recovered package scope: [CAMERA_MOVEMENT_SCOPE.md](../../tools/wu/CAMERA_MOVEMENT_SCOPE.md). Native AP, current ADS/sprint/swim/free-aim behavior and immutable Bodycam v0.2 are mandatory. Named presets with import/export are now source-integrated, but not yet validated. No release build until the entire original package's acceptance gates are met.

Local animation staging is available in `tools/wu/stage_movement_assets.py` (input: extracted source mod directories; output: new local MO2 mod directory outside Git). This does not replace KF decoding/rig validation. The integrated check is explicitly gated by `tools/wu/PACKAGE_READY` or manual dispatch; do not create the marker for partial work. No per-feature release builds.

A limited experimental first-person, weapon-holstered low mantle/climb source path has been added. Do not mark full traversal done: third-person body motion, sprint, thin-obstacle traversal, control and actual runtime checks remain outstanding. Prone samples lack Camera1st. No ready marker or release build created.

Prone native horizontal collider primitive and a blocked-rise regression test are now in the source patch. The primitive is deliberately not yet activated by player input, and the physics test has not run. Preflight anchor checks cannot validate the native Rust integration. Remaining scope is unchanged.

Third-person holstered prone prototype has now been wired to the native collision API and actual staged crawl animation loops. Do not mark the full acceptance gate complete: first-person weapon/ADS poses, bespoke transitions, scripted/travel edge cases and integrated compile/gameplay tests remain outstanding.

Both-view holstered prone now uses the real full-body animated head as the first-person eye rather than a synthetic camera offset. The six previously missing settings have been added to the WU feature section. Native Power Armor already supplies its mechanized footstep records; do not duplicate them. These source changes still need integrated and gameplay verification, and armed prone/ADS, per-model PA motion and advanced traversal remain open.

Low vault over a short obstacle with a separate landing footprint has now been added in source; original mantle-on-top remains fallback. Source-only test does not validate traversal collision or animation alignment in game. First-person holstered constraints remain.

An experimental armed prone path is now source-wired for actual supported pistol/rifle KF sets, native ClipInfo timing, and real full-body muzzle/ADS. This is intentionally capability-gated per weapon, and not a claim that every FNV or mod weapon, round reload, scope or transition is valid. The prior fbf71fa integrated Windows type-check and blocked-rise test passed; this new revision still needs its own native check. Do not release until the current revision is verified.

Prone-specific stability and a short settling guard, walking/ADS lean, and movement defaults restore have been source-integrated. Numerical factors are provisional. All runtime gates remain, particularly actual view/muzzle alignment, exact equipment balance, and advanced third-person/sprint traversal. No release produced.

Power Armor now has user-configurable, independently persisted per-suit motion/AP/inertia/Bodycam profiles in source. Exact historical balance remains unknown; use provisional generic defaults and explicit suit overrides. Third-person traversal asset limitation remains (uploaded mantle/climb clips have Camera1st/hands/pelvis but no head or foot track names; cannot claim whole-body third-person playback from them).

## Next revision — keyboard bindings (user request, 2026-12-09)
- User requests Q/E leaning instead of Num4/Num6. Hold to lean, release to return. Add independently rebindable native control rows and context/conflict handling; preserve the existing tested artifact. Native Q currently Auto Move, E Activate, and both are also context-specific Pip-Boy Glance keys. Do not silently overwrite an existing custom binding; preserve glance contexts.
- User approved (2026-12-09): C toggle prone/rise (unbound in baseline native controls), F Activate, X Auto Move, middle mouse retains Toggle POV; Ctrl remains crouch and Space jump. These are the agreed defaults for the next revision, with native rebinding and custom binding conflict handling. Account for keyboard layout and custom bindings. Keep the current numeric keys until the replacement controls are implemented and tested.
- Batch these changes with the next requested test/fix revision. Documentation only; do not trigger a new Windows build for this request.

## Test feedback — lean drops on movement (2026-12-10)
- User reports that leaning only works when completely stationary in the combined a70352e test artifact. The native admission gate required walk/crouch or nearly zero movement input, so normal running/strafe could cancel it. Removed this gait restriction in source: ordinary walking, running, strafe, backpedal, diagonal movement and crouch movement remain eligible, including ADS. Dedicated sprint/jump, existing context restrictions and collision limits remain. No change to recoil or firing gate.
- Regression: hold each lean through starting/stopping, W/A/S/D and diagonals, walk/run switch, crouch and ADS in open space; then repeat near walls and obstacles, verify cancellation for sprint/jump. Actual collision or other view gates may still reject a lean; runtime test required. Include with next batch, not a separate Windows build.
- User also reports Num2 prone does not activate even enabled. Missing locally staged KFs are a likely cause, not confirmed; inspect local assets and native logs before diagnosing further.

## Actual Prone runtime failure — installed assets confirmed (2026-12-10)
- User staged 322 KF files. Runtime log confirms WU Bodycam installed/enabled/directional; WU lean and prone switches enabled; idle clip decoded 54/54 tracks matched, four crawl direction clips decoded 25/25 tracks each, and a holster event. Original five holstered KF files also contain the six expected bone-name strings on inspection. No successful prone collider admission appears in the log. This proves asset staging and native decode for these candidates, not that the full pose/admission gate or collision check passed. Do not blame missing assets or ask the user to reinstall them.
- Added per-key-edge admission diagnostics including raw pose mask, context, actual holster, control/armor/ground state and key conflicts; explicit physics refusal message. No gameplay gate weakened. Exact failing predicate is not yet established. Next combined build should include these logs and approved keyboard changes. User has requested removal of Climbing while retaining low Vaulting; the current artifact still contains Climbing until source removal is implemented.

## Scope amendment and combined revision
- User confirms Camera & Movement fixes plus Combat & Weapons in one test build. Climbing cancelled; low Vault remains. High-ledge action and associated clip selection removed in this revision. Existing staged assets can stay installed. Old references above are historical; no requirement to finish climbing. Do not trigger PACKAGE_TEST_REQUEST until the accumulated revision is ready.
