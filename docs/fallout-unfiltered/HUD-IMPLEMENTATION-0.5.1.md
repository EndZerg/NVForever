# Unfiltered Immersive HUD 0.5.1 candidate

NVForever 0.10.2 for Windows, Code Mod API 0.2.

| Part | 0.5.0 | 0.5.1 |
| --- | --- | --- |
| Typography | Upright labels, pre-rotated digits and independently sloped glyph positions | One upright font for labels, digits, punctuation and references |
| HP and AP | Segmented overlay bars above the native bars | One native horizontal gauge per resource, with the exact current number and labeled reference above it |
| Weapon | Separate slanted condition readout and stair-step meter | One native meter, with a precise percentage above it in Extended |
| Navigation and ammo | Native compass and weapon corner plus a second heading strip across the top | Native compass, markers and ammunition stay in their original positions |
| Placement | Multiple baselines, top overlay and offset lower panels | One shared baseline close to the native gauges |
| Rendering | Up to 90 handles and 20 textures in the tilted mode | Up to three text handles, updated only when their visible value changes |

The official 0.10.2 overlay supports text and icon positions without rotation or a transform for a group of elements. It also exposes no native per-widget visibility controls. The engine's Hide HUD key groups health with compass and AP with weapon information. The redesign uses the existing native meters for fill, ammunition and bearings, so it avoids removing the native quest/hostile markers and the weapon readout. The exact counts have a different role than the native fill meters. The shared amber text is tuned for the tested stock amber HUD. The fixed normalized anchors can be adjusted for other native UI layouts, and the font size is controlled separately.

Current HP/AP come from the engine actor values. The denominators remain labeled base or permanent references, because the UI does not expose the active capacity including temporary effects. AP reservations in VATS are reflected by the native gauge. The weapon annotation uses a live engine condition percentage when available. The approved permissions match 0.5.0 and Extended retains its three read-only call sites.

## Verification

- Lua 5.4 mocks passed with only draw/update text calls available. They cover shared baseline, read-only and Extended values, legacy settings, configuration, save reload and draw/release recovery.
- Package checks verified both manifests and the installer inputs. The official 0.10.2 `fnvtool codemod check --game-files` validated both package modes.
- The installed Extended package initialized through normal profile discovery. The 1080p shot used a copy of the same save as the 0.5.0 before shot. The new row displays the same 150 HP, 95 AP and 59% weapon condition without an overlay bar or heading strip. The native ammo count and compass marker are visible.
- The bright outdoor 720p shot shows HP and AP over flat native bars, with no weapon annotation when unarmed. Actual PNG dimensions were verified at 1280 × 720, 1920 × 1080, 2560 × 1440, 3840 × 2160 and 2520 × 1080 (21:9). All five runs loaded the candidate in the game log and exited normally. Captures are stored locally under the project's screenshot policy.
- The installation archived the previous package. Original save hashes and the activation/permission file matched across the update and smoke runs. The tests cover screen placement and normal load. Menus, combat and lengthy play remain outside this visual pass.
