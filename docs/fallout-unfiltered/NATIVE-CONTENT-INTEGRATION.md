# Fallout Unfiltered — native content integration roadmap
Decision: 2026-12-28. User authorizes native engine changes and wants better integration of weapon mods and holographic sights, including enemy loadouts and loot pools. This is a scope decision and proposed technical plan; exact drop rates, faction tiers, content selections and attachment behavior remain unapproved. Baseline v0.10.2 Stable only, PCR English + all DLC, no TTW. Separate clean engine/install/profile/config/saves for co-op.

## Architecture
Prefer engine systems for support, compatibility and distribution rules; weapon data and assets remain modular content packages or locally installed mods, rather than baking every mesh/texture or plugin into Rust. Build an opt-in singleplayer content integration layer, with deterministic IDs and load-order-aware records, validation, and diagnostics. Only redistribute third-party content where license/author permission allows; otherwise use a local importer/manifest and require the original mod. No game assets or mod archives are committed here. Keep upstream and clean multiplayer untouched.

## First candidates (already relevant to modpack)
- Vanilla + DLC, Another Millenia, Another Millenia Gun Add-on, Classic Fallout Weapons Remastered. Exact installed versions and winning records must be audited.
- Holographic sights as actual usable weapon attachments, not merely UI icons; use current native scope/iron-sight rendering and compatible models as a basis. Existing holographic resources are candidates, not permission to redistribute. Native 3D optics, correct aim alignment, reticle, viewmodel, occlusion, first/third-person representation; preserve original animations/kNVSE. No dependence on B42 Optics by default.
- Shared identity mapping with Gunplay recoil profiles and HUD weapon silhouettes.

## Distribution and loot
- Audit native leveled list resolution, NPC inventory generation, equipment selection, weapon mod state, merchant lists and corpse/container loot. Reuse existing distribution features when adequate; engine change only where needed.
- Eligible enemy/NPC archetypes can spawn with compatible added weapons and holographic sights already attached; distribution follows faction, level and equipment plausibility. Do not assign arbitrary incompatible attachments. No guaranteed universal holographics.
- Player can obtain weapons and optics through enemy drops, container loot pools and potentially merchants/crafting; merchant/crafting inclusion and weights are proposed, not final.
- Ensure a defeated enemy's actual equipped weapon/mod state is represented in loot; do not duplicate an attached sight as a separate item unless an explicit detach mechanic requires it. Preserve ammo, weapon condition and quest/unique item restrictions; keep coherent serialization.
- Support clean saves, existing saves, cell reset, respawn and nonduplicating inventory. Use stable plugin-origin/local record identity, resolve overrides correctly, skip missing assets with diagnostics and avoid injecting duplicates if another mod already distributes content.
- Balance rarity and faction access only after auditing all records and presenting proposals to the user. No numeric rates approved.
- Test player/NPC aim, animated weapons, attachment compatibility, actual drop, pickup/equip, save/load, vendor/container lists, missing dependencies and mod removal. Test singleplayer only.

## Implementation order (proposal)
A. Native integration audit and manifest/schema.
B. Weapon record and distribution adapters for installed content; test base weapons before optics.
C. Native holographic attachment support and verified compatibility matrix.
D. Enemy loadouts, loot and persistence.
E. Cross-module Gunplay/HUD integration and regression tests.

Status: design recorded only; no weapons, loot changes or engine implementation committed by this document. Do not merge automatically. HUD 0.1.0 (HP/AP) is the immediate UI priority.
