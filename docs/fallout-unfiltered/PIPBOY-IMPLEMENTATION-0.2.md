# Unfiltered Pip-Boy 0.2.0
Exact NVForever stable v0.10.2 only. No Nightly, TTW, engine patches, game assets or gameplay writes. No change to native UI or existing UI mods.

## Verified static contracts
[WIT forms getters](https://github.com/LootJunkieAzza/NVForever/blob/v0.10.2/crates/nvforever-codemod/wit-v02/deps/api-0.1.0/world.wit#L42-L54) expose form-type, name, value, weight. Inventory stack contains form and count only. [SDK v03](https://github.com/LootJunkieAzza/NVForever/blob/v0.10.2/crates/nvforever-codemod/src/v03.rs) reexports the inherited 0.1 bindings plus mod_interop and CodeModV03::on_interop_call. [Tagged interop design](https://github.com/LootJunkieAzza/NVForever/blob/v0.10.2/docs/design/code-mods-0.3.md#L124-L143) explicitly supports synchronous Rust/Luau call-mod, 8192 byte request and response, 128 calls/s, fuel and recursion limits. [Tagged Luau host](https://github.com/LootJunkieAzza/NVForever/blob/v0.10.2/crates/fnv-codemod/luau-host/src/api_v03.rs#L1484-L1496) binds call_mod. The provider requests game.read + interop.export; client adds interop.call, no game.write. API 0.4 adds no useful metadata/wrist binding here. Use 0.3.

## Source and model
New optional Rust/Wasm provider, tag-pinned dependency, validates caller and protocol, batch limit 32, no persistent data. Lua client deduplicates IDs, caps snapshot to 2048, rejects duplicate/unrequested/missing/malformed rows and uses an all-or-nothing fallback. Name UTF-8 hex, blank means unknown; no guessing. Base form type supports coarse categories; no claim of actual instance identity or adjusted barter prices, effective weight, condition, damage or DPS. UI has search by name/hex ID, sorting by 5 supported metrics, both directions, unit vs stack display, selected item details and category preference. DATA/MAP/RADIO native placeholders unchanged.

Native XML integration preparation: original name-subset validator retained, new comparison tool verifies resolved tree structure, node attributes, nongeometry traits and expressions are unchanged, allows only literal x/y/width/height changes. Rejects unresolved includes and DTD. It is not a native XML parser or complete contract checker; no actual native layout applied without original resolved XML. Geometry can still cause overlaps or unusable hit targets. No automatic patching.

## Offline evidence actually executed
Lua 5.4 via liblua5.4.so.0:
- PASS: model routes, sorting, unknowns, pagination, read-only panel, events, failures, cleanup
- PASS metadata-enabled panel sorting, stack totals, categories and form-ID search
- PASS metadata protocol, unknowns, batching, duplicates, zero weight, search and fallback
Python unittest: 10 tests passed (4 previous XML tests and 6 new geometry/structure/ID/entity/expression/order tests). All exit 0. Eight changed local test/source files matched Git blob SHAs after push:
- main.luau 370d8ebff19cf2d8fc24da295a5bac82a67855f3
- model.luau 751e56c52cedba4f1ea417763c2b694c58464afc
- metadata.luau 3eeab25eab3fcec6cf4118c8488ca7c70e18f356
- tests/mock.lua 5e05b69e46845071d60671e4e550e5ea16e28cb8
- tests/metadata.lua 9cd84e98185a19017f05605d33c633ce66e1d329
- codemod.toml 86fe1fb5e90cfa29c4149707d6a6dcf6acbe9d81
- compare_xml.py 27f5cc290756160449b04a41ba347559c77e80b5
- tests/test_compare_xml.py 7edd7b888a7ded2ab0eeab5ebaf389e335d6b6cf

## Explicit blockers
No Rust compiler, cargo, wasm target or network dependency download available in current container; Wasm provider and Rust tests are **uncompiled/unexecuted**. No mod.wasm or Cargo.lock claimed. No actual 0.10.2 fnvtool, bundled host, interop roundtrip, live data or game rendering test performed. Lua tests mock the provider, not the real engine. Build provider and validate both manifests first, check host permission and callback timing, load order, fuel, missing forms, inventory semantics and performance. Then use resolved local XML for minimal geometry proof on actual wrist renderer, preserving native IDs/actions, original controls, radio/map and no extra POI. Keep existing UI mods until parity. No engine modification without approval.
