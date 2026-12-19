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

## Chapter 1.3 — Ammo variants
Pending owner approval.

See [first playable roadmap](FIRST_PLAYABLE_ROADMAP.md) and [previous combat scope](COMBAT_WEAPONS_SCOPE.md).
