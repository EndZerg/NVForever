# Unfiltered Immersive HUD 0.4.0
Stable upstream NVForever v0.10.2 exclusively, API 0.2, Luau. Diagnostic source prototype. No Nightly, engine modifications, ESP or external DLL. Prior 0.3 audit remains applicable to data fidelity and native HUD replacement.
## Native configuration
[Tagged script host](https://github.com/LootJunkieAzza/NVForever/blob/v0.10.2/docs/codemods/script-host.md#L50-L105) specifies ordered top-level scripts, config getters and on_config_changed callback. [Config contract](https://github.com/LootJunkieAzza/NVForever/blob/v0.10.2/docs/design/code-mods.md#L614-L628) stores user values in codemods.ini and exposes settings page. [Config parser](https://github.com/LootJunkieAzza/NVForever/blob/v0.10.2/crates/fnv-codemod/src/config.rs#L72-L134) supports bool/float and min/max/default. Added config permission to both manifests. No config setter, MCM dependency or game settings writes. 14 keys: enabled, show_vitals, show_compass, show_weapon, condition_bar, animate_bars, scale (0.75–1.25), opacity (0.2–1), side_margin (0.02–0.14), left_y/right_y (0.48–0.68), compass_y (0.02–0.16), tilt (0–1.5 intensity), response (0.1–1).
## Presentation
presentation.luau provides validated configuration, strip geometry, opacity tint and bounded interpolation. main.luau schedules config rebuild on next fourth simulation tick; releases owned handles before rebuilding, retries cleanup without allocating duplicates; no native visibility mutation. HP/AP and CND use independent interpolated fill, numbers update immediately on sample; response fraction closes remaining difference each update and snaps near target; initial/reloaded/disabled panels reset interpolation. Not wall-clock animation, actual smoothness depends on game ticks/rendering. CND bar is mirrored relative to left vitals; uses validated fraction, disappears if unavailable. No true rotated text, true perspective, full marker compass or proven exact weapon selector. Keep native HUD. Default maximum 56 handles, Extended 84, under 128. Extended is still opt-in game.write for read-only script calls; no mutation commands. Both modes need config permission.
## Tests actually run
Lua 5.4 via liblua5.4.so.0, local copy from hash-matched 0.3, patched and tested. Output:
- PASS: default/extended, compass projection/cardinals/wrap/pitch/fallback, ammo direct/list/regen/empty, flags, CND, pool, dirty updates, failure cleanup, reload and shutdown
- PASS: configuration bounds, animation, mirrored CND, opacity, scale, live configuration, component toggles
Exit 0. Python tomllib also parsed all 14 config keys, verified types/descriptions/default bounds. GitHub refetch confirmed exact local blob hashes:
- main.luau b46c33a6a34bf95119bcc8268b72a1ebcea9ac00
- telemetry.luau e8c4a53fc1f0b46880284c4d959f13fd7b66312c
- presentation.luau 1afe7f0aa07efe07408c3d130913107760519025
- config.toml 1a153612ba90d98c73083fca81331c3d9c47d2db
- tests/mock.lua 450aa6e92c93f86f4a6fa8841def0d77150c6c01
No native Luau host, fnvtool check, runtime configuration callback, game screenshot or GPU/performance test performed. User currently cannot run game. Offline tests do not establish host compatibility. No claims of fully smooth live rendering or complete native HUD replacement. Continue independent Pip-Boy audit/framework with these runtime gates retained.

## Tilted digits follow-up (0.4.0)
Implemented default-on tilt_digits using original transparent 24x28 PNG glyphs raster-rotated +12/-12 degrees. All ASCII digits in each existing readout use icon handles, including compass and ammo names; ordinary letters/units are native text with estimated widths. The tilt setting adjusts row slope; 0 or explicit tilt_digits=false restores old rendering. 12 strips per bar instead of 24 while tilted, to respect the documented 128-element maximum: 36 bars + 75 explicit line slots + 15 tick slots = 126. 20 cached textures (<64). No engine change or added capability. Draw-only icons are released before replacement, unchanged elements retained, overflow explicitly labelled VALUE TOO WIDE; cleanup paths and native fallback preserved. API 0.4 has no new transform for this overlay; minimum API 0.2 remains correct.
### Executed offline
- Lua 5.4 via liblua5.4: tests/digits.lua PASS (mirror geometry, asset selection, uint32 ammo, overflow, visibility settings, cleanup and worst-case bound).
- Python/Pillow: all 20 actual PNGs decoded as 24x28 RGBA; alpha range 0–255; opposite versions differ; deterministic regeneration using generate_digits.py. All 20 returned Git blob IDs matched locally computed Git blob IDs.
- Integrated mock test executed successfully, then expanded with transient allocation and default-on animation coverage (see final test evidence below). Real font spacing, texture rendering, clipping, resolution/aspect-ratio and host failure handling remain runtime gates; no actual game test or native HUD suppression.

### Final offline test evidence for tilted digits
Reconstructed the exact Git blobs locally and verified Git SHA-1 against connector responses before running the integrated test. No game files or installed game access used. Lua 5.4 via liblua5.4.so.0:
```
PASS: default/extended, compass projection/cardinals/wrap/pitch/fallback, ammo direct/list/regen/empty, flags, CND, pool, dirty updates, failure cleanup, reload and shutdown
PASS: configuration bounds, animation, mirrored CND, opacity, scale, live configuration, component toggles
PASS: integrated mock tilted HUD, icon failure, maximum ammo, config transitions and shutdown
PASS: default-on tilted animation, read-only path, transient allocation and failed-release retry
PASS: rotated asset selection, mirrored layout, all uint32 ammo digits, overflow, config, cleanup and 126-handle bound
```
Python 3 standard library package checks:
```
PASS: 20 regenerated RGBA textures, PNG CRCs, transparent alpha, opposite glyph rotation
PASS: 15 config keys and both manifests, script order and permission separation
```
All exited 0. Reproduce in the package root with Lua 5.4 (`lua tests/mock.lua`, `lua tests/digits.lua`) and Python 3.11+ (`python tests/verify_assets.py`). Test fixtures reject allocations beyond 128 and simulate synchronous draw/release failure; they are not the engine's actual asynchronous renderer. Local tested source/blob hashes:
- main.luau 884b42d0685b68243d5ec3e35dc352b55bec63f4
- presentation.luau 95c5fcaad69a6b0777155a0b34575441d625f896
- telemetry.luau e8c4a53fc1f0b46880284c4d959f13fd7b66312c
- digits.luau 0c4772c767f20e0116859ed99fd2119fac8386e8
- tests/mock.lua 5d604dd3ea3057a4b3b543ce8ddd5a8377b320fa
- tests/digits.lua 9ffb7c871fb96087611b7bfa2a063248ead68e97
- tests/verify_assets.py 87b971c1f525df8c785910c195ed40038db6f765
- config.toml 24f56e96c67474333e56e48ace36a648945e6a26
- codemod.toml b2f9d1224baf5856969f0bf5a452138228c3c442
- codemod.extended.toml 44386f26c8c99df46b8f48daa9b5acd9cd428d2e
- generate_digits.py 485f98837e08fdf6b7fc1317ef5f24f7c888bc33
Remaining: actual bundled Luau/fnvtool check, host asset permissions and renderer, text sizing, aspect ratio, comparison with native values, pause/menus and performance. Retain native HUD. Not a game-validated release.
