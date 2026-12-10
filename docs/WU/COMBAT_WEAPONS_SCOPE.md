# WU Package 02 — Combat & Weapons
Approved scope 2026-12-10. Combined delivery with the fixes to package 01. Preserve accepted recoil. Native NVForever fork, wu-dev, singleplayer first.

## Recovered user decisions (design constraints, not implementation claims)
- Human / Pure Human / Revenant max HP 250; Ghoul and Cyborg may exceed through mutations or implants. No automatic level-based health growth, no difficulty-based enemy HP increases.
- Deathclaw 1000 HP; Super Mutant/Nightkin 375–600; Behemoth 900–1300. Other creature and ordinary NPC tables are not fully recovered. Do not invent final values or hardcode missing race mapping.
- Firearm damage determined by caliber/ammunition, not skill or shooter level. Same rules for player and NPC. DT can fully stop a hit; DR reduces residual damage. Ammo controls penetration. Preserve real equipment and conditional effects separately from base damage.
- Projectile stops on solid terrain/objects; no terrain/object penetration or ricochet. At most three NPC penetrations. Do not confuse actor penetration with armor DT.
- Grenade/dynamite damage target approximately 150; full solid cover or sufficient distance gives zero, partial cover reduces damage.
- Bleeding is part of future Medical System. Define shared hit/injury event contract in Combat; don't implement a second independent medical system.
- Manual Bullet Time replaces VATS, no auto aim or VATS bonuses; separate Focus resource, not native AP. Exact Focus costs/duration and all ammo/weapon tables remain to reconcile.
- Weapon specialization affects handling, not generic base damage from ordinary skill level. Keep existing accepted recoil.

## Native integration inventory
- crates/fnv-combat/src/damage.rs: shared damage math; inspect formulas and preserve disabled-mode behavior.
- crates/fnv-combat/src/projectile.rs: shared projectile collision and lifecycle.
- engine/nvf-play/src/combat.rs: native body-zone armor, weapon/ammo stats, hit and explosion dispatch.
- crates/fnv-game/src/combat.rs: native max health, hit and limb health application.
- engine/nvf-play/src/vats_mode.rs and native time-scale ownership: inspect before replacing VATS.
- Native hit volumes, limb damage and dismemberment already exist; extend, not duplicate.
- Difficulty should change AI capability later, not HP or base weapon damage.

## Delivery gate
- [ ] Reconcile exact remaining health and damage tables and ammo categories.
- [ ] Implement shared optional WU damage/armor/projectile policy with tests, not separate player/NPC formulas.
- [ ] Integrate actor health policy consistently across load/spawn/level/difficulty; preserve saves and quest actor semantics.
- [ ] Extend existing zone hits, explosion cover, ammo penetration; preserve native script events.
- [ ] Establish medical hit event interface and weapon handling specialization hooks.
- [ ] Integrate manual Focus/Bullet Time with native time ownership and no auto-target.
- [ ] Complete package 01 fixes (Prone admission, Q/E/C native bindings and conflicts, moving Lean, low Vault).
- [ ] Verify all together, one combined Windows test artifact, then user gameplay acceptance.
