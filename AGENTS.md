# Fallout Unfiltered (WU) — autonomous development handoff

Work on EndZerg/NVForever, branch wu-dev only. Preserve main, upstream, historical Bodycam branches, accepted Bodycam and recoil. The owner approved all 24 design sections and chapter 3 on 2026-12-20. Target one playable native Windows light-overhaul package.

Read in order:
1. docs/WU/CODEX_IMPLEMENTATION.md — complete implementation, testing and package assignment.
2. docs/WU/FIRST_PLAYABLE_ROADMAP.md — approved scope, priorities and release gates.
3. docs/WU/BALLISTICS_DESIGN.md — approved 1.1–1.11.
4. docs/WU/HEALTH_DESIGN.md — approved 2.1–2.13.
5. docs/WU/CODEX_PROGRESS.md — actual historical results and current progress.

Older camera/combat scope and release requirements are historical where superseded. The design-stage no-implementation direction was for the approval phase; this document is the handoff for a subsequent implementation session. Reuse existing native source; prioritize P0 removal of prone/leaning and preservation of Bodycam/recoil, P1 game combat, P2 HP/resistances/healing, P3 compatibility, exact candidate validation and one Windows package. Do not expand deferred systems. Use fictional game data only; no real-world ballistic data. Do not invent final values or unsupported record mappings.

Continue independent engineering, tests, debugging and coherent commits until gates are satisfied or authorized session limits/blockers prevent it. Never claim untested functionality, bypass gates or usage limits, force push, distribute unauthorized assets, expose secrets or change account/billing settings. Follow the detailed reporting and artifact requirements in CODEX_IMPLEMENTATION.md. Stable status requires actual owner gameplay acceptance. This documentation commit does not itself implement or build the game.
