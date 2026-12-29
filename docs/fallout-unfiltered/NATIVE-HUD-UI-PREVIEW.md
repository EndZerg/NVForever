# Unfiltered native HUD and UI — preview checkpoint

Target: NVForever v0.10.2 Stable only. Base engine 5a3073b295de50c9d388046b5c1c910f7065e4be; approved design parent a0c773c1ee90ebfa1e90afa667676e75868f04c8. No merge to main, no Gunplay/Gunsmith/UIO branch integration.

## Implementation status
- [documented: engine/nvf-play/src/hud.rs, combat.rs, hud/unfiltered.rs] HP/AP use native stock HUD actor-value sampling including effective maximums, temporary modifiers and reserved VATS AP. Missing/invalid samples hide the respective row instead of displaying invented values. No gameplay mutations.
- [documented: hud/unfiltered.rs] Experimental whole-parent affine rotation for text, background and fills. This is not a projective perspective warp or a validated match of the approved reference.
- [documented: hud/unfiltered.rs] Compass prototype: view heading, 15-degree grid, cardinal labels, wrap at north, symmetric curved vertical placement. Original quest/enemy/location markers remain; their migration is not implemented.
- [documented: combat.rs, hud/unfiltered.rs] Ammo prototype: stock displayed loaded/reserve counts plus live cycle clip size. No caliber, type or name in the new panel. No weapon silhouettes yet; no generic silhouette passed off as actual weapon art.
- [documented: unfiltered_ui.rs] Shared working amber/track/panel colors and viewport-dependent text scaling. Only these native HUD previews use the theme now.
- All three preview flags are independently off by default, sampled once at runtime. Stock HUD and XML mods remain untouched. Preview panels intentionally sit above stock lower corners; duplicate data may be visible during preview. No separate dependency or copied mod assets.
- Tests authored: HP/AP readings, invalid inputs, hiding, rotation, viewport text scaling, compass north wrap/arc, ammo format and unknown magazine behavior. No build or test pass claimed.

## Enable only on a test profile
PowerShell before launching the freshly compiled engine:
```powershell
$env:NVF_UNFILTERED_HUD_PREVIEW = "1"
$env:NVF_UNFILTERED_COMPASS_PREVIEW = "1"
$env:NVF_UNFILTERED_AMMO_PREVIEW = "1"
# Launch the candidate engine through the existing test setup.
```
Remove these environment variables to restore the normal stock UI (restart required). Do not use the preview as the production HUD or on the clean multiplayer installation.

## Next implementation gates
1. Compile/lint and run focused tests on the exact branch. CI workflow is branch-scoped; no green status inferred.
2. Check actual native UI render transforms on 720p, 1080p, 1440p, 4K and ultrawide. Compare against approved image. Implement real perspective/foreshortening if necessary; verify glyphs and bars as a unit.
3. Selectively replace original HP/AP without losing compass, ammo, alerts or XML compatibility. Preserve fallback if any required data/renderer is unavailable. Test XML and hand-built paths.
4. Migrate original marker semantics to the curved compass, then hide old compass only after validation.
5. Actual equipped-weapon silhouette from licensed/locally generated assets, with verified identity and generic fallback as approved. Test equipped modded weapons, reload, empty, alternate ammo, melee/unarmed, and VATS.
6. Add native settings for position, scale, opacity and colors; safe compatibility mode. Check UIO compatibility separately before integrating.
7. Use common theme for Modern Workbench and Pip-Boy only after the HUD gate. Keep all existing UI mods until equivalent behavior is proven.
