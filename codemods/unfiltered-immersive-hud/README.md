# Unfiltered Immersive HUD 0.1.0

Diagnostic proof of concept for stable **NVForever 0.10.2**, API 0.2, Luau. No Nightly, no engine patch, no ESP, no NVSE DLL. No write permission or save storage. Four overlay handles (two bars and two labels), refreshed every fourth tick only if values change. Position above the native HUD is intentional for comparison; final layout is not yet implemented.

## Installation and verification
Use the executable and bundled script host/fnvtool from the exact 0.10.2 build. Copy this folder (including manifest and main.luau) to an isolated development location. From PowerShell with the correct binaries:
```powershell
.\fnvtool.exe codemod check "C:\path\to\unfiltered-immersive-hud"
.\nvforever.exe --codemod "C:\path\to\unfiltered-immersive-hud"
```
Alternatively install to `<NVForever-home>/codemods/unfiltered-immersive-hud/` and enable/approve the three capabilities in the launcher. Use one installation method at a time; no co-op profile changes.
- Load a disposable singleplayer save. Expect log line "Unfiltered Immersive HUD 0.1.0: diagnostic overlay; native HUD retained".
- Compare numeric HP/AP to native display, take damage, heal, spend/regenerate AP, change equipment, use effects and level up. The denominator is labeled base, not verified effective max.
- Verify pause/Pip-Boy/VATS, loading a different save, death, game start, resolution and disable/unload. No stale overlay or extra copies. Original HUD must remain unchanged.
- Verify log rejects invalid values or failed commands; on failure the overlay attempts to release its own handles. Host ownership cleanup is a second safeguard.
- Record screenshots, logs and exact version; `fnvtool codemod check` and actual game tests not executed by the authoring assistant. Do not label runtime verified.
- Remove/disable this Code Mod and restart to roll back. No game state is intentionally modified.

## Remaining
True max HP/AP with modifiers; actual gun/ammo data; compass camera heading; selective native HUD suppression; perspective transform; configuration. The tagged renderer hides overlay together with native HudView.shown. Do not use global HUD suppression. No Nightly or engine changes authorized. See ../../docs/fallout-unfiltered/HUD-IMPLEMENTATION-0.1.md.
