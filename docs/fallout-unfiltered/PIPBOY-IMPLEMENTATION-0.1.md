# Unfiltered Pip-Boy 0.1.0 — offline milestone
Target **exact stable NVForever v0.10.2**. Prior design and audit remain binding. Source prototype only; no native wrist replacement or game validation.

## API decisions
- [Tagged Luau declarations](https://github.com/LootJunkieAzza/NVForever/blob/v0.10.2/crates/fnv-codemod/assets/nvforever.d.luau): inventory.items exposes InventoryStack {item,count}; forms exposes resolve/by_editor_id/value (value here is form wrapper, not price). actors.get_av/get_base_av available. Do not guess missing getters. [WIT 0.1 forms](https://github.com/LootJunkieAzza/NVForever/blob/v0.10.2/crates/nvforever-codemod/wit-v02/deps/api-0.1.0/world.wit#L42-L54) has metadata interfaces (name/value/weight/form-type); evaluate a compiled read-only component later. No game.write permission or script.call in this preview.
- [Tagged UI showcase](https://github.com/LootJunkieAzza/NVForever/blob/v0.10.2/examples/codemods/cyberware-loadout-ui/main.luau) demonstrates grid, tabs, lists, and on_event_v03 payload. Preview tolerates both documented callback shapes, filters panel key. API 0.3 sufficient; 0.4 adds no needed wrist target.
- [UI limits](https://github.com/LootJunkieAzza/NVForever/blob/v0.10.2/crates/fnv-codemod/src/phase3f.rs#L11-L32): 128 list items, 128 widgets/panel, 8 tabs. One panel, five tabs, page size 40. Native game controls remain available outside the preview.

## Implemented
Independent amber panel, opt-in config, read-only STATUS current/base HP/AP and SPECIAL, schematic, aggregate inventory page/search/selection/sort (name/form ID and quantity), per-category preferences. DATA/MAP/RADIO are informational placeholders. Pure model also supports metadata-backed categories and advanced sort keys (damage/condition/DPS/value per weight/etc.) when actual provider verified; no runtime claim for these. Native route table is planning/model only, not a dispatcher. XML validator checks 27 known names (10 stats, 4 inventory, 13 map); accepts no DTD and refuses unresolved includes. Name checks only, no claim of full native path coverage or semantic validation.

## Executed locally
Lua 5.4 through liblua5.4.so.0:
PASS: model routes, sorting, unknowns, pagination, read-only panel, events, failures, cleanup
Python unittest: 4 tests passed (present/missing/malformed/false-text-match; includes and DTD rejected). Python tomllib: manifest/config parsed, no game.write, opt-in default false.
Local tested Git blob SHA-1:
- model.luau a59ecd692a9b0c01cafd02cebe00e33df9bb489b
- main.luau fe68c69055650c9f179e95a61d99d75a2a98c838
- tests/mock.lua 4165aa0f3c753729cd9e5ca42e72f8cf136d974d
- validate_xml.py 775ef6826cfe917dccd070dad225bea77bd66d67
- tests/test_xml.py 847f6f7d9ec769e9f82c8ea441ca19fd786e8f79
- codemod.toml 1d9c5cd8d9ab59c8da23c54855d767e1bbcdc5f5
- config.toml 69999e8d2fd5656fa67c160dae7352a262e3539f

## Next gates
1. Exact stable fnvtool and bundled Luau validation, event shape and modal cleanup, keyboard/controller, visual scaling. Failed panel destroy currently blocks rebuilding; restart/removal is fallback. No actual game tests.
2. Read-only metadata bridge via supported compiled Wasm forms getters; verify actual actor-value identifiers, limits and unknown handling. No instance mutations.
3. Obtain local resolved native XML through user's installation when available; expand includes using actual source tree, validate complete writer/input contracts, build independently authored minimal layout preserving IDs and native controls. Confirm wrist texture. Never redistribute original game assets.
4. Only after native routing and data proven: actual five-tab wrist redesign, detailed limb/effects/skills, item instance actions, quests/map/radio. No extra service POI, no engine patch without approval. Existing UI mods retained.
