# Unfiltered Immersive HUD 0.4.0

Diagnostic source prototype, stable **NVForever v0.10.2**, API 0.2, Luau only. No Nightly, engine patches, ESP, NVSE DLL or gameplay setters. Native HUD remains enabled. Not an in-game validated release.

## Modes
- Default: game.read, events, ui.overlay. HP/AP with base references, animated slanted bars (12 strips with tilted digits, 24 in flat-digit fallback), configurable layout and projection-derived camera heading. 126 handles across all tilted modes maximum (56 in flat default); no script.call. Requires config in addition to game.read, events, ui.overlay.
- Extended: explicit opt-in via alternative manifest. Also requests game.write because this engine gates script.call behind it even for read queries. Allowlisted nine getters only. Calculated HP/AP denominators (not net VATS AP), equipped CND, guarded magazine/reserve, ammo display name and automatic flag. Animated mirrored CND bar; 126 handles maximum (84 in flat Extended). No actual fire-selector state or universally accurate caliber/reserve. No game state setters in supplied code.

## Install / validate
Use exact 0.10.2 binaries, bundled Luau host and fnvtool. Copy this package to an isolated dev folder, not the clean co-op profile. Keep original HUD and other UI mods installed. For default mode:
```powershell
.\fnvtool.exe codemod check "C:\path\to\unfiltered-immersive-hud"
.\nvforever.exe --codemod "C:\path\to\unfiltered-immersive-hud"
```
Alternatively install to `<NVForever-home>/codemods/unfiltered-immersive-hud/` and approve permissions. Use one installation method at a time. Ensure telemetry.luau, presentation.luau and digits.luau precede main.luau; keep assets/digits intact. Keep config.toml alongside the manifest. Optional extended: separate copy, replace codemod.toml with codemod.extended.toml; extended.luau precedes telemetry.luau and presentation.luau. Same ID, never install both concurrently. Approve broad permission explicitly, not by default.

Expected log: Unfiltered Immersive HUD 0.4.0: diagnostic; extended=false (true only for opt-in). Load disposable singleplayer save. Test:
1. HP/AP, healing, perks/aid, equipment, VATS reservation, pause/menu/death/load/reload/disable. Compare native values; calc/base labels are diagnostic.
2. Compass N/E/S/W, wrap through north, 1st/3rd person, free look, camera pitch, invalid projection, frame lag. Projection-derived heading is not yet a full native compass; no quest/location/hostile markers. Do not hide left stock corner.
3. Direct ammo weapons, one ammo form, ordinary and recharging weapons, empty magazine, no ammo, alternative ammo/FLST, switching, reload, thrown and melee. Direct case reports MAG/RES (calc); ambiguous case shows MAG/INV? and AMMO? name rather than claiming selected ammunition. Name comes from GetName, not parsed caliber. AUTO FLAG/NONAUTO FLAG describes record/override flag only; it is not proof of actual selected fire mode. CND only with equipped weapon.
4. Hand-built HUD Hide HUD Key can toggle groups but also removes compass/weapon details; test separately only with ability to restore. Tile HUD is excluded by tagged documentation; visible traits rewritten each frame. No automatic suppression, no config writes, no removal of fallback mods.
5. Check layout/text overlaps at resolutions and performance; compass uses 4 projection probes per update, 8 on fallback. ASCII digits use pre-rotated PNGs (mirrored fixed 12 degrees), not native rotated text; letters remain native and row slope is configurable. Bars remain segmented; no true 3D perspective. Interpolation runs every fourth simulation tick, not in guaranteed wall-clock seconds; numeric labels show raw current data immediately.
6. Disable/remove code mod and restart to roll back. Host auto-retires owned handles. No deliberate gameplay/save writes.

## Configuration
Use native Code Mods settings or the `[unfiltered-immersive-hud]` section of `<home>/codemods.ini` as documented in the tagged config API. The 15 schema keys are in config.toml: master enable, individual vitals/compass/weapon and CND-bar visibility, animation enable, scale, opacity, side margin, left/right/compass vertical positions, slant intensity response and tilt_digits (default true). Changing a setting schedules a safe owned-overlay rebuild on the next update. Tilt is a normalized intensity, not degrees. Response is the fraction of remaining difference per update. No original HUD or other mod configuration is changed. Config read permission is required in both manifests. Invalid values fall back or are clamped. Check runtime config callback and rendering quality during the first game test.

## Offline test
From package directory: `lua tests/mock.lua` (Lua 5.4). Passed on tested sources, see [audit](../../docs/fallout-unfiltered/HUD-IMPLEMENTATION-0.4.md). Mock projection and script APIs are not the NVForever host. fnvtool and in-game tests remain pending.

## Tilted numeric readouts
Default-on for HP/AP current and reference, magazine/reserve, CND percent, heading/ticks and digits in ammo names. Native labels/units remain upright on the sloped baseline. Fixed bitmap angle is independent of the adjustable baseline tilt; tilt=0 or tilt_digits=false explicitly restores old native text and 24 strips. Oversized lines say VALUE TOO WIDE rather than truncating any number. Font metrics are estimated: real viewport readability, alignment, icon loading and refresh cadence must still be checked in 0.10.2. 20 packaged original glyph textures, no game assets. The standalone layout/reconciliation test `lua tests/digits.lua` passed under Lua 5.4; assets decoded and regenerated identically offline. Integrated mock regression and tilted default/Extended tests passed under Lua 5.4. Python 3.11+ standard library package checks passed: `python tests/verify_assets.py`. `python generate_digits.py` regenerates the packaged glyphs.
