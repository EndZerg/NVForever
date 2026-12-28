# Unfiltered Akimbo — planned native feature
Decision: 2026-12-28. Target: Fallout Unfiltered singleplayer on NVForever v0.10.2 Stable, PCR English + all DLC, no TTW. Approved feature design; implementation and tests pending.

## Eligibility and perk
- Akimbo, one rank. Working requirements: character level 5, Guns 50; no extra SPECIAL or prerequisite perk proposed.
- Unlocks equipping two semiautomatic, self-loading pistols, including two copies of the same model or two different eligible pistols.
- Revolvers, SMGs, rifles, shotguns, melee and mixed firearm/melee combinations are excluded. Fully automatic pistols are undecided and not enabled by default.
- Without the perk, retain the original one-weapon behavior. Do not grant artificial damage bonuses.
- Eligibility must be validated against actual weapon records and animation/asset compatibility, not just display names or the broad one-handed animation category.

## Controls and behavior
- Left mouse button: right-hand pistol. Right mouse button: left-hand pistol. R: reload the two pistols sequentially. Proposed defaults, subject to input conflict testing; preserve remapping and existing single-weapon controls.
- No conventional iron-sight ADS in Akimbo mode.
- Independent weapon instances, magazines, ammunition selection/reserves, condition, firing cycle, jam and recoil per hand. Shared inventory ammo is consumed exactly once; prevent duplication and negative counts.
- Integrate with native Gunplay and the planned weapon HUD; the exact dual-weapon HUD layout is not yet approved.
- Preserve normal weapon switching, holstering, reload interruptions, save/load, and non-Akimbo gameplay. NPC Akimbo is outside the present approved scope.
- Do not silently duplicate a held weapon: require two actual eligible inventory instances.

## Animation and implementation roadmap
- Audit native player rigs, item instance identity, off-hand attachment, firing events and input routing.
- Simple Akimbo (mafph/FNV-SimpleAkimbo, feature/externalAnimationSets) is a candidate animation reference. Previously inspected tree contained 83 KF files; this is not proof of complete coverage or runtime compatibility. Verify exact assets, permissions, first/third-person support, grip placement, independent firing/reload layers, equip/unequip and locomotion.
- Reuse compatible animation resources only with permission or from the user's local installation; implement missing behavior natively, do not redistribute third-party assets without authorization.
- Build a perk-gated native two-hand state, distinct magazine/condition and input handling, then integrate recoil, animations, UI and persistence.
- Test identical/different pistols, mixed eligible ammunition, insufficient ammo, reload/switch/holster interruption, jam, save/load, perk eligibility and excluded weapons. No binary or passing runtime tests claimed here.
- Keep clean co-op install untouched. Integrate with feature/unfiltered-gunplay only after review; no automatic merge.

Status: approved planned function, not implemented. Exact perk metadata and unresolved automatic-pistol eligibility can be finalized during design review.
