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
