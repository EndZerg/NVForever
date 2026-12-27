# Unfiltered Immersive HUD 0.2.0

Diagnostic proof of concept for stable **NVForever 0.10.2**, API 0.2, Luau. No Nightly, engine patch, ESP or NVSE DLL. Default package only requests game.read, events and ui.overlay. The 24 strips per bar (48 bars + 2 labels) approximate an inward slant; not true perspective, not rotated text. No game state writes. Native HUD remains enabled. Optional extended diagnostic mode adds at most 2 labels and uses script.call.

## Installation and verification
Use the executable, bundled script host and fnvtool from the exact 0.10.2 build. Copy this folder to an isolated development location (not the clean co-op profile). From PowerShell with the correct binaries:
```powershell
.\fnvtool.exe codemod check "C:\path\to\unfiltered-immersive-hud"
.\nvforever.exe --codemod "C:\path\to\unfiltered-immersive-hud"
```
Alternatively install to `<NVForever-home>/codemods/unfiltered-immersive-hud/` and enable/approve the three capabilities. Use one installation method at a time.
- Default mode displays raw HP/AP and base references; base is not effective max. Keep original HUD enabled.
- Optional extended test: make a separate copy of the package, replace its `codemod.toml` with `codemod.extended.toml` (same ID; never install both concurrently), ensure `extended.luau` is loaded first. The engine requires broad `game.write` to call even read-only script functions. Explicitly approve only if desired. The supplied code invokes only four literal read queries, not setters. Do not silently grant this permission or install the extended mode as default. Re-run fnvtool check on the alternative copy.
- In extended mode HP/AP denominators are base + GetActorValueModifier(code,3), marked calc pending runtime comparison; AP does not subtract VATS reservations. Ammo labels are raw magazine and inventory totals (MAG/INV), not verified reserve; CND numeric only when ammo form exists. Unsupported/invalid readings are omitted or fall back to base. No live fire mode, caliber or replacement compass.
- Expect log line "Unfiltered Immersive HUD 0.2.0: diagnostic; extended=false" (true only for opt-in). Load a disposable singleplayer save. Compare with native HUD while damage/heal, spend/regenerate AP, change equipment, temporary effects and perks, VATS, shooting/reloading/ammo swap, thrown/self-recharging weapons, empty hands. Check values, stair-step appearance and CPU cost at different resolutions.
- Confirm pause/Pip-Boy/VATS, loading a different save, death, game start, disable/unload. No stale overlay or extra copies. Remove/disable and restart to roll back. Host ownership cleanup is a second safeguard.
- Native Hide HUD Key supports grouped health/compass and AP/ammo hiding only on hand-built HUD; tile HUD is explicitly excluded. Test it separately, keep stock compass/weapon data/alerts until parity. Do not enable Hidden After Loading or hide the corners as a default of this prototype.
- Offline Lua 5.4 mock passed for both modes; fnvtool check and actual game tests not executed. See [0.2 audit and test evidence](../../docs/fallout-unfiltered/HUD-IMPLEMENTATION-0.2.md).

## Offline test
From package directory: `lua tests/mock.lua` (Lua 5.4). This tests local behavior with fake engine APIs; it cannot establish compatibility with NVForever's sandbox, visuals or actual game data.
