# Unfiltered Gunplay — Chapter 05: Accuracy, Spread, Bloom & RPG Stat Integration

Status: APPROVED by project owner; 5.1–5.19 C, 5.20 B, no objections. Design only. Chapters 01–04 remain binding. NVForever 0.10.2 Stable SP, PCR English all DLC, no TTW, no mandatory external dependencies. UI first; ADS and recoil stability before accuracy changes. No source changes or main merge.

| Section | Variant | Approved design |
|---|---|---|
| 5.1 | C | Modular accuracy resolver: base accuracy, dynamic spread, bloom, condition, skills, SPECIAL, perks/effects, movement/stance, no duplicate legacy/new modifiers. |
| 5.2 | C | Player skill with mild character-stat influence, no automatic aiming. |
| 5.3 | C | Use actual weapon record accuracy with individual corrections and automatic content-mod fallback. |
| 5.4 | C | Individual HIP/ADS spread profiles per weapon and preset. |
| 5.5 | C | Configurable bloom, including off; implementation only after recoil stabilization. |
| 5.6 | C | First shot after settling uses base accuracy without residual bloom; no universal absolute accuracy guarantee. |
| 5.7 | C | Mild combination of accuracy and handling influences from Guns/Energy Weapons; retain separate Explosives and Repair semantics, melee/unarmed out of scope; no double skill requirement penalties. |
| 5.8 | C | Mild configurable SPECIAL integration: STR handling, PER accuracy, END existing fatigue effects, AGI handling/allowed animation effects; no new direct CHA/INT effects; LCK retains existing critical rules. |
| 5.9 | C | Global RPG influence slider plus individual controls; zero disables new modifiers, not all original RPG mechanics. |
| 5.10 | C | Preserve vanilla/DLC perks, actual chems and effects, modded perks where supported; no duplicate application or critical overhaul. |
| 5.11 | C | Mild configurable weapon-condition influence with bounded effects; preserve wear, damage, repair and existing malfunction rules; separate approval for overhaul. |
| 5.12 | C | Retain existing limb/character effects with limited integration, no duplicate penalties or automatic low-HP penalty. Hardcore effects only if enabled; survival optional. |
| 5.13 | C | Configurable movement/stance accuracy profiles; preserve sprint rules; visual motion does not independently add mechanical spread. |
| 5.14 | C | Dynamic/static/dot/off crosshair options, dynamic display reads actual resolved game spread, integrated with native HUD. |
| 5.15 | C | Modern, Competitive, Tactical, Hybrid accuracy defaults with independent overrides; Classic original behavior, Custom configurable. |
| 5.16 | C | Player-first accuracy changes with safe third-person compatibility; preserve NPC, companion, VATS and scripted attack behavior. |
| 5.17 | C | UCM basic/advanced and per-weapon configuration, safe return to baseline. |
| 5.18 | C | Extend shared Inspector with live modifier breakdown, logging/export and duplicate-effect diagnosis. |
| 5.19 | C | Automated regression, compile/lint, Windows and actual in-game validation of base accuracy, bloom, HIP/ADS, stats, perks, mod fallback, Hardcore off, Classic, NPC/VATS, isolated RNG; no changes to ballistics or HP. |
| 5.20 | B | Sequential audit → core → spread/bloom → RPG integration → condition → HUD/UCM → Modern then other presets → compatibility/stabilization. |

All mockup values and examples are illustrative, not final balance or test results. Preserve separate Light Overhaul ballistics/HP scope, no leaning, Gunsmith paused. No implementation authorized during design phase. Do not remove external dependencies until validated replacement. Next: Chapter 06 — Advanced Weapon Handling, Reload & Animation System.
