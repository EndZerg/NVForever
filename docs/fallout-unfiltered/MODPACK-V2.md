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
- Revised 2026-12-27: prioritize an original, standalone NVForever Code Mod, Unfiltered Immersive HUD, over One HUD and Simple Health and AP Bars. These third-party HUD replacements are fallback options only, not installation requirements. Target: smooth FO4-inspired player HP/AP bars, red HP with current/max values, amber AP, top-center compass, inward perspective tilt of lower panels, ammo/reserve, caliber, fire mode, weapon condition and minimalist crosshair. Preserve native enemy HP and unrelated alerts. No complete FO4 HUD overhaul.
- Conditional second module: Unfiltered Pip-Boy, after successful HUD prototype. Existing approved Pip-Boy/UI mods remain until equivalent functionality has been implemented and verified; do not remove them prematurely. Approved amber five-tab visual concept, STATUS with limb damage/RAD/SPECIAL, categorized inventory with advanced sorting, DATA, MAP and RADIO. No additional service markers or service filters. See [PIPBOY-DESIGN.md](PIPBOY-DESIGN.md).
- Technical gate: exact upstream v0.10.2 static audit confirms manifest API versions 0.1–0.4 (including 0.3.1), HUD overlay and custom interactive panel interfaces. True perspective, selective stock HUD suppression, wrist display replacement and several game-data queries still unverified. No engine patches or nightly migration without explicit approval. See [CODEMOD-API-AUDIT-0.10.2.md](CODEMOD-API-AUDIT-0.10.2.md).
- See [Native UI design and feasibility gates](NATIVE-UI.md). HUD 0.4.0 diagnostic source and offline tests are in [codemods/unfiltered-immersive-hud](../../codemods/unfiltered-immersive-hud/README.md). [HUD audit](HUD-IMPLEMENTATION-0.4.md): native config, animated slanted HP/AP/CND, conditional telemetry; full compass markers and stock HUD replacement unverified. [Pip-Boy audit](PIPBOY-API-AUDIT-0.10.2.md): wrist image and native XML tile renderer confirmed; independent API 0.3 panels do not establish direct wrist binding. Preserve native actions, physical device, no extra service icons. Default read-only with config; extended getters only via explicit opt-in game.write permission. Native HUD and existing UI mods retained until parity. No Nightly, engine patches or co-op profile changes.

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

### Unfiltered Pip-Boy development milestone
[0.1.0 read-only opt-in preview](../../codemods/unfiltered-pipboy/README.md) and [implementation audit](PIPBOY-IMPLEMENTATION-0.1.md): five-section navigation, pure inventory model, aggregate live-data adapter source, XML subset checks and offline tests. Standalone panel only; native wrist renderer and actions remain unmodified. Keep existing UI mods. Exact NVForever 0.10.2 only.

### Pip-Boy 0.2.0 milestone
[Metadata client and XML comparison](../../codemods/unfiltered-pipboy/README.md), [optional Rust/Wasm provider source](../../codemods/unfiltered-pipboy-metadata/README.md), [audit](PIPBOY-IMPLEMENTATION-0.2.md). Lua/Python offline tests pass; Rust build and actual interop/wrist testing pending. Keep native menus and UI mods; exact stable 0.10.2 only.
