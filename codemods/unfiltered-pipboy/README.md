# Unfiltered Pip-Boy 0.2.0 — opt-in source prototype
Only **NVForever v0.10.2**, API 0.3. The Luau preview remains an independent read-only panel, not wrist rendering. The optional sibling [Rust metadata bridge](../unfiltered-pipboy-metadata/README.md) is source-only; it is not compiled or game-tested. No engine patches, Nightly, game.write or native UI replacement.

## Implemented
Five tabs, amber three-column layout, STATUS current/base HP/AP and SPECIAL, schematic, aggregate inventory. Metadata client requests at most 32 unique forms per call, at most 2048 per snapshot; invalid/missing bridge or reply restores ID/count for the entire snapshot. Base-form name, type, value and weight available through the optional bridge when built and running. Search by displayed name or hex form ID, sort name/quantity/value/weight/value-to-weight, direction and remembered category preference, 40 rows/page, unit or stack display (sorting uses unit values). Known form types classify weapons, apparel, ammo, books, misc and general aid; exact medicine/chems/food/quest flags, condition, damage and DPS remain unavailable. No equipping, dropping or repair from the preview. Native DATA/MAP/RADIO are informational placeholders. All current/base actor values and metadata require host parity tests; no fabricated data.

## Use after validation
Validate the two packages against exact stable 0.10.2. Install the Luau preview separately; open_preview defaults false. If desired, build and enable metadata bridge first (see its README). Enable open_preview in Code Mods settings, close with CLOSE PREVIEW, toggle off/on to reopen. If a modal fails to close, disable/remove and restart. Native UI is untouched.

## Offline tools
`lua tests/mock.lua`, `lua tests/metadata.lua`, `python -m unittest discover -s tests -p "test_*.py" -v`.
`python validate_xml.py inventory resolved.xml` checks the known subset. `python compare_xml.py inventory baseline.xml candidate.xml` (also stats/map) rejects changes to existing resolved tree structure, attributes, protected text and expression traits; permits only literal geometry changes. Neither command modifies files or proves native rendering. Actual XML must come from the user's resolved installation, never bundled original game assets.

See [0.2.0 audit](../../docs/fallout-unfiltered/PIPBOY-IMPLEMENTATION-0.2.md).
