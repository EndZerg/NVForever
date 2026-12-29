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
