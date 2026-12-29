# Unfiltered Gunplay — Chapter 02: Weapon Framework, ADS & Alignment

Status: APPROVED by project owner; all sections 2.1–2.15 variant C, no objections. Design only. Base and project boundaries remain those of Chapter 01. No code changes, no automatic main merge.

| Section | Approved | Binding design |
|---|---|---|
| 2.1 | C | Extend existing weapon systems through a common native framework; identity, model/skeleton, animation, ADS, camera, attachment, state and compatibility interfaces. Avoid unnecessary rewrites. |
| 2.2 | C | Hierarchical state controller with controlled concurrent actions (e.g. firing while aiming), explicit conflict arbitration. Bash and Quick Throw remain future interfaces. |
| 2.3 | C | Automatic model alignment from validated model/skeleton/animation data, individual exceptions. Derive each frame from current base pose, not prior modified pose. Diagnose reported ADS displacement before changing recoil. |
| 2.4 | C | Architecture for iron sights, reflex, holographic, low/high magnification, energy weapon, legacy and custom ADS modes. Advanced optics rendering deferred to separate chapter. |
| 2.5 | C | Smooth reversible ADS transitions, individual weapon profiles and UCM adjustments; coordinate camera and animation, prevent discontinuities. |
| 2.6 | C | In-game visual calibration tool for position and rotation on three axes, persistent per-weapon profile, reset; no changes to damage or other combat statistics. |
| 2.7 | C | Independent world FOV, viewmodel FOV, ADS FOV, scope FOV, camera position and effects, coordinated to preserve visual alignment. |
| 2.8 | C | Preserve existing vanilla/modded animations with controlled corrections. Prevent double alignment for already aligned kNVSE poses. Exact transform composition subject to audit. |
| 2.9 | C | Refresh profiles when supported attachments/model variants change; optics, suppressors, magazines, stocks, lasers and other supported modifications. Gunsmith remains paused; integration interface only. |
| 2.10 | C | Load-order-independent identity using origin plugin + local FormID, EditorID as auxiliary, category fallback, model/attachment variant and player override. Avoid ambiguous matches. |
| 2.11 | C | Adaptive visual clipping protection based on model/animation, preserving animation quality; avoid intrusive correction. |
| 2.12 | C | Per-weapon fallback: validated dedicated profile, validated automatic alignment, compatible legacy pose/aim, safe baseline with diagnostic. One incompatible asset must not disable whole framework. |
| 2.13 | C | Weapon Inspector in UCM, actual measured diagnostics, logs and exportable report. Do not treat illustrative report as test data. |
| 2.14 | C | First-person priority, safe third-person behavior, preserve VATS, Bodycam compatibility, no residual effects in Pip-Boy/dialogue. No redesign of VATS in this stage. |
| 2.15 | C | Compile, regression tests, Windows build, actual in-game validation. Repeated ADS, rapid HIP/ADS, reload, equip, attachment changes, save/load, FOV, 30/60/144 FPS, vanilla+DLC, Another Millenia, kNVSE packs. |

Notes: numerical ranges and diagrams are working illustrations only, not final tuning or completed tests. Root cause of reported ADS issue is not verified. No mandatory external dependencies for native framework. Preserve content mods and existing animations where compatible. UI stage first; ADS stability gate before new recoil; do not merge main. Next: Chapter 03 — Advanced Recoil & Spray Patterns.
