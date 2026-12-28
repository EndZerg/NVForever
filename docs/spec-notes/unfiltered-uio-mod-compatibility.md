# Unfiltered UIO Compatibility 0.7.0 — Mod Compatibility

Base NVForever v0.10.2 5a3073b295de50c9d388046b5c1c910f7065e4be; parent 0.6.0 3c19cad97ad68c0eaab3bab35151267cc97a054f. Single-player non-TTW profile. No main merge or version bump. User-approved UI/HUD selection, not an installed inventory. Only UIO 2.30 archive is available in conversation; actual mod archives, selected FOMOD variants and game are unavailable. A recent MO2 inventory was subsequently located in the user's file library; see snapshot below. Do not copy mod assets or scripts. Upstream notes are historical evidence, not new installed-profile tests.

## Mod evidence matrix

| Mod | Evidence and priority checks | Current verdict |
| --- | --- | --- |
| Vanilla UI Plus | https://www.moddb.com/mods/vanilla-ui-plus/news/vanilla-ui-plus-changelog ; v0.10.2 menu-xml.md section 7, pipboy.md: VUI+ traits, built-in detection, legacy XML, menu placement | Partial upstream evidence; check winning menus, globals and actual glyph layout |
| Mojave Modern UI (Early Release) | https://www.nexusmods.com/newvegas/mods/100543 ; public description identifies configurable HUD, MCM, NVSE, menus and UIO assets | Unverified; audit HUD/StartMenu injections, script/API requirements and HUD ownership before enabling alongside other HUD replacers |
| The Mod Configuration Menu | https://www.nexusmods.com/newvegas/mods/42507 ; upstream mcm.md and UIO duplicate tests; original docs require one MCM include | Partial upstream evidence; check native MCM path vs installed ESP/scripts; never blindly duplicate/disable plugin |
| MCM BugFix 2 | same MCM file page https://www.nexusmods.com/newvegas/mods/42507?tab=files ; exact installed archive unknown | Unverified variant; inspect overwrites of MCM XML and version check |
| MCM Extender | upstream mcm.md, mcm-rgb-integer-consumers.md and observer-checks/8809-mcm-extender-json-schema.md | Partial upstream evidence; RGB ops, JSON menu discovery, callbacks, search and input; JSON schema gaps remain |
| ySI – Sorting Ycons | https://www.nexusmods.com/newvegas/mods/74358 and yUI https://www.nexusmods.com/newvegas/mods/74357 ; upstream menu-xml.md section 7, fnv-game UI ySI integration | Partial; native filename/icon integration is not complete yUI DLL parity; check ySI condition and sorting config |
| Consistent Pip-Boy Icons v4 | https://www.nexusmods.com/newvegas/mods/65046 ; author requires scaling-capable UI, optional plugin has extender dependencies | Unverified installed variant, inspect icon assets/texture dimensions and scaling separately |
| PipBoy UI Tweaks – ESPless | https://www.nexusmods.com/newvegas/mods/85343 ; upstream menu-xml.md section 7 documents ySI file condition and 3-line registrations; pipboy.md historical VUI+ profile | Partial; check card layout, optional toggles, scripts and exact version |
| B42 Descriptions | https://www.nexusmods.com/newvegas/mods/68049?tab=docs ; author specifies JohnnyGuitar bLoadEditorIDs, MCM and extender functions | Unverified; UIO cannot substitute for script APIs or item description logic |
| Menu Search | https://www.nexusmods.com/newvegas/mods/81743 ; upstream native-menu-search.md and fnv-game tests | Native feature evidence, not installed mod validation; bMenuSearch must be enabled, check actual prefabs and keyboard focus |
| One HUD 1.3.1 (V2 candidate) | https://www.nexusmods.com/newvegas/mods/44757 ; UIO, xNVSE and MCM configuration | Deferred V2/untested; check visibility ownership and avoid competing HUD controllers with MMUI |
| Unfiltered custom HUD/Pip-Boy | own projects, not treated as installed third-party assets | Separate acceptance, no automatic merge |

## Inspector corrections

[documented: 0.6.0 source] Inspector merges overlay filenames into a deduplicated path list and reads last overlay first; its output does not attribute the winning registration list/include to a layer or reveal hidden lists. The all-menu scan uses menu_files, which includes menus/globals.xml although the globals document is separately read by load_globals and is not a menu. Reported target missing for an enabled but unused registration does not establish a missing target if the selected scan never opens that menu/prefab.

[design] Keep actual loading order unchanged. Report explicit active plugin selection (names, not absolute paths) and per-path source candidates base-first then overlays in priority order, winner last. Include relevant menus XML and UIO text/ini files only; base source reports winning VFS source, not all BSA layers. Overlay index (1-based), name and base source identify provenance without exporting absolute paths or bytes. Show shadowed paths and registration list/include provenance. Label enabled unapplied target-missing outcomes as not observed in scan; retain original reason. Do not infer incompatibility from overlap alone. Exclude globals.xml from menu enumeration; preserve separately reported globals warnings. Add synthetic regression across two overlays with same list name, case-insensitive paths, missing-target scope, no false globals error. No game assets or unauthorized mod code. No new dependencies.

