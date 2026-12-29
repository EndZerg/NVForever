# Unfiltered Gunplay — Chapter 03: Advanced Recoil & Spray Patterns

Status: APPROVED by project owner; 3.1–3.15 C, 3.16 B, no objections. Design only. Chapter 01 and 02 remain binding; NVForever 0.10.2 Stable SP, no TTW, no mandatory external dependencies. UI first, ADS stability gate before recoil. No source changes or main merge.

| Section | Variant | Approved design |
|---|---|---|
| 3.1 | C | Modular camera, visual weapon, pattern, recovery and existing spread/bloom components under common event ownership; exactly one effect set per confirmed in-game shot. |
| 3.2 | C | Separate camera axes, intensity, effect curve and configurable variability. |
| 3.3 | C | Preserve animation recoil and combine with procedural visual effects only where compatible; prevent double application; independent model settling. |
| 3.4 | C | Individual virtual weapon profiles support all approved pattern algorithm families; automatic fallback for unprofiled weapons. Modern, Competitive, Tactical and Hybrid are original game-inspired profiles, not extracted or exact replicas. |
| 3.5 | C | Event-driven pattern lifecycle with preset configuration; confirmed shot advances; dry fire or failed shot does not; configurable short/long pause and reset boundaries, equip/reload/load safety. |
| 3.6 | C | Independent visual and camera recovery; automatic, partial and manual options; do not fight active player camera input. |
| 3.7 | C | Configurable effect smoothing per preset, no input delay or manipulation of raw mouse response. |
| 3.8 | C | Independent HIP and ADS settings for each effect; prior experimental 5% ADS sway is a working reference only, not a final value. |
| 3.9 | C | Preserve baseline spread and bloom during recoil work; defer accuracy, RPG-stat effects, ballistics and damage changes to separate approval and testing. |
| 3.10 | C | Configurable virtual recoil variability with reproducible tests and isolated random state; no change to unrelated RPG random outcomes. |
| 3.11 | C | Automatic category profiles, dedicated profiles and per-weapon player override; recoil, visuals, patterns, recovery, HIP/ADS, smoothing, animation compatibility and calibration. Earlier 210 working profiles require an audit before import; not verified. |
| 3.12 | C | Shared core with mode-aware confirmed fire events; semi, burst, automatic, energy weapons and individual special/charge compatibility. Selective Fire mechanics deferred. |
| 3.13 | C | Basic and advanced native UCM configuration, presets, independent pattern overrides, reset and per-module controls; Classic uses original baseline. |
| 3.14 | C | Recoil Inspector with real diagnostics, logs and export; illustrative UI not measured data. |
| 3.15 | C | Sequential preset verification: event uniqueness, reproducibility, 30/60/144 FPS, lifecycle reset, HIP/ADS, animation compatibility, unchanged spread/ballistics, Classic fallback, compile/lint/regression, Windows and actual in-game validation. |
| 3.16 | B | Core → Modern → Modern stabilization → Competitive → Tactical/Hybrid → Custom/UCM completion → content compatibility pass; basic config, Classic fallback and diagnostics available from first stage. |

All mockup values and diagrams are illustrative, not final tuning or actual results. No changes to recoil, ballistics, damage, scripts or assets authorized during design phase. No leaning; Gunsmith remains paused. Do not remove content mods or external dependencies before validated replacements. Next: Chapter 04 — Advanced Gun Sway, Weapon Inertia & Movement.
