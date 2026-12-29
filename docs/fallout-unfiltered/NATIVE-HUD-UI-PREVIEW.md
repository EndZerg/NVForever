# Unfiltered native HUD and UI — projective / Workbench checkpoint
Target: NVForever v0.10.2 Stable only. Base engine 5a3073b295de50c9d388046b5c1c910f7065e4be; approved design parent a0c773c1ee90ebfa1e90afa667676e75868f04c8. Branch feature/unfiltered-native-hud-ui; no merge to main, no Gunplay/Gunsmith/UIO branch integration.

## CI history and verification
- [observed: Actions run 52416330789, job 162140871384, prior commit ac091fd786dfee3e18acff2e20632e994b25aca3] Cargo check failed with 10 E0308 mismatches in Bevy 0.20.1 FontSize/FontSource. Focused tests and lint skipped. The new source wraps pixel font sizes with FontSize::Px and font handles with FontSource::Handle.
- [observed: independent offline arithmetic check] Forward/inverse projective mapping tested at 7,938 grid points across depth/lift extrema and both sides, max double-precision error 3.33e-16; no clipping within the tested normalized texture bounds. This is not a Rust or rendered-game test.
- [documented: .github/workflows/unfiltered-native-hud-check.yml] Branch-scoped compile, focused tests and Clippy configured. New revision not confirmed compiled; no game test, screenshot comparison or FPS result. Rust compiler unavailable in chat execution environment.
- [documented: compare with 5a3073b295de50c9d388046b5c1c910f7065e4be] No path overlap between the native branch and UIO compatibility 0.7.0 at the time checked. This is not proof of runtime compatibility. No UIO branch merged.

## HUD source
- [documented: hud.rs, hud/unfiltered.rs] HP/AP use existing native actor-value sampling including effective maximums, temporary modifiers and reserved VATS AP. Missing/invalid samples hide the respective row. No game-stat mutation.
- [documented: hud/unfiltered_perspective.rs] Replace previous whole-panel affine rotation with rasterizing text, fills and background to one texture and applying a shared inverse projective mapping. Uses bundled font and existing swash; no new dependencies. Both sides are mirrored geometrically; letters and actual weapon masks are not reversed. Working geometry, not yet matched against the approved image in-game.
- [documented: hud/unfiltered.rs] Reuse image handles and cache visible labels and fill pixel lengths, not every fractional regeneration change. Actual rendering cost still unmeasured.
- [documented: hud.rs] Optional selective suppression of stock hand-built HP/AP labels, rows and separate sharp tick holders only once a replacement texture exists. Restores inherited visibility if unavailable/hidden. Leaves brackets, compass markers, condition, ammo and enemy HUD. If XML HUD selected or its mode unknown, never suppress stock widgets. This is a conservative test mode, not a finished replacement of all HUD paths.
- [documented: hud/unfiltered.rs] Curved compass preview uses camera heading, 15-degree grid and north wrapping; legacy markers remain on original compass. Actual quest/hostile/location marker migration and XML-specific suppression are still pending.
- [documented: combat.rs, hud/unfiltered_silhouettes.rs] Right panel uses actual equipped weapon FormID + active vanilla mod mask, actual cycle capacity and existing displayed loaded/reserve counts (no double-counting, caliber or type). Throwables have no invented magazine capacity.
- [documented: hud/unfiltered_silhouettes.rs] Local DDS alpha-mask lookup keyed by original plugin, local FormID, winning plugin, attachment mask. Example for origin FalloutNV.esm, local 001234, winning Patch.esp, mask 03: `textures/interface/unfiltered/silhouettes/p-falloutnv.esm/001234/p-patch.esp-03.dds`. Plugin names case-folded and escaped, format/size/alpha checked; no cross-weapon fallback. A missing mask uses a visibly generic equipment pictogram. No actual model extraction or silhouette art pack supplied. Gunsmith dynamic slots not included.