## Acceptance

Run core, fnv-game UI tests, Inspector CLI and renderer at exact revision. For actual modpack, run Inspector with complete active plugins and overlay directories in MO2 priority order; inspect per-mod registrations, then combined profile. User-owned mod archives or exported report needed for per-mod validation. Then in-game menu open/reopen, toggles, 16:9/other aspect ratios, MCM input, HUD ownership, textures, script API errors. Never infer full mod compatibility from synthetic tests.


## Actual profile snapshot

User-provided MO2 exports located in the file library: modlist(6).txt (2026-12-28 10:12:55 UTC) and plugins(4).txt (10:12:58 UTC). The earlier modlist(5).txt (10:11:34 UTC) had MMUI enabled; the newer snapshot has it disabled. This is snapshot evidence, not live access. Enabled UI-related entries: Menu Search, B42 Descriptions aka Pip-Info, PipBoy UI Tweaks - INI, PipBoy UI Tweaks, Consistent Pip-Boy Icons v4, ySI - Sorting Ycons, MCM Extender, Vanilla UI Plus (New Vegas), JIP Improved Recipe Menu, The Weapon Mod Menu, The Mod Configuration Menu Addon, The Mod Configuration Menu. One HUD is absent from this snapshot. MCM BugFix 2 is not separately named; do not identify Addon as BugFix 2 without inspecting files. Plugin list explicitly names The Mod Configuration Menu.esp, The Weapon Mod Menu.esp, JIP Improved Recipe Menu.esp, Vanilla UI Plus.esp and B42Descriptions.esp. No changes to the user's profile. Exact archive contents and selected variants still unavailable.

Additional audit: The Weapon Mod Menu (https://www.nexusmods.com/newvegas/mods/44515) replaces the weapon modification interaction; UIO's changelog explicitly describes WMM compatibility (https://www.nexusmods.com/newvegas/mods/57174). Test inventory/itemmod menu and conflict with PipBoy UI Tweaks. JIP Improved Recipe Menu (https://www.nexusmods.com/newvegas/mods/59638) changes crafting and uses JIP script functionality; test RecipeMenu search, batch craft and input. Both installed in snapshot, neither certified. MCM BugFix 2's file description says grey StartMenu fix (https://www.nexusmods.com/newvegas/mods/42507?tab=files). MCM Extender public description https://www.nexusmods.com/newvegas/mods/93642 confirms JSON menus, Scriptrunner and INI management; native script/API acceptance still required. PipBoy UI Tweaks INI overlay must be included in precedence audit.

## Local read-only inspection handoff

Build the exact 0.7.0 branch: `cargo build -p fnvtool --locked`. Run the resulting fnvtool executable with `ui inspector --data <actual Data directory> --overlay <lowest priority enabled mod folder> ... --overlay <highest priority enabled mod folder> --plugin <first active plugin> ... --repeat 2 --debug`; capture stdout as JSON outside Data. MO2 modlist.txt normally lists high priority first: verify against the active MO2 left-pane priority and reverse if needed. Include enabled dependencies, INI/overwrite layers and all relevant active mods, not just UI mods. Parse active plugin names from the profile, preserving order (star-marked entries when the format uses stars, all listed entries in older unstarred format); do not infer active status from disk. Resolve actual folders, no downloading/installing/reordering automatically. First inspect active combined profile; compare MMUI and oHUD in separate copied profiles only if desired. Inspect shadowed_ui_paths, list_sources/include_sources, observation, warnings, operator use and font metadata. A JSON report is evidence for XML only; attach the report and runtime logs for further patches. No source XML, save data or assets committed.

## Prior CI status

0.3.0 and 0.4.0 renderer jobs have now completed successfully. 0.4.0 job 161647439430: 751 tests passed, including all three Unfiltered font tests; zero failed, 4141 filtered. 0.6.0 core 223 passed; game-source job 161658843696 passed 22 tests; Inspector job 161658843175 passed 2 tests including full synthetic report. 0.5.0 earlier game-source failure was corrected in subsequent runs. Other renderer jobs remained in progress at inspection. No Windows/game verification.


## Validation record (2026-12-28)

[documented: historical CI] 0.3.0 renderer job 161644666442 and 0.5.0 corrected integration revision f88687603725c587c530e765d6db58b843389048 renderer job 161651043258 each passed 751 tests, zero failed, 4141 filtered, all three Unfiltered font tests passed. 0.4.0 renderer likewise passed. The final 0.5.0 and 0.6.0 renderer jobs and some superseded 0.5.0 jobs remained in progress at inspection. No observed compiler errors requiring runtime patch; initial wrong integration test target already corrected.

[documented: 0.7.0] Exact code/workflow revision 16efcfc262e627f897910bceaa6100aae589eb9d, run https://github.com/EndZerg/NVForever/actions/runs/52275380622: job 161662219246 passed 220 unit + 3 integration fnv-ui tests, zero failed, one existing ignored benchmark. Mod audit fixture is a new CLI regression test; Inspector job 161662219117, game-source 161662219255 and renderer 161662219260 remained in progress at inspection. No installed mod XML inspected or runtime compatibility asserted. Notes-only commits do not change Rust sources.
