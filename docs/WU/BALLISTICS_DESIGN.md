# Fallout Unfiltered — Advanced Ballistics design

## Chapter 1.1 — Damage system (approved 2026-12-20)
Owner explicitly approved variant C without objections. The in-game calculation combines ammunition-owned base damage, hit zone, DT, DR and individual enemy-type resistance to game damage types. The same rules apply to the player and NPCs. No automatic damage scaling by level or difficulty, no firearm stealth damage bonus, and ordinary skills affect handling rather than base ammunition damage. Armor can reduce damage to zero; no artificial minimum damage. Exact numeric hit-zone multipliers and resistance mappings remain pending; illustrative values from the discussion are not production balance. This is a design approval, not an implementation or test claim.

## Chapter 1.2 — Standard ammo balance (approved 2026-12-20)
Owner explicitly approved variant B (Unfiltered, 1.0x) without objections and approved rules 1.2.4. The following are approved design baseline values in fictional game HP per standard round, subject to playtesting (not real-world ballistic data):

| Game ammo category | Base DMG |
|---|---:|
| .22 LR | 15 |
| 9mm | 30 |
| .45 Auto | 35 |
| 10mm | 40 |
| .357 Magnum | 45 |
| .44 Magnum | 60 |
| 12.7mm | 65 |
| 5mm | 40 |
| 5.56mm | 50 |
| .308 | 80 |
| .45-70 Gov't | 95 |
| .50 MG | 160 |
| 20 Gauge | 70 |
| 12 Gauge | 100 |

Shotgun values are per shell total, not per pellet; detailed allocation is pending chapter 1.8. Unique weapons and weapon condition do not modify base ammo damage. Preserve existing calibers and their availability; no new calibers for now. Mod weapons use matching existing ammo profiles with explicit verified record identity; no guessed fallback. Special ammo, energy, explosive and other nonstandard records require explicit classification and approval. HP examples and simplified simulation are illustrative only. This records design approval, not implementation or completed tests.

## Chapter 1.3 — Ammo variants (approved 2026-12-20)
Owner approved variant B (Unfiltered Ammo) and rules 1.3.4, without objections. The percentages below are provisional fictional game-balance modifiers, not final tuning or real-world data.

| Existing game profile | Base DMG multiplier | Game property |
|---|---:|---|
| Standard | 100% | General purpose |
| Hollow Point | 130% | DT penalty |
| AP | 90% | DT bonus |
| JHP | 120% | Specialized profile |
| JSP | 115% | Premium general profile |
| JFP | 110% | Specialized profile |
| SWC | 110% | Specialized profile |
| Match | 100% | In-game accuracy bonus |
| +P | 110% | Increased native weapon wear |
| Super | 120% | Increased native weapon wear |
| Surplus | 95% | Cheaper alternative |
| Junk | 85% | Low-quality alternative |
| Plinking | 75% | Cheap training alternative |

Exact DT and actor-passage modifiers are pending chapters 1.5–1.6. Incendiary, explosive, shotgun buckshot/magnum buckshot/slug/flechette/Dragon's Breath/Pulse Slug/Bean Bag/Coin Shot and energy cells require separate game profiles in subsequent chapters. Preserve original crafting, Hand Loader perk, merchant inventory/distribution, ammo switching, and availability. Same damage rules for player and NPC. No new ammo types in the first playable release. Only map combinations that actually exist in verified loaded records; examples are not proof of record availability. Preserve native condition mechanics; condition does not alter base ammo damage. Approval is design-only, no implementation or tests claimed.

## Chapter 1.4 — Projectile speed and physics (approved 2026-12-20)
Owner approved variant B (Advanced Physics) and rules 1.4.1–1.4.5 without objections. Supported ballistic weapons use the native moving-projectile system with game-defined speed and gravity profiles by weapon, travel time, collision with actors and solid scenery, and finite projectile lifetime. No homing, ricochet, solid terrain/object penetration, arbitrary disappearance, or distance-only base damage falloff. Actor passage is governed by chapter 1.5. Store immutable shot properties at launch; switching weapon or ammo must not change an in-flight shot. Shotgun pellets, energy and explosive projectile categories retain explicit separate handling. Reuse native physics and collision infrastructure; no per-projectile scripts or duplicate physics system. Verify collision continuity under low FPS and game time scaling, cleanup, parity for player/NPC, and Bodycam/recoil regressions. Use existing fictional game data and configurable game profiles; exact numerical tuning and compatibility require verification. No real-world ballistic tables. Design approval only; no implementation or test claim.

## Chapter 1.5 — Actor passage (approved 2026-12-20)
Owner approved variant B (Advanced Penetration), rules 1.5.1–1.5.3 and test plan 1.5.5 without objections. Scope is fictional game collision processing. Reuse existing native projectile integration and per-projectile actor history. Maximum three NPC passes; no duplicate damage to the same actor from a projectile. Armor-stopped projectiles and collisions with solid scenery terminate flight; no ricochet or projectile splitting. Preserve native friendly fire and identical player/NPC rules. Solid doors, windows with solid collision, walls, furniture and terrain end flight. Explosive projectiles are a separate category. Use existing game ammo profiles and NPC protection; precise profile tuning remains pending. Test duplicate actor collision, passage limit, armor-stop, solid obstacle, low FPS, player/NPC parity and in-flight snapshot after switching weapons. Design and test plan approved, not implementation or completed tests.

## Chapter 1.6 — Armor, DT and DR
Pending owner approval. Preserve previously approved game-only rules: DT may reduce damage to zero, DR reduces remaining damage, same player/NPC calculation and no artificial minimum damage.

See [first playable roadmap](FIRST_PLAYABLE_ROADMAP.md) and [previous combat scope](COMBAT_WEAPONS_SCOPE.md).
