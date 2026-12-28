# Unfiltered Crafting — Modern Workbench UI 0.1.0
Decision: 2026-12-29. Approved visual design, variant A — Modern Workbench. Target: native Fallout Unfiltered singleplayer engine, exclusively NVForever v0.10.2 Stable. Implementation not started.

![Approved Modern Workbench in-game concept](references/modern-workbench-approved.webp)

The exact generated in-game concept is the binding visual target. Match it as closely as practical (near 1:1), not merely its general colors. The repository preview is a reduced 384×216 WebP copy of the approved 1672×941 PNG; full-resolution original is in the conversation (moderní_dílenské_rozhraní_10mm_pistole.png, SHA-256 47654a40eeb865190ce1ae288de098bd08e2b459a6cf8ff7a03c262c499d296e). It is concept art, not a working game screenshot.

## Approved layout and appearance
- Centered wide translucent dark brown/black panel over visible game world, thin muted amber borders, restrained highlights, warm amber text, icons and silhouettes, legible typography. Reference controls placement, proportions, spacing, hierarchy, selected-row highlighting and panel styling. Do not redesign into a different layout.
- Header: tool icon and Unfiltered Modern Workbench title.
- Exactly five top-level tabs in order: Weapons, Ammo, Gear, Repair, Salvage. Each has an appropriate icon and active highlight. Preserve layout across tabs.
- Left: search box with magnifying glass and clear control, followed by scrollable list of items/recipes with icons and selected-row highlight. For Repair/Salvage list eligible inventory instances instead of recipes.
- Intelligent search must use recipe/item names plus compatible weapon names, aliases, caliber and category metadata, resolved from actual winning records. Typing 10mm must find all applicable 10mm weapon modifications even when their names do not contain 10mm. Include supported modded weapons. Avoid falsely advertising compatibility solely from caliber or text match.
- Right: selected item's name, short description when available, large accurate amber silhouette/outline, Materials and Skill Requirements sections side by side, as shown in the approved image. Use actual item-specific silhouettes; fallback for unavailable art. Existing assets only where permitted.
- Required materials display owned/required quantities; skills display current/required value, e.g. Repair 22/30 in muted red and Guns 33/30 in green. Sufficient values green, insufficient red; maintain text readability and accessible distinction. Show actual relevant requirements, including multiple skills where applicable. Do not hardcode demonstration values.
- Bottom right: quantity selector and context-specific action (Craft, Repair, Dismantle); disabled when requirements are not met. Quantity changes update material totals and available maximum. Preserve confirmation for irreversible salvage.
- Use native game state and transaction validation, not mock data. Responsive scaling, scrolling, keyboard/mouse navigation, existing menu escape/back behavior, UI focus and safe restoration of gameplay. Reference is authoritative at its aspect ratio; adapt to other resolutions without distorting the panel.

## Approved functional scope
Weapons: improve crafting of weapon modifications; recipes and compatibility across vanilla/DLC and supported weapon packs. Weapon crafting may be supported where actual recipes exist; a complete modular attachment redesign is not automatically approved.
Ammo: intuitive selection of caliber, actual available ammo types, quantity, material requirements, maximum craftable amount, and breakdown options where supported. In-game abstract recipe data only; preserve existing game conditions.
Gear: equipment and material recipes.
Repair: improved equipment repair selection, preview and requirements; exact repair economy pending.
Salvage: dismantle weapons into scrap and other usable game materials, preview recovered materials, support item-instance condition and irreversible removal. Broader item eligibility and yield formula pending. No duplicate grants, loss of unrelated inventory or quest-item destruction.
Preserve existing station access restrictions and recipes until a deliberate rule change is approved. No final numerical recipes, materials, skill thresholds, weapon eligibility or salvage yields inferred from the illustration.

## Implementation and migration
- Audit native recipe, station, inventory, repair, item-mod and menu/rendering paths. Implement UI and search against verified data first; add transactional operations and tests incrementally.
- Reuse shared UI style and silhouette infrastructure with Unfiltered HUD and later Pip-Boy. Keep existing compatibility layer and mods until parity tested.
- Potential replacements after verified parity: Alternative Repairing, Recipes for Weapon Mods – Realistic, Craftable Another Millenia Gun Mods, WMR patch, JIP Improved Recipe Menu; Weapon Mod Menu only if its actual functionality is replaced. No removal now.
- Test missing resources/skills, exact threshold, mod compatibility, quantity overflow, stack/instance selection, inventory changes, save/load, station restrictions, disabled controls and screenshot comparison to reference. Codex handles local compilation/game verification. No code, tests or binaries claimed by this design commit; no main merge or co-op changes.

Status: approved UI and high-level crafting scope. Detailed material lists, recipes, yields and balance remain to be designed.
