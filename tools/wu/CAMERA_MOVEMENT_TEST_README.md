# Wasteland Unfiltered — Packages 01 and 02 combined Windows test candidate

Not a stable release. Singleplayer first. Keep the known-good Bodycam v0.2 executable and MO2 module as a fallback; back up saves and use a separate test profile. The executable is built from the commit in SOURCE_COMMIT.txt.

## Setup
1. Extract the artifact. Use the same working NVForever installation as the prior v0.2 test. Back up its executable, then use engine/nvforever.exe in the test copy.
2. Install WU-Camera-Movement-MO2.zip in the test MO2 profile, replacing the older WU Bodycam config module in that profile only.
3. For prone and vault, keep your previously staged WU Movement Assets module enabled in MO2. To set up a new module, extract your original Enhanced Movement and Mantle archives into separate folders and stage their compatible KF files using Python 3.9+.

    python Support/stage_movement_assets.py --source "C:\WU\Enhanced Movement" --source "C:\WU\Mantle" --output "C:\MO2\mods\WU Movement Assets"

   Substitute your actual directories. The output must not already exist. Enable WU Movement Assets in MO2. Do not enable the original NVSE DLLs, scripts or globally overriding animation folders for this test. No third-party KF bytes are distributed in this artifact.

4. In the native WU features section enable the experimental movement features individually. Defaults retain the accepted v0.2 camera settings. Use C for prone, hold Q/E for lean, and use Num8 for first-person holstered vaulting. Lean and prone are rebindable under Controls › Movement. C waits for the weapon to be holstered before entering prone. Activate defaults to F, Auto Move to X, and middle mouse toggles the view. Review bindings when testing with an existing INI.

5. To test combat, set the requested WU environment variables before launching NVForever or MO2. The table formats and switches are in `Support/COMBAT_WEAPONS_SCOPE.md`. Use the approved tables for the test profile's load order. Each combat feature is experimental and opts in separately. The package does not supply final ammo, health or specialization tables.

## In-game acceptance checklist
- Compare standing hipfire, free aim, recoil, ADS, scope, sprint, third person and default Bodycam behavior against v0.2 with experimental features off.
- Enable crouch tuning and verify stability and movement noise.
- Enable prone: entry/exit, crawl, ceiling blocking rise, camera and body, then draw/fire/reload/ADS with compatible weapons. Unsupported clips must fail closed. Verify safe exits, save/load, collisions and no stuck controls.
- Lean on both sides while stationary and slow-moving, including ADS; verify wall blocking and muzzle/view alignment.
- Vault in first person with holstered weapon: low supported obstacles; higher ledges must be refused, blocked landings, cancellation, animations, normal jump/fall/swim preserved.
- Check equipment weight effects and native AP, leg injuries, Power Armor generic and per-suit profiles, preset management, reset/persistence, FPS and combined behavior.
- Record logs and specific repro steps for failures.
- Verify identical ammo in different guns, ammo changes and NPC fire, armor that stops shots, projectile passage across NPCs and solid cover, frag/dynamite cover and distance, protected and scripted health, and Focus cancellation without target selection or AP cost.

## Known limits
The KF files must be staged locally. Weapon support is capability-gated per weapon and pose; true ADS needs valid sights and clearance. Not all weapons or scope models are supported. Climbing is removed; the low mantle clip is retained for Vault only. Traversal remains first-person holstered. Advanced sprint traversal is not enabled. Exact historical balance values could not be recovered; movement values are configurable provisional tuning. Automated checks do not prove animation appearance, in-game behavior or save compatibility. Do not treat this candidate as accepted until playtested.
