# Unfiltered Crafting — Chapter 3: Ammunition Crafting
Approved 2026-12-29, rules 3.1–3.9; 3.7 C, 3.8 B. No comments. All numerical examples are working values, not final balance. Target: NVForever v0.10.2 Stable only, Fallout Unfiltered singleplayer, no TTW. Design approved, implementation and tests pending.
UI: [Modern Workbench](CRAFTING-MODERN-WORKBENCH-DESIGN.md); [Universal Salvage](CRAFTING-CH02-SALVAGE.md).

## 3.1 Caliber and ammunition selection
Group available in-game ammunition by caliber/family, then actual supported variants, rather than one flat recipe list. Include pistol, revolver, rifle, shotgun, heavy, energy, special and modded ammunition as present in winning records. Examples: 9mm, 10mm, .45 Auto, .357 Magnum, .44 Magnum, 5.56mm, 5mm, .308, 12 Gauge, 20 Gauge, .50 MG, Energy Cells and Microfusion Cells. Never assume a variant exists merely because another caliber has it.

## 3.2 Ammo UI
Use approved Modern Workbench layout and visual reference, not a separate visual redesign. Top tabs Weapons, Ammo, Gear, Repair, Salvage. Left search and caliber/variant selection; right actual item silhouette, owned count, materials, skills, maximum craftable amount, quantity and action. Manufacture/Breakdown modes within Ammo. Display owned/required quantities and skill thresholds with consistent green/red status. No invented recipe data.

## 3.3 Search
Search actual item/recipe names, caliber, ammo variant, weapon names and supported compatibility relationships. Examples: 10mm, AP, ACR, Energy, Shotgun. Resolve actual compatibility against loaded records; do not infer it from text alone.

## 3.4 Batch manufacture
Support quantity selection with increment/decrement, slider or equivalent accessible control, quick amounts and MAX. Calculate owned count after craft, resource totals and maximum valid quantity from actual recipe output batch size and requirements. Illustrative UI example: 120 owned, 80 maximum, quick 1/10/25/50/MAX, not final economy. Revalidate transaction at execution; prevent overflows and partial consumption. Preserve recipe conditions and output multiples.

## 3.5 Breakdown
Batch breakdown of supported in-game ammunition within Ammo; preview recovered game components and quantity. Special and energy ammo only when supported by explicit game recipes/profiles. No profitable material conversion loops or duplication. Use abstract in-game recipes only; no real-world manufacturing specifications.

## 3.6 Component sources
Existing New Vegas in-game components and record mappings preferred. Loot from NPCs and containers, merchant availability, breakdown, appropriate Universal Salvage profiles and existing in-game spent-case recovery rules. No double credit of recovered items. Exact distributions, quantities and prices pending balance.

## 3.7 Skill requirements — APPROVED C
Basic/standard ammunition manufacture has no skill gate; advanced/special ammunition has skill requirements. Other resource and recipe eligibility checks still apply. Thresholds, precise advanced classification and interaction with perks pending design. Discuss proposed skill maximum 200 separately before final thresholds; no skill-cap change approved here.

## 3.8 Stations — APPROVED B
Ammo manufacture and supported breakdown available at every Workbench; retain Reloading Bench access. Unified UI. Does not implicitly unlock all other station-specific recipes at every station; their scope remains to be decided.

## 3.9 Native integration
Support vanilla + DLC, Another Millenia, Another Millenia Gun Add-on, Classic Fallout Weapons Remastered and additional content via data-driven profiles. Discover supported existing recipes and winning records; resolve stable plugin/local record identity, avoid duplicate recipes, preserve other quest/perk restrictions unless explicitly changed. Validate actual station/menu/inventory paths on v0.10.2 before coding. Atomic transactions and preview parity, save/load, modded compatibility, invalid quantities and missing dependencies, skill boundary, recipe output multiples, breakdown loops and case recovery tests. Replace JIP Improved Recipe Menu crafting functionality only after verified parity; no premature removal. No main merge, co-op changes, source implementation, compilation or runtime test claimed.
