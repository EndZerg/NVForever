# Unfiltered Immersive HUD 0.5.1 candidate

A standalone Luau HUD for **NVForever 0.10.2**, using Code Mod API 0.2. Exact HP, AP and optional weapon condition sit just above the native gauges in one upright amber row. The native HUD supplies the only bars, compass, ammo counter and markers. The add-on allocates at most three text handles.

- **Default** reads current HP/AP and their **BASE** reference without game-write permission.
- **Extended** uses **PERM** for the permanent HP/AP reference when available, with **BASE** as the fallback. It also shows exact equipped-weapon condition in percent. NVForever grants the three read-only native getters through **game.write**.
- Temporary modifiers can change the true maximum. The native AP gauge accounts for AP reserved in VATS, while the add-on displays the current actor value. The native weapon readout retains live ammo information.

## Installation and rollback

Close the game. Use the same NVForever home shown in the launcher's Game folder page. From this package directory in PowerShell, install the default package with:

```powershell
.\Install-Hud.ps1 -HomeDir 'D:\path\to\NVForever-home'
```

Add `-Extended` for exact weapon condition and the permanent HP/AP reference. The installer stages one package under `<home>/codemods/unfiltered-immersive-hud/` and archives any previous package under `<home>/hud-backups/`. Enable the module in **Settings → Code Mods**. Check the package with the bundled `fnvtool codemod check <mod-folder>`; normal game startup logs `Unfiltered Immersive HUD 0.5.1 candidate: flat readouts; API 0.2; extended=…`.

To disable the mod, turn it off in **Settings → Code Mods**. To uninstall, close the game and run:

```powershell
.\Install-Hud.ps1 -HomeDir 'D:\path\to\NVForever-home' -Uninstall
```

The uninstall archives the package. For rollback, close the game, move the current package out with `-Uninstall`, and copy the archived package back. Review its settings in **Settings → Code Mods**. Both editions share one package ID.

## Configuration and checks

The Code Mods tab controls HP/AP visibility, CND visibility, scale, opacity, side margin, and the shared vertical position (`panel_y`). The previous tilt, segment and custom compass options were retired. Old settings for those features have no effect. Set the shared vertical position to fit any other HUD layout you install.

Run `lua tests/mock.lua` with Lua 5.4 and `python tests/verify_package.py` with Python 3.11+. The [0.5.1 test report](../../docs/fallout-unfiltered/HUD-IMPLEMENTATION-0.5.1.md) covers the redesign and game evidence. See [CHANGELOG](CHANGELOG.md) for prior versions.
