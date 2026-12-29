# Fallout Unfiltered native integration progress

## Resume point

Branch `feature/unfiltered-native-hud-ui`, starting at `59e850b4dedc4e814a321ee158fdf36e37950339`. The existing [native checkpoint](docs/fallout-unfiltered/NATIVE-HUD-UI-CHECKPOINT-02.md) describes the projective HUD textures, native compass marker data, weapon silhouettes, settings registry, recipe UI and salvage transaction prototype. This is the first `PROGRESS.md` on this branch. The supported base is NVForever 0.10.2 for Fallout New Vegas PCR English singleplayer with the official DLC.

## Phase A and HUD compiler fix

- [Run 52471479203](https://github.com/EndZerg/NVForever/actions/runs/52471479203) was cancelled during Cargo check. Its tests and Clippy did not run.
- [Run 52473309015](https://github.com/EndZerg/NVForever/actions/runs/52473309015) failed with two E0499 errors in `engine/nvf-play/src/hud/unfiltered.rs`. The image update now returns before the fallback allocates a new asset. The regression checks both reuse and missing-handle recovery. The fix is submitted for a fresh CI run.
- The isolated Windows Rust 1.101.0 toolchain and Cargo dependencies were acquired. MSVC/SDK prerequisites, Cargo check, tests, Clippy, release build and native gameplay validation are tracked separately below as they complete.

## Stable MO2 integration

The portable Default profile was reorganized with 22 native separators, 52 enabled mod folders and 49 active plugins. The shipped 0.10.2 VFS confirmed the selected profile and plugin count. WMR uses its six Realistic plugins, Snowglobe uses the full variant, and MCM BugFix 2 supplies the active MCM plugin with its base assets and VUI+ in the documented overwrite order. The stock UIO tree presented exactly one WMM panel and trigger with the chosen inventory layout. Combat Enhancer and XFO's redundant level-up script are disabled in the profile. The native two-perk and level-cap-100 settings were preserved. The three ballistic packages and Mojave Modern UI were absent from the current inventory.

## Acceptance gates

Test the feature build in a separate game home with a disposable singleplayer session. The source branch stays separate from `main` and the experimental UIO branch. The stable MO2 load and source edits do not establish native build or gameplay acceptance. Real screenshots stay local under this repository's game-content policy. No native HUD or Workbench gameplay captures have been obtained for this checkpoint.

## ChatGPT continuation after Codex usage limit — 2026-12-29

- Codex checkpoint `cee28a572e72a3a95fa4e2e092e8ea397077d0b6`: [CI 52486369353](https://github.com/EndZerg/NVForever/actions/runs/52486369353) passed its Linux compile check; focused tests were running and lint pending when observed. No Windows/game validation established.
- `8a9bbc4ca09d7a2fd000204931890031d1833798`: Universal Salvage inventory-only bulk candidate. Stage all removals before any recovery grants, checked cumulative counts, no recovered attachment may feed another selection in the batch; three regression tests cover repeated rows, protected rows, attachment recovery and overflow. No live World adapter, real material mapping or loaded magazine recovery yet.
- `f765fbb608766efc3460d9480ad6ffa8a671589c`: Modern Workbench only, combine duplicate positive recipe inputs and outputs consistently before listing, quantity calculation and selection; preserve first occurrence order, reject overflow and missing positive outputs. Two regression tests. This is not a full atomic World crafting transaction. Stock menu path remains unchanged when Modern is disabled.
- Both new source commits require CI verification; local Rust/game execution unavailable in this session. No merge, no changes to the user's local install, no game assets committed. Next: verify focused CI, safe live inventory adapter and actual profiles; verify recipe conditions and output capacities at execution, then approved Ammo station/skill policy using actual data. Gunsmith remains paused.

## Native crafting continuation — 2026-12-29

- [CI 52487523615](https://github.com/EndZerg/NVForever/actions/runs/52487523615), head `d0627b5ecc1747c9eb9c5587ee824f6ac9720a90`: Linux release cargo check passed; focused tests **28 passed, 0 failed**; strict Clippy failed on 9 distinct diagnostics (8 source files; repeated lib/test diagnostic excluded). No Windows or game validation.
- Clippy corrections `5a4f025` through `a501200`: use as_chunks in silhouette/perspective, contains in compass test, append in console, then_some in vector HUD/Pip-Boy. No lint suppression. Intermediate queued runs were superseded; final verification pending.
- Universal Salvage `d48363a`, `8fe1cfe`, `f4bbd7a`: read-only player preview adapter uses World::inspect_inventory, live quest/nonplayable checks, actual Hotkeys resource, real weapon slots and loaded actor record. Dynamic addons, ambiguous extras and loaded magazines remain refused. Coverage report for all 25 material keys. Bounded VFS catalog loading from `unfiltered/salvage-catalog.json`. This API is not yet attached to the Salvage tab or live destruction. No invented FormIDs/content or new game asset files.
- Ammunition/Workbench `a9eed59`, `aeaa752`, `784775d`: 3.8 B cross-station listing for actual ACTI benches with uniquely identified Workbench/Reloading Bench RCCT categories; counterpart only concrete supported ammo recipes, no general recipe unlocking. Recipe eligibility and the current station are revalidated on commit; plain AMMO/MISC inventory changes staged atomically on a clone and published once; all existing crafting completion hooks retained. Rejects dynamic/unknown/quest/nonplayable forms, nonplain input groups, overflows and stale recipe. Safe batch MAX includes output capacity; stock path unchanged when Modern is disabled. Other modern crafting types still use the original non-atomic path.
- `2b1b273`, `af9c3bb`, `a3ab363`, `dc768b3`, `b4edb2f`: explicit local 3.7 C basic-ammo skill policy, normalized recipe equality and preserved CTDA/quest/perk conditions, quick amount buttons 1/10/25/50/MAX, owned count preview after crafting, Rust 2021 syntax. Missing/invalid policy keeps original requirements. No actual basic/advanced classification is asserted. Five additional focused tests authored in this continuation (not executed yet).

### Local content contract (not bundled game data)

Both files are UTF-8 JSON in the active MO2/VFS data tree, in a separate Unfiltered content mod. Exact stable identity is origin plugin filename plus its low 24-bit **numeric** local object ID, verified against the loaded winner. Do not copy game-derived dumps or assets to GitHub. Empty skeletons below have no effect and are not the finished catalogs:

```json
{"materials":{},"profiles":[]}
```

`unfiltered/salvage-catalog.json`: each of the 25 material keys maps to a StableRecord object (plugin, local). Each profile has item (StableRecord), yields (material-key -> positive integer), condition_scaled (bool), unique (bool). Only explicit winning WEAP/ARMO/MISC/IMOD item profiles and distinct MISC materials resolve; no recursive dismantling. Missing material keys reported; no default fabricated identities or yields. Actual mappings, missing material plugin, profile authoring and economy validation require locally loaded records. Catalog can be loaded by code but Salvage UI and actual commit are still blocked until the adapter and protected-record/attachment/ammo accounting are validated.

```json
{"basic_recipes":[]}
```

`unfiltered/ammo-skill-policy.json`: entries are StableRecord references to winning RCPE manufacture recipes classified by the content author as basic. Exact current recipe is captured when the menu activates; changed recipes do not receive the exemption. No perk or other condition removed. Do not guess standard/advanced based on names or assign unapproved thresholds. Test with actual PCR English + DLC and supported mod load order.

### Remaining gates

Latest source not yet compiled/tested in CI. Verify actual Windows build, bench activator recognition, UI/quick button layout, skill policy, output preview, all original crafting events, save/load, spent-case and multi-recipe/vendor cycle audit. Finish exact material mappings from local records, catalog UI, safe native Salvage commit and loaded-magazine recovery, then caliber/variant family grouping and compatibility. No main merge, no Gunsmith, no TTW or changes to local installation from this session.

## Native Salvage UI and ammo families — 2026-12-29

- [CI 52506298779](https://github.com/EndZerg/NVForever/actions/runs/52506298779), head `a33983e`: Linux release cargo check passed; focused tests still running and Clippy pending when inspected. No new error was available to fix from that run.
- `67e0077`, `ecc8b08`: restricted player World salvage commit rebuilds the exact candidate and compares recovery and unique-item confirmation; refuses scripted, runtime-overridden, equip-locked records, recipe outputs pending economy audit, protected items, dynamic attachment state and loaded magazines. Existing inventory observer sees new items; equip locks pruned after successful swap. Native runtime acceptance pending.
- `dab2724`, `d99eb47`, `145e9d8`, `9865102`, `1b44ca0`: native Salvage tab with actual player inventory rows, search, condition, item icons, quantity/MAX, queue add/update/remove/clear, batch recovery preview and separate irreversible confirmation. Exact selection and recovery must still match at confirm; ordinary recipe accepts/touch tokens cannot execute while Salvage is active. Only actual ACTI workbench/reloading categories qualify; the Modern Workbench is disabled while Co-op switch is on. Confirmation refuses oversized presentation (over four queued groups or eight recovery rows, or text that exceeds layout); split the selection until full scrollable review is built. No visual/game test, item icon is not a projected model silhouette. Value/category filtering still pending. Repair tab remains disabled.
- Actual ammo family filtering uses loaded weapon NAM0 -> FLST membership, traverses nested lists without cycles, uses real label/EDID, and keeps ambiguously linked ammo variants as singleton groups. Multi-output recipes remain in All ammo families. Existing arrows choose family in Ammo mode; stock categories unchanged elsewhere. No guessed calibers or new variants.
- `4937b03`, `553ad35`: local catalog accepts explicit named material/junk definitions (origin plugin + exact EDID -> resolved numeric winning MISC identity), without any guessed IDs. [Local content authoring matrix](docs/fallout-unfiltered/CRAFTING-LOCAL-PROFILES.md) lists all 25 material keys and 18 approved junk examples; actual content package and profile mappings require local game data. Four additional focused regression tests authored (family uniqueness, explicit batch selection, named schema, confirmation parity); not yet executed.
- Source changes are not a completed release. No local Windows/game execution, actual catalog records, loaded ammo return, complete economy audit, or full UI compatibility validated. Do not enable unsupported destruction or remove other mods. No main merge, no Gunsmith, no TTW or changes to local installation.
