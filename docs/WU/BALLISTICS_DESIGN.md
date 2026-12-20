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

## Chapter 1.6 — Armor, DT and DR (approved 2026-12-20)
Owner approved variant C (Advanced Armor & Natural Resistance), rules 1.6.1–1.6.5 and 1.6.7 without objections. Apply game DT as a flat deduction with a zero floor, then game DR as a percentage reduction of the remainder. No artificial minimum damage. Existing armor categories retain native mobility, repair, condition and wear mechanics; condition can affect protection. Rebalance existing equipment and add explicitly mapped game-native resistance profiles for enemy categories, including robots, mutants and creatures. No new armor types, plates, components, repair system, or Power Armor frame/station system in the first playable release. Same calculation for player and NPC, no level or difficulty armor scaling. Zone-specific protection is pending chapter 1.7.

Provisional fictional game balance ranges (not final item statistics or real-world protective performance):

| Existing game category | DT | DR |
|---|---:|---:|
| Clothing | 0–3 | 0–5% |
| Light Armor | 5–15 | 0–10% |
| Medium Armor | 15–30 | 10–20% |
| Heavy Armor | 30–50 | 15–30% |
| Power Armor | 50–80 | 25–50% |

Illustrative simulations are not completed tests. Exact item and creature mappings, stacking rules, damage-type resistance and ammo-specific game modifiers require reconciliation. Design approval only; no source implementation or tests claimed.

## Chapter 1.7 — Hit zones (approved 2026-12-20)
Owner approved variant C (Advanced Hit Zones & Creature Profiles), rules 1.7.1–1.7.4 and 1.7.6 without objections. Integrate native RPG hit zones with ammunition-owned game damage and local equipment protection; use existing game data as the initial source for zone profiles, with numerical tuning pending playtesting. Resolve DT/DR against the appropriate native equipment slots and zone, rather than automatically summing all equipped protection for every hit. Preserve condition-dependent protection and individual Power Armor profiles. Use verified native creature, mutant and robot hit-zone and resistance data rather than imposing humanoid mappings. Preserve original limb condition, impairment, Stimpaks, Doctor's Bag, doctor healing, dismemberment and scripted/protected actor behavior. Bleeding, new fracture mechanics and advanced surgery are deferred. No automatic targeting of critical zones, difficulty or level scaling, duplicate limb system, or guaranteed minimum damage. Same rules for player and NPC. Advanced medical mechanics are not release gates. Design approval only; no source changes or tests claimed.

## Chapter 1.8 — Shotgun game mechanics (approved 2026-12-20)
Owner approved variant C (Advanced Shotguns & Special Ammo), rules 1.8.1–1.8.4 and test plan 1.8.6 without objections. Standard fictional game damage budgets: 20 Gauge 70, 12 Gauge 100, per shell total, not per pellet. Distribute base damage evenly over the native game projectile count; each projectile has its own collision and uses the shared game DT/DR policy. No duplicate damage due to collision bugs. Preserve weapon-specific native game accuracy/spread, reload and animations, and identical player/NPC rules. Preserve existing record identities and availability; add no weapons or ammo in the first playable release. Buckshot is standard; Magnum Buckshot premium; Slug a single game projectile; Flechette and Coin Shot separate game profiles; Dragon's Breath fire effect; Pulse Slug electrical effect; Bean Bag nonlethal game effect. Use existing game data as the starting point; exact special-ammo values and effects remain to be verified and tuned. Test full and partial registered hits against the shell's base damage budget before protection, duplicate collisions, special effects, player/NPC parity, low FPS and reload regressions. Simulation is illustrative only; approval is design-only, no implementation or completed tests claimed. No real-world performance data.

## Chapter 1.9 — Energy weapons (approved 2026-12-20)
Owner approved variant C (Advanced Energy & Resistance), rules 1.9.1–1.9.5 and test plan 1.9.7 without objections. Fictional damage categories: Laser, Plasma, Pulse/EMP, Fire, Sonic, Gauss (separate game kinetic profile), Alien. Individual game resistance profiles for robots, mutants and creatures; no category automatically bypasses all protection. Energy ammo is a game damage budget, with native consumption and individual weapon profile accounted for; exact multi-unit formula and weapon profiles still require tuning.

