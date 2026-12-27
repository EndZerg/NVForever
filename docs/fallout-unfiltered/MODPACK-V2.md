# Fallout Unfiltered v2 — NVForever singleplayer modpack

Decision date: 2026-12-27. Target: NVForever 0.10.2, Fallout: New Vegas with all DLC, no TTW. PCR English is the user's installation. A clean separate NVForever profile is reserved for co-op. New game is acceptable. This is the approved design/manifest, not a released or tested build. No third-party mod archives are redistributed.

## Version history
- Prior Light Overhaul development branch: `wu-dev` (unchanged).
- Backup of its repository state: `archive/fallout-unfiltered-light-2026-12-27`.
- New modpack branch: `modpack/fallout-unfiltered-v2`.
- The archived Light Overhaul remains available; this branch's modpack plan does not require the old custom engine changes. Use stock NVForever 0.10.2 for initial testing.

## Installed/reported baseline
- More Perks Reimagined 3.2.1; Sweet 6 Shooter Perk Pack (NV variant to verify).
- Another Millenia 2.7 + Update 2 (verify archive is 2.7a); Another Millenia Gun Addon.
- ISControl; Bullet Belt Framework v1.0; Hit – Millenia Animations Part 2; KEYWORDS (console reported v1.0).
- User reported weapons working; console showed weapon forms and KEYWORDS/BB initialization. Full distribution, animation and script testing remains outstanding.

## Approved additions (not yet verified installed)
### Progression
- Platinum Perks 2.1.0, Karma Perks 1.22, Snowglobe Perks 1.4.
- Perk per Level – Level Cap 100 (one perk/level; do not combine competing progression mods).

### Equipment and disguises
- Faction Disguise De-Scripter (experimental): optional disguise prompt when equipping faction armor.
- ADAM Reborn, Titans of the New West 2.0, Dragonskin Tactical Outfit, High Desert Tactical Gear, Gas Masks of the World, BlackWolf Backpacks.
- Audit armor records and verify whether an ADAM/Titans patch is required; do not assume.

### Combat and modern gameplay
- Damage should derive from ammunition/caliber; exact implementation not selected. Candidates: Tactical Gameplay Modifications, Caliber Based Damage, BallistX. All experimental in NVF; test one at a time, do not stack competing damage overhauls. RWD and BLEED not approved as final alternatives.
- B42 Melee Bash, B42 Quickthrow, JIP Selective-Fire, B42 True Leaning, B42 Optics.
- Native features approved: Advanced Movement, Advanced Recoil, Weapon Inertia, Sprint, Quick Loot, Localized Armor DT/DR, NPC Weapon Mods, Keep Chosen Ammo, Held Breath Down the Sights, Seamless Doors, Crouch Height Collision. Confirm names/availability in exact build.
- B42 Inspect, Dropmag, Inject, Loot, JAM not selected.

### Enemy AI (experimental testing approved)
- New Detection FNV 1.1 – Hard, Combat Enhancer, Combat AI Uncapped 3.0.
- Audit overlaps in GMST/combat style records. Test gunshot detection, response to damage, cover, pursuit, melee individually and together; engine implementation may ignore settings.

### Enemies and bosses
- Mojave Wildlife 2.1.0, Mojave Raiders 1.2.8, A World of Pain 6.94, New Vegas Bounties I and II.
- The Someguy Series required for Bounties; verify exact versions.
- No Monster Mod; no legendary enemies/items. Previously approved Bounties and AWOP remain despite postponement of further quest content.

### Crafting and equipment modifications
- Alternative Repairing 2.10.2; Recipes for Weapon Mods – Realistic; Craftable Another Millenia Gun Mods; Craftable Another Millenia – WMR Patch; The Weapon Mod Menu 1.2; JIP Improved Recipe Menu 1.2.
- WMR patch requires both recipe mods. Audit recipe coverage for current weapon versions; test actual crafting/menu functions, not just load status. Hand Loader's Ammo Essentials not selected.

### UI / HUD
- Vanilla UI Plus; ySI – Sorting Ycons; Consistent Pip-Boy Icons v4; PipBoy UI Tweaks; B42 Descriptions; Menu Search; MCM + MCM BugFix 2; MCM Extender.
- Modern Minimap and DarNified UI not selected. No standalone MCM development project.
- HP indicator research (not yet approved): native target HP bar exists; for floating enemy bars, Enemy Vitals (https://www.nexusmods.com/newvegas/mods/100612), Habitable Enemy Health (https://www.nexusmods.com/newvegas/mods/91973), Enemy Health Bars – Target Marking (https://www.nexusmods.com/newvegas/mods/99056). None verified on 0.10.2. Enemy Vitals needs MCM/MCM Extender and xNVSE/JIP/JohnnyGuitar/ShowOff script functions and checks versions; never install original DLLs as a compatibility fix. Test only one HUD candidate if approved, including native HUD overlap, visibility, health accuracy and performance.

## Excluded and postponed
- Excluded: graphics mods, companion modifications, faction wars/overhauls, legendary enemies/items, Monster Mod, base building, TTW. Clean co-op remains separate.
- Deferred indefinitely: further new quests/locations; cybernetic implants and mutations until compatibility is clearer. Preserve already approved Bounties I/II and AWOP.
- No standalone engine/MCM development requested.

## Integration gates
1. Keep vanilla co-op profile and saves separate; back up local mod folders, plugin order, config, saves separately (not included in this repository backup).
2. Download only approved packages/dependencies; verify exact versions, archive contents, licenses, and current compatibility list: https://wiki.nv-forever.com/mods/known-mod-support . Do not redistribute third-party files.
3. Original NVSE DLLs (xNVSE, JIP, JohnnyGuitar, kNVSE, ShowOff, UIO, Stewie) cannot be loaded by NVForever. Native script API coverage is partial; retain needed non-DLL assets/config/scripts and test. UI documentation: https://wiki.nv-forever.com/mods/mod-support .
4. Resolve missing masters, file and record conflicts (including leveled lists, perks, GMST, recipes, equipment, UI XML); determine actual plugin order from installed archives. Do not treat this manifest as a final load order.
5. Test in staged batches on a new disposable save; document actual functionality and failures per version. Do not mark untested mods as working; roll back failing batches.
6. Finalize exact download links, dependencies (yes/no/unknown), patches, INI configuration and load order after audit.
