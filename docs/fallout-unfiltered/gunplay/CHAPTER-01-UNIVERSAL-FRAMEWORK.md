# Unfiltered Gunplay — Chapter 01: Universal Gunplay Framework & Gunplay Presets

Status: APPROVED by project owner; design only, no implementation authorization in this change.
Base: NVForever 0.10.2 Stable (5a3073b295de50c9d388046b5c1c910f7065e4be), English PCR, all DLC, singleplayer, no TTW. Existing experimental 0.1.0 remains unverified; this specification supersedes conflicting prototype design choices, not its source code. UI development first; staged implementation later. No automatic main merge. No mandatory external dependencies for native gunplay.

| Section | Approved | Binding design |
|---|---|---|
| 1.1 | B | Single modular native framework with multiple profiles, not multiple independent engines. |
| 1.2 | B | Modern (MW-inspired), Competitive (CS:GO-inspired), Tactical (Tarkov-inspired), Hybrid (Battlefield-inspired), Classic (NVForever baseline), Custom. Original game-design-inspired profiles, no copied assets or claim of exact reproduction. |
| 1.3 | B | Independent spray-pattern override; optional independent recovery override. Classic bypasses overrides to preserve baseline. |
| 1.4 | C | Support authored deterministic, procedural and combined virtual recoil patterns. |
| 1.5 | C | Automatic category fallback, dedicated weapon profiles, per-weapon player override in ascending precedence. |
| 1.6 | C | Separate camera recoil, visual pitch/yaw/roll/kickback, spread/bloom and recovery. No double application to virtual projectile direction. |
| 1.7 | C | Configurable automatic, partial or manual camera recovery; independent visual settling. |
| 1.8 | C | Mild configurable RPG-stat influence, exact formulas reserved for later chapter. |
| 1.9 | C | ADS alignment repair, diagnostics and individual calibration; safe fallback for unsupported assets; root cause of user's reported misalignment unconfirmed. |
| 1.10 | C | UCM presets plus basic and advanced settings, separate module toggles; disabled module restores appropriate baseline. |
| 1.11 | C | Modular subsystems with shared weapon state; future interface hooks for bash, quick throw, selective fire, optics, hold breath, reload, malfunctions, Gunsmith, Bodycam and localized damage, not approval of implementation of those features. |
| 1.12 | C | Automatic compatibility plus individual exceptions; content mods retained; external mechanical overrides must not run concurrently with their native replacements. kNVSE packs subject to validation. |
| 1.13 | C | Safe deferred application of settings at action boundary, persistent native configuration. |
| 1.14 | B | Stage implementation and validation: fix ADS first, stabilize Modern first, then other presets. Frame-rate invariance, no accumulated model drift, lifecycle reset, deterministic regression tests, compile/lint/Windows build then actual game verification. |
| 1.15 | A | Modern is the default target preset; Classic remains a reversible baseline. |

Notes: no objections. Diagrams and numerical values in proposal were illustrative only; not final balancing or actual test results. No leaning; Gunsmith remains paused. Do not remove content mods or dependencies until replacement is verified. Implementation scope is frozen during this design phase. Existing experimental branch stays separate from main and clean co-op. Next: Chapter 02 — Weapon Framework, ADS & Alignment.
