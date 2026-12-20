# Fallout Unfiltered (Wasteland Unfiltered) — first playable milestone

Owner direction and concept closure, 2026-12-20. The project remains Fallout Unfiltered / WU on the NVForever fork; first playable version is a light overhaul, not cancellation of the broader project. All 24 design sections (1.1–1.11, 2.1–2.13) and chapter 3 final integration are approved. Read [BALLISTICS_DESIGN.md](BALLISTICS_DESIGN.md), [HEALTH_DESIGN.md](HEALTH_DESIGN.md) and [CODEX_IMPLEMENTATION.md](CODEX_IMPLEMENTATION.md). They supersede older package 01+02 acceptance gates and earlier unresolved human HP policy. Historical designs remain in Git.

## Chapter 3 — final integration (approved)
| Priority | Scope |
|---|---|
| P0 | Preserve accepted Bodycam and recoil; remove prone and leaning, obsolete controls/settings and unnecessary asset requirements; safely migrate profiles. |
| P1 | Complete approved shared native game ballistics, ammunition profiles, DT/DR, hit zones, shotgun, energy and explosive game effects, NPC parity and compatibility. |
| P2 | Complete HP and resistance profiles for all supported actors; bounded human SPECIAL progression, healing balance and removal of difficulty/level combat-stat inflation. |
| P3 | Verify base game and all official add-ons, MO2/launcher, saves, regressions, performance and exact source; produce one Windows test/playable candidate and obtain gameplay acceptance. |

## Baselines and boundaries
Human base 100 at END 1, proposed +10 HP per additional END, cap 250 including applicable bonuses; no automatic level-up health. All exact approved and provisional fictional game values are in the design files. Deathclaw adult 1000, ordinary Super Mutant/Nightkin 375–600. Behemoth only optional mod compatibility. Do not silently invent final production values or allow missing data to masquerade as validated profiles. Working values can be used as documented provisional configuration for testing, not as evidence of final balance. Use deterministic synthetic game fixtures; no real-world ballistic data.

Preserve accepted Bodycam/recoil and original gameplay outside approved changes. Do not require new movement animation mods. Restore stock defaults where safe (Q Auto Move, E Activate, F Toggle POV for stock layout), without overwriting custom bindings; C no longer invokes prone. Preserve shared infrastructure needed by retained features. Do not delete user-local assets or modify main/upstream/historical Bodycam branches.

## Deferred beyond first playable build
Advanced combat AI, companion overhaul, faction warfare, advanced medicine/bleeding, survival/economy overhauls, race progression, Power Armor overhaul, quick slots, custom difficulties, melee overhaul, manual Focus/Bullet Time, weapon specialization progression, advanced movement/vault, additional content and graphical profile editor. Native AI, VATS, Hardcore and other existing systems remain except explicitly approved combat/HP corrections. Approved energy, explosive, healing and resistance work is now core; older roadmap deferrals do not supersede these approvals. Keep deferred code inactive where outside the core and preserve historical work. Prone/leaning specifically removed; no return without explicit approval.

## Release gate
Follow CODEX_IMPLEMENTATION.md; review actual head/CI, reuse native implementation, implement and test in order, and keep incremental commits. Exact candidate must pass native Linux/Windows checks and relevant regression suites before one combined Windows package. Include source SHA, config, setup notes and known limitations; no unauthorized assets. Verify gameplay on licensed game data, new game and existing-save migration. If required data or tests are unavailable, clearly label the artifact limited/test-only and do not claim readiness. Stable status requires owner gameplay acceptance. Report actual results in CODEX_PROGRESS.md.

This revision closes the concept and prepares implementation; no source code changes, new build or completed gameplay tests are asserted.
