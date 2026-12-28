# Unfiltered Crafting — Chapter 2: Universal Salvage
Approved 2026-12-29. Target: native Fallout Unfiltered singleplayer on NVForever v0.10.2 Stable only, no TTW. This is an approved design, not implemented or tested code. All numerical examples and yields remain working values.
UI: [Modern Workbench](CRAFTING-MODERN-WORKBENCH-DESIGN.md), with approved near-1:1 visual reference. Use its Salvage tab and common layout.

## 2.1 Eligibility
Ballistic and energy weapons, melee weapons, armor including power armor, clothing, weapon modifications, electronics, and nearly all ordinary Junk/Misc objects can be dismantled. Ammunition breakdown belongs in Ammo. Unique weapons require explicit confirmation; quest items are protected, and equipped/favorited items must be protected against accidental dismantling. Do not dismantle base crafting materials recursively.

## 2.2 Approved 25-material catalog
Use existing compatible vanilla/DLC records where possible; create missing material records in a content package, with stable IDs. Do not treat different names as interchangeable without an explicit mapping.
- Basic (13): Scrap Metal, Scrap Electronics, Scrap Polymer, Wood, Rubber, Cloth, Leather, Glass, Adhesive, Duct Tape, Ceramic, Graphite, Paper.
- Mechanical (6): Mechanical Parts, Springs, Fasteners, Precision Parts, Armor Plates, Lubricant.
- Advanced (6): Electronic Components, Circuit Boards, Optical Glass, Optical Components, Energy Components, Advanced Alloys.
- Separate game ammunition component group: Cases (by caliber), Primers, Powder, Lead, Hulls, Energy Cells and Energy Components, using actual existing in-game records and recipe definitions. Energy Components may be shared with the general material catalog, not duplicated. Exact ammo component mapping to be designed in chapter 3.

## 2.3 Individual item profiles
Use per-record salvage profiles, with safe category defaults only for known supported items; exact yields await balancing.
- Pistols: Scrap Metal, Mechanical Parts, Springs.
- Revolvers: Scrap Metal, Mechanical Parts, Precision Parts.
- SMGs: Scrap Metal, Scrap Polymer, Mechanical Parts, Springs.
- Rifles: Scrap Metal, Wood or Scrap Polymer, Mechanical Parts.
- Sniper rifles: Scrap Metal, Precision Parts, Mechanical Parts.
- Shotguns: Scrap Metal, Wood, Springs.
- Energy weapons: Scrap Electronics, Circuit Boards, Energy Components.
- Heavy weapons: Scrap Metal, Mechanical Parts, Advanced Alloys.
- Melee: Scrap Metal, Wood, Leather.
Armor, clothes, mods and misc items use appropriate individual profiles.

## 2.4 Condition and skill
Allow dismantling without a minimum Repair skill. For condition-bearing weapons, working deterministic yield multiplier = (0.4 + 0.6*C/100) * (0.75 + 0.25*R/100), C and R clamped to 0..100 for this prototype. Per-material output is floor(base yield * multiplier). For ordinary objects without condition, do not invent durability; define their explicit profile and preview. Example pistol base yields 6 Scrap Metal, 3 Mechanical Parts, 2 Springs, 2 Scrap Polymer, illustrative only. Preview equals actual yield, no random rolls. Skill-cap-200 discussion is pending and does not change this approved working scale yet.

## 2.5 Modification recovery — approved B
Automatically return installed weapon modifications to player inventory when dismantling a weapon; never dismantle them implicitly. Return loaded in-game ammunition exactly once if represented separately from inventory reserves; no duplication. Preserve instance/attachment identity when relevant. Handle unsupported/quest-bound attachments safely, refuse transaction rather than silently delete. Loose mods can be dismantled explicitly on their own if eligible.

## 2.6 Bulk operations
Quantity selection, multi-selection, filters for value/condition/category, total recovery preview, protection against accidental equipped/favorite destruction, unique-item confirmation. Revalidate exact item instances, permissions and totals atomically at commit. No negative quantities, partial loss or duplicate grants.

## 2.7 UI
Approved Modern Workbench layout: five top tabs, left inventory list/search/condition, right accurate item silhouette, condition where applicable, recovered materials and relevant skill information, quantity and Dismantle action. Use actual deterministic preview; irreversible confirmation. Match visual reference and common amber design.

## 2.8 Economy
No profitable material loop from crafting and dismantling the same item. Audit recipes, recovery, vendor pricing and conversions together. Materials also available via ordinary loot, containers, NPCs and merchants. No compulsory time delay. Exact rates and prices pending.

## 2.9 Native integration
Support vanilla + DLC, Another Millenia, Gun Add-on, Classic Fallout Weapons Remastered, future Unfiltered Holographic Sights and approved armor content mods. Data-driven profiles keyed by stable plugin/local record identity, resolved against actual winning records. New profiles without engine recompilation. Preserve original content and use local assets/permissions. No automatic changes to multiplayer or main. Tests required: condition/skill boundary, preview parity, ordinary and modded items, attachment and ammo recovery, unique/quest/equipped/favorite protection, bulk atomicity, missing records, save/load, duplication and crafting-cycle economy.

## 2.10 Universal Salvage — approved extension
Nearly all ordinary Junk/Misc items should gain useful salvage profiles; do not make consumables, currency, quest items or unidentified special records automatically eligible. Map real game records and audit exclusions. Example profile categories (quantities not approved):
| Item | Materials |
| --- | --- |
| Desk fan | Scrap Metal, Mechanical Parts |
| Chessboard | Wood |
| Telephone | Scrap Polymer, Electronic Components |
| Typewriter | Scrap Metal, Springs, Mechanical Parts |
| Clock | Precision Parts, Mechanical Parts |
| Bottle | Glass |
| Mug | Ceramic |
| Scissors | Scrap Metal |
| Teddy bear | Cloth |
| Suitcase | Leather, Fasteners |
| Radio | Circuit Boards, Electronic Components |
| Lighter | Scrap Metal |
| Pencil | Wood, Graphite |
| Newspaper | Paper |
| Plate | Ceramic |
| Tin can | Scrap Metal |
| Toaster | Scrap Metal, Scrap Electronics |
| Pool ball | Scrap Polymer |

Add Ceramic, Graphite and Paper to the original 22-material proposal (25 total as listed above). Use search and mod support, and make all recovered materials useful in the broader crafting/repair economy.

## Follow-up
Chapter 3: Ammunition Crafting design. Later: discuss Unfiltered Skills cap 200 and progression, not approved for implementation. No code, compilation or runtime test claimed.