Provisional base game DMG per unit: Energy Cell 30; Microfusion Cell 50; Electron Charge Pack 25; Flamer Fuel 15; Alien Power Cell 100. Provisional game damage/wear multipliers: Bulk 85%/85%; Standard 100%/100%; Overcharge 125%/150%; Optimized 130%/110%; Max Charge 150%/250%. Only map actual verified game records; not every variant applies to every ammo type. Preserve native crafting, recycling, conversion, Vigilant Recycler, consumption, energy animations, visual effects and unique weapon properties. No homing, level-based damage increases, new energy weapons or cells in first playable release. Same rules for player and NPC. Preserve existing explicit game projectile categories. Test ammo switching, multi-unit consumption, resistances, special effects, recycling, player/NPC parity and unique properties. Values provisional, simulation illustrative, design approval only; no implementation or completed tests claimed.

## Chapter 1.10 — Explosive game effects (approved 2026-12-20)
Owner approved variant C (Advanced Explosives & Resistance), rules 1.10.1–1.10.4 and 1.10.6, and test plan 1.10.7 without objections. Integrate existing fictional game explosion categories (grenades, dynamite, mines, launcher projectiles, Fat Man, plasma, pulse and other special effects) with HP, DT/DR and individually mapped game resistance profiles. Preserve native activation, projectile and area effects, animations, limb condition, friendly fire, self damage, chain reactions, scripted events, crafting, economy and availability. Starting point is existing game records, with a provisional 150 game DMG baseline for standard frag grenade and dynamite; other values require Health Overhaul reconciliation. Reuse and verify the previous native game cover-effect implementation, with abstract blocked/partial/unblocked game states; do not extend into real-world blast modeling. No new weapons, environment destruction, physical fragments, new stun system, level or difficulty damage scaling. Same rules for player/NPC. Test game cover state, DT/DR, resistance mapping, friendly fire, player/NPC parity, special effects, scripted explosions and performance. Values provisional; design and test plan approval only, no source changes or completed tests claimed.

## Chapter 1.11 — NPC integration and mod compatibility (approved 2026-12-20)
Owner approved variant B (Advanced Compatibility), rules 1.11.1–1.11.5 and test plan 1.11.7 without objections. Use one shared native game damage, projectile, ammo, DT/DR, hit-zone, resistance, energy, explosive and friendly-fire policy for player and NPC. No level/difficulty damage scaling or automatic projectile homing. Preserve native AI, movement, weapon selection and reload; integrate actual ammo identity without introducing advanced AI, morale, surrender, squad behavior or finite NPC ammunition as new release requirements. Support base game and all official DLC/add-ons (Dead Money, Honest Hearts, Old World Blues, Lonesome Road, Gun Runners' Arsenal, Courier's Stash) with verified records. A mod weapon using a supported actual ammo record inherits its existing approved profile; unknown ammo requires explicit mapping and diagnostics, no guessed statistics or silent fallback. Extend existing data-driven WU configuration for ammo, weapon, armor, creature, health, energy, explosion and compatibility exception profiles where supported; no GUI editor or conflict manager required. Respect load order, scripts, quests, protected actors and save/load. Test base game, all official add-ons, known and unknown mod records, load order, persistence, scripted and protected actors, performance and Bodycam/recoil regressions. Design and test plan approved; no implementation or completed tests claimed.

## Chapter 1 — Concept closure (2026-12-20)
All eleven sections (1.1–1.11) approved by the owner: C, B, B, B, B, C, C, C, C, C, B respectively. Chapter 1 is conceptually closed, not implementation-complete. Numerical working values, exact record mappings, special ammo and energy formulas, protection/resistance composition, compatibility admission behavior and balance reconciliation remain engineering/validation tasks; do not silently invent final production values. Simulations and test plans are not executed tests. At the time of this closure, the owner requested no implementation during design. Subsequent 2026-12-20 approval closes Health Overhaul and prepares the implementation handoff in CODEX_IMPLEMENTATION.md; that handoff governs the next Codex implementation session. Preserve accepted Bodycam/recoil and first playable roadmap priorities.

See [first playable roadmap](FIRST_PLAYABLE_ROADMAP.md) and [previous combat scope](COMBAT_WEAPONS_SCOPE.md).
