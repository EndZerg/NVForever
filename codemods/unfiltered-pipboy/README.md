# Unfiltered Pip-Boy 0.1.0 — opt-in source prototype

**Only NVForever v0.10.2, API 0.3, Luau.** Separate fullscreen-style diagnostic panel, not the physical wrist UI. No engine changes, Nightly, TTW, game assets or gameplay writes. No change to native Pip-Boy or existing UI mods. Not game-validated.

## Implemented
- Amber three-column STATUS and INVENTORY, five top tabs. STATUS samples current/base HP and AP plus SPECIAL by actor-value name; base is not effective maximum. Static schematic; other stats unavailable rather than fictional. Refresh STATUS on tab selection.
- Inventory snapshot from player ID 20, aggregate form ID and count only, 40 rows/page, search, selection, name/form-ID or quantity sorting, both directions, per-category preference. Refresh on tab entry. IDs are ephemeral UI row identities, never gameplay instance IDs.
- Pure model additionally supports supplied real metadata, 12 categories, eight sort keys, unknowns last, zero-weight protection and native page-routing model. These are fixture-tested, NOT live metadata or native routing hooks. Live category Unknown is expected with the minimal Luau inventory contract.
- DATA/MAP/RADIO are clearly marked native-only placeholders, no invented data or actions. Native menu remains the only gameplay interface.
- Read-only XML name-contract subset validator; cannot prove native semantics, hierarchy, includes, actions or compatibility. No game XML shipped.

## Run (only after validating against 0.10.2)
Copy this directory into an isolated Code Mods development folder; run `fnvtool codemod check <folder>` with the exact stable executable. Enable the separate preview in its Code Mods settings (open_preview defaults false). On init or next configuration-triggered tick the modal panel opens; close via CLOSE PREVIEW, then toggle setting off/on to reopen. Runtime callback timing, native modal close/controller and layout remain unverified. If close fails, disable/remove the mod and restart; no writes to native UI or save. Never remove working UI mods based on this prototype. Do not install on co-op profile.

## Offline tests
From this directory:
- `lua tests/mock.lua` (Lua 5.4)
- `python -m unittest discover -s tests -p "test_*.py" -v`
- `python validate_xml.py stats <resolved-xml>` (also inventory/map). Returns 0 only for known name subset present; unresolved or missing is nonzero.
See [implementation audit](../../docs/fallout-unfiltered/PIPBOY-IMPLEMENTATION-0.1.md) for precise evidence and limitations.
