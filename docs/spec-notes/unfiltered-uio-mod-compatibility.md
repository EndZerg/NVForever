# Unfiltered UIO Compatibility 0.7.0 — Mod Compatibility

Base NVForever v0.10.2 5a3073b295de50c9d388046b5c1c910f7065e4be; parent 0.6.0 3c19cad97ad68c0eaab3bab35151267cc97a054f. Single-player non-TTW profile. No main merge or version bump. User-approved UI/HUD selection, not an installed inventory. Only UIO 2.30 archive is available in conversation; actual mod archives, selected FOMOD variants, MO2 modlist/plugins/loadorder and game are unavailable. Do not copy mod assets or scripts. Upstream notes are historical evidence, not new installed-profile tests.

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
