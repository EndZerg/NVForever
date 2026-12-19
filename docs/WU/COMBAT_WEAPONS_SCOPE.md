# WU Package 02 — Combat & Weapons

> **Scope update — 2026-12-20:** Ballistics and health are the active core. Focus, specialization progression, medical hooks as a separate task, movement fixes and broader features do not block the first playable build. Preserve earlier work but do not activate non-core experiments by default.
> [First playable roadmap](FIRST_PLAYABLE_ROADMAP.md) is authoritative for the next release. The material below is retained as historical design and implementation evidence; superseded gates are not active requirements.
Approved scope 2026-12-10. Combined delivery with the fixes to package 01. Preserve accepted recoil. Native NVForever fork, wu-dev, singleplayer first.

## Recovered user decisions (design constraints, not implementation claims)
- Human / Pure Human / Revenant max HP 250; Ghoul and Cyborg may exceed through mutations or implants. No automatic level-based health growth, no difficulty-based enemy HP increases.
- Deathclaw 1000 HP; Super Mutant/Nightkin 375–600; Behemoth 900–1300. Other creature and ordinary NPC tables are not fully recovered. Do not invent final values or hardcode missing race mapping.
- **Ammunition is the authoritative source of firearm base damage (user reaffirmed 2026-12-10).** Resolve the actually fired AMMO record and its type/caliber; do not derive base damage from the WEAP record or multiply a weapon's base damage by an ammo factor as a substitute. Same ammunition has the same nominal base damage in different guns; handling, rate, accuracy, range and reliability can differ. Do not silently substitute vanilla weapon damage for missing WU ammo data: report unresolved entries and keep the new policy disabled until coverage is verified. Ordinary weapon skill and shooter level do not increase base damage. Same policy for player and NPC. DT can fully stop a hit; DR reduces residual damage. Ammo controls penetration. Preserve explicitly approved conditional effects separately from ammunition base damage. Exact numeric table and any barrel-length modifier remain to be recovered and verified; no invented final values.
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

## Ammunition implementation acceptance
- [ ] Every supported firearm resolves actual loaded ammo at firing, including NPCs, alternate ammo, pellet count and ammo changes. Carry that ammo's damage definition through projectile lifetime; switching weapons or ammunition cannot alter a shot already in flight.
- [ ] Identical ammo in distinct weapons yields identical nominal damage, regardless of WEAP damage and ordinary skill. Ammo changes may change damage/penetration. Recoil and handling remain weapon-specific.
- [ ] No weapon damage fallback disguised as WU ammo damage. Unknown mod ammo needs an explicit mapping/diagnostic and an approved compatibility policy before activating WU damage rules.
- [ ] Distinguish melee/unarmed, explosive payloads and energy ammunition from ordinary firearm calculation. Do not apply a firearm rule to these without their approved definitions.

## Implementation checkpoint — ammunition-owned core
- Added a standalone pure game-damage module, immutable per-round snapshot type, explicit EDID-to-profile parser with duplicate/invalid checks, missing-record report, pellet split and zero-floor DT/DR math. Added native `Damage` adapter with no firearm weapon/skill/level/perk/critical/sneak/condition damage modifiers. Synthetic test fixtures are not balance values. The native engine already carries actual ammo identity in projectile `By.ammo`; the next integration must resolve the snapshot at launch and carry it to every hit path. No runtime switch or fallback to WEAP damage is introduced by this checkpoint. Exact HP table is not recovered (the caliber ratings were only 1–10), and numerical penetration mapping is provisional. No build/test execution yet.

The current native policy reads `WU_AMMO_TABLE`. Each TSV row contains an exact
AMMO editor ID, nominal game HP per round, and DT reduction in game points.
Coverage includes alternate AMMO records for supported loaded ballistic launch
chains. Missing or ambiguous records fail admission. NPC shots from normal
combat need compatible carried ammo. Scripted fire can still create an
explicitly requested projectile. Finite NPC ammo consumption belongs to the
later combat AI work.

A WU missile may resume after a native armor-passing hit that applied positive
damage to a living NPC. The same projectile reference and remaining range are
used for up to three passes. Each actor is hit at most once. A fourth actor,
a solid surface or an explosive projectile ends continuation. The nominal
damage of the launch snapshot still applies at each new hit because no
per-pass damage reduction has been approved.

## Experimental frag and dynamite cover

`WU_BLAST_COVER=1` selects the shared native cover calculation for actor hits from
the base game's frag grenade and dynamite. The nominal damage at the center is
150 HP. It falls to zero at the blast radius and scales by the share of body
samples visible through solid cover. The normal script, armor, and limb handling
still runs on reached actors. Use `WU_EQUAL_DAMAGE=1` when testing without the
difficulty damage multipliers. This switch leaves other explosion records and
damage to destructible objects on their existing paths.

## Provisional manual Focus

Set `WU_FOCUS` to three comma-separated numbers for an experimental playtest.
They specify the world time scale (strictly between 0 and 1), real seconds
of Bullet Time starting with full Focus, and real seconds to recharge from
empty. The existing rebindable VATS control toggles Bullet Time without
selecting targets or consuming AP. Focus recovers during ordinary gameplay.
Controller aim assistance is suspended while Bullet Time is active.
Menus, script locks, death and travel cancel the active effect. Focus is
session state and its values require tuning and acceptance.

## Exact health mapping and injury data

`WU_HEALTH_TABLE` takes TSV rows with `actor` or `race`, an exact editor ID,
and maximum base HP. Every row must resolve to one record of the matching
type in the loaded world. The actor mapping takes precedence over the live
race. Mapped health does not grow with level. Protected actors retain native
health and scripts continue to use native actor values.

Native hit results carry the actual health loss and condition points lost
alongside the attacker, weapon, projectile and body part. The engine includes
applied blast limb damage in this outcome. The result is available to future
medical code through the same hit path for players and NPCs.

## Provisional weapon specialization

`WU_SPECIALIZATION_TABLE` takes TSV rows with an exact actor base editor ID,
an exact weapon editor ID, and a spread factor greater than zero and at
most one. A matched pair scales the actor's contribution to its regular
shot cone. The player crosshair uses the same contribution. The weapon's
minimum spread, the accepted recoil system and all damage calculations keep
their native inputs. No specialization awards, progression or balance data
are assigned by the engine.
