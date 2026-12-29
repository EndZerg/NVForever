# Unfiltered Gunplay — Chapter 04: Advanced Gun Sway, Weapon Inertia & Movement

Status: APPROVED by project owner; 4.1–4.17 C, 4.18 B, no objections. Design only. Chapters 01–03 remain binding; NVForever 0.10.2 Stable SP, no TTW, no mandatory external dependencies. UI first, ADS stability before recoil/motion. No source changes or main merge.

| Section | Variant | Approved design |
|---|---|---|
| 4.1 | C | Modular weapon motion controller with one final transform composer coordinating base animation, ADS, recoil, idle sway, breathing, turn/movement inertia, bob, sprint and airborne motion. |
| 4.2 | C | Smooth configurable idle sway per profile; primarily visual and unobtrusive. |
| 4.3 | C | Dynamic weapon inertia with individual profiles, separate axes, follow/return and damping; preserve raw camera input. Reuse existing spring system if audit validates it, no duplicate solver. |
| 4.4 | C | Independent HIP/ADS intensity for each module; previous 100% HIP/5% ADS reference is a test profile only, not final tuning or recoil multiplier. |
| 4.5 | C | Handling profiles informed by available game data, safe category defaults and per-weapon correction; inventory weight alone is not authoritative. |
| 4.6 | C | Visual response to game locomotion, direction changes and acceleration; no movement-speed or mechanical penalty changes. |
| 4.7 | C | Dynamic movement bob synchronized with movement and animation/step phase where available; no unrelated free-running loop. |
| 4.8 | C | Preserve native sprint animation and add controlled visual corrections for start, loop, stop, ADS transition, interruptions and equip reset; no change to AP or sprint gameplay rules. |
| 4.9 | C | Smooth bounded jump/fall/landing/recovery response to character state; no excessive displacement or delayed control. |
| 4.10 | C | Configurable stance/movement profiles with smooth transitions for standing, crouch, walk, run, sprint, airborne; no leaning or new stances. |
| 4.11 | C | Separate breathing visual module linked to existing Hold Breath state, preserve current gameplay rules, avoid duplicate optics motion. |
| 4.12 | C | Separate camera and weapon motion controls; Reduced Motion comfort option, independent bob/roll/landing shake, no artificial mouse lag. |
| 4.13 | C | Distinct Modern, Competitive, Tactical and Hybrid motion defaults, independent user overrides; Classic original engine behavior; Custom configurable. |
| 4.14 | C | UCM basic/advanced and per-weapon motion settings: axes, amplitude, speed, damping, HIP/ADS, comfort, reset. Mockup values not final. |
| 4.15 | C | State-aware conflict arbitration, no duplicate alignment/recoil, preserve reload, reset equip/load, future bash/quick throw hooks only, safe Pip-Boy/VATS behavior. |
| 4.16 | C | Extend shared Weapon Inspector with live motion diagnostics, log and export, no separate competing inspector. |
| 4.17 | C | Automated regression, compile/lint, Windows build, actual in-game validation; FPS 30/60/144, turns, settle, HIP/ADS, sprint/jump, reload, preset change, zero effect intensity, Classic baseline, mod fallback, Reduced Motion. |
| 4.18 | B | Sequential Motion Core → inertia → idle/breathing → HIP/ADS → bob → sprint/jump/landing → Modern then other presets → compatibility/stabilization; configuration and diagnostics available during stages. |

All mockup values, graphs and examples are illustrative, not final tuning or completed tests. No locomotion overhaul, no leaning, no new Hold Breath gameplay rules, no Gunsmith implementation. Existing external content mods remain supported subject to validation. No implementation authorized during design phase. Next: Chapter 05 — Accuracy, Spread, Bloom & RPG Stat Integration.
