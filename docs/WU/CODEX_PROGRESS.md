# Wasteland Unfiltered development progress

## 2026-12-10 · ammunition launch

- Started from `wu-dev` at `3b857483009ee65de1d110366c5add20b51f823c`. [GitHub Actions run 48515213722](https://github.com/EndZerg/NVForever/actions/runs/48515213722) passed ammunition, health, difficulty and combined Windows cargo checks at `e0bd1528bcf5de71ea7628712c398184c00a7480`.
- Both native launch paths now carry the actual AMMO identity and a damage snapshot through flight and deferred impact. Regular Guns and Big Guns use the opt-in table. Explicit energy and explosive categories retain their native rules. If the policy is active but an eligible shot has no usable profile, it logs why and deals zero direct damage. The projectile reference exposes the actual AMMO and starting damage to scripts. An explicit script edit still applies through WU armor.
- Baseline `cargo test --locked -p fnv-combat -p fnv-game --lib` passed 809 tests with one ignored. After the change, `cargo test --locked -p fnv-combat --lib wu_ammo` passed five and `cargo test --locked -p fnv-game --lib projectile` passed two. The new engine launch regression and combined engine check are pending.
- The exact ammunition and health tables, final Focus tuning, and the gameplay checks against local animation assets remain open. No Windows artifact has been built for this revision.
- Ammunition checkpoint: `bddf2a038`. The current branch check also includes the engine launch regression; it has been added to the engine test sources.

## 2026-12-10 · movement controls and prone admission

- Added native rebindable Q/E lean and C prone/rise rows. New profiles use F Activate, X Auto Move and middle mouse Toggle View. Older profiles migrate the original stock trio only when the replacement keys are free. Custom bindings take precedence over a conflicting WU action. Pip-Boy Glance keeps its independent Q/E controls.
- An admissible prone request can wait for the real holster animation. Context changes and a second press cancel pending entry. The existing real collider and animation readiness checks still gate entry. The precise cause of the earlier in-game refusal remains unconfirmed.
- Source preflight applied the existing integration to a clean exported branch. Eight stance tests, six movement math tests, two local staging tests, and the native test for blocked rise passed. The combined Linux engine and control test checks are in progress. Still pending are live view/body/muzzle alignment, crouch and vault regressions, and save/load, control-lock and collision validation with the player's assets.
- Movement checkpoint: `18929dec7`.

## 2026-12-10 · frag and dynamite cover

- Added the opt-in `WU_BLAST_COVER=1` rule for those two base-game weapons. Actor blast damage uses 150 nominal HP, zero at the configured radius, and scales by exposed body points. Covered actors are excluded before the native damage event. Other explosion categories and damage to destructible objects follow their original paths.
- `cargo test --locked -p fnv-combat -p nvf-settings-layout` passed 184 tests, including open, partial, fully blocked, radius edge and legacy ignore-LOS shots in a deterministic scene. Engine record-selection tests and the combined type check are pending.
- Next, integrate a provisional manual Focus mode through native time-scale ownership. The projectile penetration loop, complete health and ammo record reconciliation, combined Windows build, and playtest are still open.
- Blast checkpoint: `0c9820286`.

## 2026-12-10 · manual Focus

- Added opt-in `WU_FOCUS` with explicit world scale, active duration, and recovery duration. The VATS binding toggles a session Focus meter outside the targeting and AP-spending paths. Uses the native VATS time-scale hook and cancels on blocked input, pause, death or travel.
- Two standalone Focus state tests passed. The combined Linux `cargo check --locked -p nvforever` passed with Focus integrated. The native test-target check exposed a missing combat fixture field and old activation helper references. Those corrections are being verified separately.
- Remaining Focus verification includes native binding behavior and in-game operation. Exact costs, gameplay tuning and HUD acceptance remain open.
- Focus checkpoint: `7173237e0`.

## 2026-12-10 · projectile passes, health identity and injury data

- Missile continuation goes through the native hit result and armor calculation. Synthetic tests cover repeated hit volumes for one NPC, the three-pass cap, a wall stop, range and separate explosive handling.
- Resolved health mappings against unique typed records in the current world, using the live player/NPC race and the concrete actor rather than the Stats template's identity. The player health regression verifies no automatic level growth, restoration of applied damage, and a protected child race. The shared hit result now records actual injury data for future medical work.
- Tightened ammunition admission to known ballistic launch chains and their alternates. Native ordinary NPC fire requires carried compatible ammo. Script-requested shots still use their launch rules. No balance table was supplied. The projectile, health, damage and injury tests have passed in the root crates. The latest engine check and test-target compilation passed for the preceding penetration revision. Native execution and validation of the latest coverage and injury changes are in progress.
- Corrected activation helper references and initialized the optional ammunition policy in the old bullet-sound fixture. The Windows workflow now includes the new targeted engine regressions. It has not executed for the local commits.
- Cloud configuration draft saved with the tested Rust and Linux dependency installation script and WU startup instructions. Publication is pending review in environment settings.
- Combat checkpoint: `5d58756c7`.

## 2026-12-10 · movement admission regressions

- A prone request times out if the native holster never finishes. Added integrated ECS fixtures for pending entry, cancellation by a script lock, a stalled holster, and lean while moving with the Pip-Boy Glance input mode taking priority.
- The fixtures supply pose readiness directly. Actual KF compatibility, visible shoulder and muzzle alignment, and live Vault remain playtest gates.
- Movement checkpoint: `d3eacde17`.

## 2026-12-10 · launch refusal and validation

- Both launch paths refuse a projectile whose live WU classification or ammo profile cannot be resolved. This also keeps an unresolved projectile from reaching native on-impact effects.
- At the preceding engine revision, 20 native WU tests executed and passed. At the latest root combat revision, 810 unit tests passed with one ignored, 65 combat-rule tests passed, and five settings-layout tests passed. The source integration and 30 standalone WU checks also passed. The final integrated Linux check includes the latest launch refusal and movement fixtures.
- Launch-refusal checkpoint: `4df5cc015`. Linux `cargo check --locked -p nvforever` passed again at this revision.
- Workflow checkpoint: `4587680de`. The branch's 10 workflows pass the action-pin and permissions check, and all 14 release-tool tests passed.

## 2026-12-10 · handling specialization

- Added optional exact actor/weapon pairs that scale only native spread. Player shots and the player crosshair share the same calculation, and the NPC firing loop uses the same profile. No progression, rewards or numerical defaults are assigned. The canonical native ammo implementation is now the sole implementation in the combined engine build.
- Targeted `cargo test --locked -p fnv-game --lib wu_` passed four tests. Combined engine verification for this checkpoint is pending.
- Specialization checkpoint: `70de582ab`. The updated root suites passed 811 unit tests and 184 synthetic integration tests. One test was ignored in each run.

## 2026-12-10 · combined Windows package workflow

- The gated workflow now checks movement, ammo, health, projectile passage, cover and native WU engine regressions before the Windows release build. It stages a single Packages 01+02 test artifact with the executable, config, setup notes and source SHA. The trigger file has not changed and no package was generated.
- The checkout has no licensed Fallout: New Vegas Data or locally staged animation inputs. Required in-game acceptance remains open. Approved production AMMO and actor/race mappings and final tuning are also outstanding. The advanced AI and companion work remains gated on a validated package as specified in `AGENTS.md`.
- Package workflow checkpoint: `f8246a933`. The expanded Linux run at `4df5cc015` passed 24 WU tests, 24 bindings tests and 28 control tests. It exposed one container fixture that used the gameplay Activate key to close a menu. The fixture now checks F for opening and the existing E menu shortcut for closing. Revalidation is in progress.

## Linux verification of the combined source

- At `4b6e75a32`, the clean source export accepted the movement/Bodycam integration once and `cargo check --locked -p nvforever` passed. The native `nvf-play` binary passed 25 WU, 24 binding, 28 control, 48 activation, 56 VATS, 15 aim-assist, 14 settings-view, 21 Pip-Boy Glance, and two bullet-sound tests. These filters overlap.
- At `57f1fb3f3`, the full `nvf-play` rerun passed 3,247 tests with five ignored. The initial run found a lockpick help fixture that still expected F for Toggle POV. The corrected test passes with the middle mouse button. The parent VATS fixture now drives the configured Activate key.
- `cargo build --locked -p fnvtool` produced version 0.9.2. The CLI's `esm inventory` command returned the expected schema and no errors for an authored ESM fixture.
- The pushed `57f1fb3f3` revision passed the [movement preflight](https://github.com/EndZerg/NVForever/actions/runs/48587108097), the Linux combat job and the combined Windows `cargo check --release --locked -p nvforever` step. Native Windows tests started in the [combat integration check](https://github.com/EndZerg/NVForever/actions/runs/48587107942).
- Compiling the parent application's tests found two rig fixtures that did not initialize WU prone state and an animation test that still called the unpatched pose signature. The movement overlay now updates those fixtures and removes the unused prone parameter. Source preflight applied to a fresh export. `cargo test --locked -p nvforever --lib actual_parent_vats_off_physical_queue_accept_and_controller_trigger_south_remain_baseline` compiled the corrected application test target, and the VATS test passed for keyboard and controller. The player body tests and full application suite are running on the same binary.
- The Windows package workflow remains gated. In-game verification still needs the licensed Data directory and staged compatible KF assets.

## Native input readiness

- The application camera suite exposed a missing-input panic when registering the movement bridge in a camera-only scene. The bridge now resets its stance controller when native input is unavailable, as it does when the player or physics resources are unavailable. All six `player_body::movement_camera_tests::` tests passed with the correction.
- The broader application debug run reproduced six debug assertions in Bevy's rendering paths used by aerial fog, physical IBL and TAA. These rendering sources are unchanged from the starting branch. Stopped the debug rerun after isolating the assertions and started the documented release-profile test command, `cargo test --release --locked -p nvforever --lib`.

## Combined Windows candidate for gameplay verification

- At `ea22747f8`, all 25 native `nvf-play` WU tests and all 57 parent player-body tests passed on Linux. Movement preflight and the Ubuntu combat job passed on GitHub Actions. The full Linux `cargo test --release --locked -p nvforever --lib` run passed 3,620 tests, with three ignored. It also passed the six rendering cases that hit debug assertions in the earlier run.
- The user will perform gameplay acceptance after receiving the files. Requested one Packages 01+02 Windows test artifact through `tools/wu/PACKAGE_TEST_REQUEST`. The artifact workflow runs the automated gates on its exact source before building and uploading. Game files and third-party animation assets remain local to the player's installation. Production combat tables and balance acceptance are pending.
- Candidate source `d86c7d1c4` passed the package workflow's Linux verification, combined Windows type check and native Windows WU tests. The independent [combat integration check](https://github.com/EndZerg/NVForever/actions/runs/48593643874) also passed. The [candidate workflow](https://github.com/EndZerg/NVForever/actions/runs/48593643864) completed the Windows release-profile executable build and uploaded one [Packages 01+02 test archive](https://github.com/EndZerg/NVForever/actions/runs/48593643864/artifacts/16436431654).
- Downloaded and verified the archive CRC, the Windows x64 executable header, the MO2 configuration, the instructions, and the exact `SOURCE_COMMIT.txt` value. The archive's SHA-256 matches GitHub's published digest `7b3e7d840bef8e2522b962b6ee57cc826b63150a1f8ccf4c5146b377f4f2caf9`.
- Next, the user will validate controls, animation and combat behavior in the test profile using their game and staged movement assets. Production AMMO and actor/race tables and final Focus tuning still require approval.

## 2026-12-20 · first playable scope revision (owner decision)

- Fallout Unfiltered remains the project; prioritize Bodycam (user reports complete), ballistics and HP in a light-overhaul playable build. Preserve accepted recoil. Remove prone and leaning from the playable build rather than completing their prior acceptance gates; safely restore stock controls where applicable. Other broad overhaul systems and non-core experimental mechanics are deferred, not erased.
- Authoritative scope: [FIRST_PLAYABLE_ROADMAP.md](FIRST_PLAYABLE_ROADMAP.md). Updated AGENTS.md and marked the prior camera/combat acceptance documents historical where superseded.
- Prior Windows artifact and test results remain historical evidence only. This entry is a documentation change; no native source, CI gate, production balance table or executable was modified or tested. Next: isolate the core profile, remove prone/leaning exposure/dependencies, regress Bodycam/recoil, complete ballistics/HP, update package gates and build/test the actual candidate.

## 2026-12-20 · concept closure and Codex handoff

- Owner approved 2.11–2.13 (B, B, B) and chapter 3 final integration without objections. All 24 ballistics and health sections are now approved. Working values and test plans are not completed tests.
- Added [CODEX_IMPLEMENTATION.md](CODEX_IMPLEMENTATION.md), updated AGENTS.md and FIRST_PLAYABLE_ROADMAP.md, and closed HEALTH_DESIGN.md. BALLISTICS_DESIGN.md historical design-stage pause is superseded for the subsequent implementation session.
- No native source, config tables, workflow triggers or executable changed in this documentation commit. No new tests/build/gameplay run. Previous Windows artifact remains historical. Next: inventory exact source/CI, P0 core profile and removal of prone/leaning, then P1–P3 as assigned. Remaining profile mappings, working balance, licensed data and actual validation are tracked in the handoff.
