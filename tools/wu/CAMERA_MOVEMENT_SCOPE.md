# Wasteland Unfiltered – 01 Camera & Movement
Status: agreed package scope; implementation pending. One integrated Windows build and one MO2 distribution after implementation and preflight checks. No per-feature release builds.
Baseline: Bodycam v0.2 (commit 1fa116dbae88843bb349fad6e44c0419f412626e), user-confirmed working. Preserve the existing branch and artifact. Use wu-dev for subsequent development; main remains untouched.

## Scope
| ID | Feature | Acceptance requirement |
| --- | --- | --- |
| 01–03 | Bodycam, Directional Shooting, current Free Aim behavior | Preserve accepted v0.2 feel and behavior; do not introduce a second independent free-aim system. |
| 04–07 | Auto FOV, ADS, scope, third-person, sprint camera | Preserve current behavior; no new third-person or scope overhaul. |
| 08–09 | AP and exhaustion | Keep native AP; no separate stamina or exhaustion mechanic/camera. |
| 10 | Crouch | Extend native crouch with configurable stability, accuracy, recoil and noise modifiers; do not replace functional animations. |
| 11 | Prone | Actual stance, camera/weapon/body pose, collision clearance and locomotion, transitions, highest stance stability; prevent standing inside geometry. |
| 12 | Lean | Left/right controls, physical pose and view, collision and existing Bodycam integration; no camera-only fake. |
| 13 | Vault | Supported obstacles, clearance checks, animation, safe state transitions and matching camera motion. |
| 14 | Climb | Supported ledges, safe landing and clearance, animation and matching camera motion. Ladders not yet required. |
| 15–18 | Jump, fall, swim, collision, freelook | Preserve native jump/fall and swimming if present; verify swimming. No separate freelook. Camera collision fixes only for observed problems. Vehicles/driving deferred. |
| 19 | Power Armor movement | Mechanized sounds, model-specific motion/inertia, servo assistance and Bodycam profile. Avoid changing core armor mechanics prematurely. |
| 20 | Equipment weight | Preserve prior Realistic Movement principle: weight affects mobility and sprint/AP consumption. Exact old weight thresholds not recovered; no invented final numbers. |
| 21 | Injury movement | Use existing limb state where available; leg injuries affect mobility. Future Health & Medical integration through a shared interface. |
| 22 | Preset manager | Save/load/rename/overwrite/delete/export/import custom profiles, immutable default v0.2, persist independently of MO2 read-only files. |
| 23 | WU settings | Dedicated category in native NVF Features; each feature independently configurable, persistence, restore defaults; keep external config. |

## Technical constraints
- Singleplayer first; no COOP-specific work. VATS redesign deferred to Combat & Weapons (Bullet Time); no mandatory VATS test.
- Shared movement state and one camera composition path; preserve v0.2 behavior when new features disabled.
- Use native AP and stance/movement systems where available. Never introduce duplicate stamina or exhaustion.
- Animations and assets for prone/vault/climb not yet verified. Do not mark visual integration complete without appropriate, legally usable animations and in-game validation. No fake camera-only substitutes for full movement.
- Keep existing Bodycam v0.2 INI defaults (yaw 12, pitch 5, roll 4, follow/return 100, ADS enter/exit 320/400 ms).
- Configurable modifiers: numerical balance not finalized. Exact equipment-weight historical table not recovered.
- Implementation preflight: source integration, format/lint and targeted tests, config compatibility, state transitions, asset checks. Run one full release workflow after combined scope is ready, cache on persistent branch. Build fixes may still require reruns.
- Package engine executable, MO2 module and setup/test instructions. Keep validated v0.2 separately.
- Runtime verification: vanilla regression, every new feature independently and combined, ADS/sprint/hipfire, collisions, animations, save/load, AP, Power Armor, injuries, presets, native menu, FPS, disable/re-enable.
