# Unfiltered Immersive HUD 0.5.0 candidate

A standalone Luau HUD for the official Windows release of **NVForever 0.10.2**, using Code Mod API 0.2. It shows current HP/AP, a camera heading, and optional equipped-weapon condition. The 20 original digit textures retain their fixed mirrored 12° rotation. Adjustable row slopes and segmented bars approximate the inward tilt.

- **Default** uses read-only game access. The HP/AP denominator marked **BASE** is the engine's base actor value.
- **Extended** adds equipped-weapon condition and replaces the base reference with the engine's permanent actor value where available, marked **PERM**. NVForever requires **game.write** to call the three allowlisted native getters. The HUD calls no game-state setters.
- The effective maximum with temporary modifiers, live magazine, reserve, selected ammunition and caliber are unavailable through the verified script calls. The game continues to display its native weapon readout and compass markers. When the HUD lacks data, it omits that value or panel.

## Installation and rollback

Close the game. Use the same NVForever home shown in the launcher's Game folder page. From this package directory in PowerShell, install the default package with:

```powershell
.\Install-Hud.ps1 -HomeDir 'D:\path\to\NVForever-home'
```

Add `-Extended` to install the optional Extended manifest. The installer stages one package under `<home>/codemods/unfiltered-immersive-hud/` and archives any previous package under `<home>/hud-backups/`. Launch the game, open **Settings → Code Mods**, and enable the module with the permissions shown there. You can also validate it with the bundled `fnvtool codemod check <mod-folder>`. A normal game run logs `Unfiltered Immersive HUD 0.5.0 candidate: API 0.2; extended=…`.

To disable the mod, turn it off in **Settings → Code Mods**. To uninstall, turn it off, close the game, and run:

```powershell
.\Install-Hud.ps1 -HomeDir 'D:\path\to\NVForever-home' -Uninstall
```

Uninstall moves the package out of the discovery folder. A rollback copies the archived package back with the game closed, then uses **Settings → Code Mods** to review its permissions. Both modes use the same ID. Install one at a time.

## Configuration and checks

The Code Mods tab exposes the settings in `config.toml`, including panel switches, scale, opacity, anchors, tilt and response. Set `tilt_digits=false` or `tilt=0` for native text and 24 strips per bar. The tilted layout uses 12 strips per bar, at most 90 overlay handles and 20 textures. The flat layout uses at most 81 handles. Configuration changes release the previous overlay before rebuilding it.

From this directory, run `lua tests/mock.lua` and `lua tests/digits.lua` in Lua 5.4, and `python tests/verify_assets.py` in Python 3.11+. The [0.5.0 test report](../../docs/fallout-unfiltered/HUD-IMPLEMENTATION-0.5.md) records game evidence and outstanding acceptance checks. See [CHANGELOG](CHANGELOG.md) for the changes from 0.4.0.
