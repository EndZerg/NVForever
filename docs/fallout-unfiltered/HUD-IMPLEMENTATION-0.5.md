# Unfiltered Immersive HUD 0.5.0 candidate

Target release **NVForever 0.10.2 for Windows**, Code Mod API **0.2**. The official release ZIP and both installed executables matched their SHA-256 counterparts. The HUD changes build on the latest HUD commit before this candidate, `100538c88`, on branch `modpack/fallout-unfiltered-v2`. The reference commit `dbf3a0fc` is in its history.

## Evidence

- **Offline**. Lua 5.4 passed the host mock, presentation, resource lifecycle and bitmap layout tests. Python passed the 20 texture regeneration and manifest checks. Bundled `fnvtool codemod check` passed both manifests, with game-file comparison for the installed payload. The installer was exercised with default install, Extended upgrade and backup-based uninstall in a separate home.
- **Engine**. Standard discovery from `<home>/codemods/` initialized the API 0.2 runtime after the exact approved permission string was recorded in `codemods.ini`. The game's log reports `Unfiltered Immersive HUD 0.5.0 candidate: API 0.2; extended=true`. The bundled `fnvtool codemod list` reads the legacy enable table on this release. The game log is the activation check for `codemods.ini`.
- **Display**. Window captures exercised 1280 × 720, 1920 × 1080, 2560 × 1440, 3840 × 2160 and 2520 × 1080 (21:9) on the 0.5.0 candidate. The monitor itself runs at 1920 × 1080. The larger sizes used the game's window and capture settings.
- **Profile**. The tested load order included the local Millenia weapons and add-on, More Perks Reimagined, Sweet 6 Shooter Perk Pack and their supporting mods. Bodycam, Vanilla UI Plus, PipBoy UI Tweaks, ySI, Consistent Pip-Boy Icons, B42 Descriptions, Menu Search and MCM were absent from the active profile checked. The base engine's Camera Motion was enabled in the profile.
- **Limits**. Candidate status remains pending longer play and repeated frametime measurements. Menu input, VATS AP reservation, weapon firing, reload and ammunition switching need hands-on acceptance. HUD menus share the host's `HudView.shown` gate. The hand-built native HUD's Hide HUD Key toggles whole corners, including compass markers or weapon information. It does not support selectively removing proven duplicate readings in both native HUD renderers.

## API findings

The Windows 0.10.2 Luau host reported `unknown gameplay function` for `GetActorValueModifier`, `GetEquippedObject`, `GetPlayerCurrentAmmo` and `GetPlayerCurrentAmmoRounds` while verifying the old Extended path. Their implementation for native scripts does not make them callable through `script.call` on this release. This candidate uses `GetPermanentActorValue`, `GetWeaponHealthPerc` and `IsWeaponSkillType`. Extended uses `game.write` for those reads. Base and permanent values are labeled on screen because an effective maximum can include temporary effects. An unrecognized weapon with a 100% read is omitted because 100% is also the engine's empty-slot result. The native weapon readout and full native compass stay available.

See the [tagged Luau declarations](https://github.com/LootJunkieAzza/NVForever/blob/v0.10.2/crates/fnv-codemod/assets/nvforever.d.luau), [native getter implementations](https://github.com/LootJunkieAzza/NVForever/blob/v0.10.2/crates/fnv-game/src/functions/items.rs) and [approval matching](https://github.com/LootJunkieAzza/NVForever/blob/v0.10.2/engine/nvf-play/src/codemods/preferences.rs).

## Installed profile and final capture results

On 2026-12-28 the normal game launch read the installed Extended package from the profile's `codemods` directory, with no `--codemod` override. The log recorded the load and a normal exit. The game used a disposable copy of a saved game for the smoke test. The original save files and the profile's existing game settings, plugin list and mod order matched their pre-install checksums.

The 1920 × 1080 installed-profile capture shows HP 150 / 150 PERM, AP 95 / 95 PERM, 59% equipped-weapon condition and a heading of 064° NE. The engine restored a heading of 63.5°. Its native weapon display still shows magazine and reserve. The 1280 × 720 capture shows 270° W, matching the start direction, and the unarmed condition panel is absent. Final captures were also checked at 2520 × 1080, 2560 × 1440 and 3840 × 2160. All five captures are kept locally in accordance with the repository's game-content policy.

An isolated engine pilot completed 24 steps with no failed steps or soft locks. Scripted fixture damage and healing produced HP 200 → 165 → 200; AP 80 → 60 → 69.6 after two seconds, then back to 80. The player equipped a pistol and a knife and the readback showed approximately 99.9% condition for each. The pilot also completed a location transition. The isolated profile and temporary HUD logging were used only for the test. The fixtures exercise the live read path and regeneration. Input-driven injury, healing and combat behavior still need gameplay acceptance.

The separate startup checks reached the new-game initialization and main-menu session initialization. Two saved snapshots were loaded across the window tests. Interactive Pip-Boy, dialogue, VATS, pause, weapon holster, death, firing and reloading still need a gameplay pass. Bodycam and the listed third-party UI mods require compatibility tests if added to this profile.

## Short frametime check

Two consecutive 29-second test runs loaded the same indoor save at 1280 × 720, with the same profile and graphics settings. The five 5-second windows after startup registered 9.10 ms mean (109.9 FPS derived from the frame times) with Extended, and 7.94 ms (126.0 FPS) with Code Mods disabled. The slowest frames in those windows were 42.6 ms and 40.0 ms, respectively. The 1.16 ms difference is an observation from one pair of runs. A repeatable overhead estimate and a long-session memory and stability check remain open.
