# Unfiltered Gunplay — Chapter 06: Advanced Weapon Handling, Reload & Animation System

Status: DRAFT, saved at the owner's request. NOT APPROVED; no implementation authorized. All proposed choices below are recommendations, not decisions. Chapters 01–05 remain approved and unchanged.

| Section | Recommended | Proposal |
|---|---|---|
| 6.1 | C | Extend existing handling with modular controller integrated with Weapon State Controller. |
| 6.2 | C | Individual equip/holster profiles, smooth transitions, preserve compatible animations. |
| 6.3 | C | Smooth weapon switching with individual profiles and valid state transitions. |
| 6.4 | C | Modular reload support for standard, partial, empty, sequential, energy and special weapon cases; capability-dependent. |
| 6.5 | C | Select compatible partial/empty animations where available, safe fallback. |
| 6.6 | C | Preserve confirmed progress on interruption only where supported, otherwise original behavior. |
| 6.7 | C | Controlled cancellation; exactly-once inventory mutation, no ammo loss or duplication; safe menu/save/load/switch behavior. |
| 6.8 | C | Retain original ammo inventory, future extension interface only; no physical magazine items by default. |
| 6.9 | C | Action/profile-specific animation blending, bounded to preserve input response. |
| 6.10 | C | Animation events with verified timing fallback, deduplicated action and audio events. |
| 6.11 | C | Short configurable buffer for valid permitted inputs, discard stale actions. |
| 6.12 | C | Optional visual weapon inspect with compatible animations, remappable input, actual condition display. |
| 6.13 | C | Individual handling profiles with mild configurable RPG influence; no duplicated perks. |
| 6.14 | C | Preserve native and compatible external/kNVSE animation formats; no mandatory new format. |
| 6.15 | C | Synchronize existing/modded sounds with animation events, avoid duplicate/stale audio. |
| 6.16 | C | First-person priority and safe third-person/Bodycam/Pip-Boy compatibility; preserve NPCs/VATS. |
| 6.17 | C | Modern, Competitive, Tactical, Hybrid profiles with overrides; Classic original behavior, Custom configurable. |
| 6.18 | C | UCM basic/advanced and per-weapon configuration, safe reset. |
| 6.19 | C | Extend shared Inspector with actual animation state, events, log/export. |
| 6.20 | C | Compile/lint, regression, Windows build, actual game testing of state transitions, ammo consistency, animation/audio events, inputs, mod compatibility, FPS, save/load, Classic and ADS/recoil regressions. |
| 6.21 | B | Sequential audit → core → equip/holster/switch → reload → blending/events → buffer/interruptions → inspection/audio → UCM/presets → compatibility/stabilization. |

Illustrations and numerical example settings are nonbinding. No complete animation replacement, mandatory external animations or physical magazine system proposed. Chapter 07 (Native Combat Extensions: Weapon Bash, Quick Throw & Selective Fire) is not yet designed/approved in detail. Resume by reviewing and explicitly approving Chapter 06.