## Native preview configuration (restart required)
PowerShell, for a freshly built engine and test profile only:
```powershell
$env:NVF_UNFILTERED_HUD_PREVIEW = "1"
$env:NVF_UNFILTERED_HUD_REPLACE = "1" # Optional, hand-built path only
$env:NVF_UNFILTERED_COMPASS_PREVIEW = "1"
$env:NVF_UNFILTERED_AMMO_PREVIEW = "1"
$env:NVF_UNFILTERED_WORKBENCH_PREVIEW = "1"
```
All switches default off. Removing them restores normal stock UI on restart.
Optional working geometry parameters for HP/AP and weapon panels:
- NVF_UNFILTERED_HUD_DEPTH 0..0.35 (default 0.18)
- NVF_UNFILTERED_HUD_LIFT 0..0.12 (default 0.09)
- NVF_UNFILTERED_HUD_OPACITY 0..1 (default 0.54)
- NVF_UNFILTERED_HUD_SCALE 0.75..1.5 (default 1)
- NVF_UNFILTERED_HUD_INSET 2..10 (default 4.5 viewport-height units)
- NVF_UNFILTERED_HUD_BOTTOM 3..20 (default 16; preview above old compass/weapon corner, not final approved placement)
- NVF_UNFILTERED_HUD_COLOR six hex digits, optional # (default CA9C52)
Non-finite/malformed values fall back; finite numbers clamped. Config is native environment-based, not yet an in-game settings page or saved INI. Compass color remains shared default. The original XML/UIO widgets are retained. Do not remove mods or enable on clean multiplayer.

## Modern Workbench first implementation slice
- [documented: crafting.rs, crafting/unfiltered_workbench.rs] Default-off modern native renderer for hand-built RecipeMenu. Same station, allowed recipes, selection IDs, normal-service guard and original transaction/quantity prompt; no new inventory writes, no bypass of conditions. Stock XML recipe menus take precedence.
- Header and five approved tabs; Weapons, Ammo, Gear filter the actual recipe outputs by winning record type (toggle to return to all). Repair and Salvage shown disabled until native inventory/transaction implementation. Unknown records remain accessible when no tab selected.
- Clickable search/clear; physical keyboard input while focused is consumed before stock navigation/accept. Searches recipe/output names and EDIDs plus explicit compatible-weapon aliases indexed from winning WMI1–3 links. Direct NAM0 ammo aliases only; form-list ammo expansion and runtime-only new form discovery pending. Rebuild on query/filter changes or RefreshItemsList.
- Real owned/required materials and skill values, green/red requirements, native max-craft count, native quantity prompt. Use u64 quantity totals. Existing game rules still determine available recipes/skills and crafting; approved new ammunition and salvage mechanics not implemented here.
- Shared subdued amber palette, original runtime item icon when available (not a new model-specific silhouette), selectable rows and native craft/exit. Oversized requirement lists or long material rows use original detail layout with reset control instead of truncating requirements.
- No visual near-1:1 claim; needs screenshot, scrolling/focus/controller/quantity and UI mod integration checks. Repair, Salvage, item instance repair, new recipes and cross-station ammo production remain to implement.

## Remaining verification / work
1. Inspect latest CI, fix compile/lint/regressions. Then run native engine on the exact build; capture 720p/1080p/1440p/4K/21:9 with actual HP/AP and weapon changes. Verify visibility and restoration, menu transitions, VATS and save/load, performance.
2. Migrate original marker semantics to curved compass and validate selective XML/UIO replacement. Finish normal lower-corner placement and actual weapon silhouette generation/catalog assets; no unlicensed content.
3. Native persistent settings and menu controls. Integrate UIO only after its own checks and cross-branch tests.
4. Workbench visual parity against approved reference, keyboard/controller/search and transactions. Add approved Ammo and Universal Salvage operations, Repair and safe inventory instance selection; never bypass original conditions inadvertently.
5. Keep original UI mods until equivalent behavior is proven. No Gunsmith or Unfiltered Skills implementation.
