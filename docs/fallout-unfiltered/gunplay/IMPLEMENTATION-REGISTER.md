# Fallout Unfiltered — design checkpoint and implementation register

Scope: NVForever 0.10.2 Stable, pinned upstream 5a3073b295de50c9d388046b5c1c910f7065e4be, PCR English + all DLC, SP, no TTW. Own native engine fork direction accepted; retain content mods (weapons, armour, quests, models/textures/audio/animations). Stability first, UI first, sequential implementation. This checkpoint is documentation only, not a release or instruction to start new implementation. No automatic main merge; clean co-op untouched.

## First priority: UI
- Unfiltered Pip-Boy: approved five-tab design, latest English STATUS reference 1:1 target, existing physical wrist device unchanged. STATUS work in feature/unfiltered-native-pipboy at facc86d0b9ace5006c1d37a87a5ea224905c7d8f. Finish Ranger texture, exact visual comparison, all tabs, input and real data. Previous CI states are not reverified here; no claim of completion.
- Unfiltered Immersive HUD: approved subdued amber native reference (HUD-NATIVE-DESIGN.md on feature/unfiltered-native-ui-content), inward perspective for complete HP/AP and weapon panels, subtle curved compass, actual ammo counts and weapon silhouette. Optional fire-mode indicator pending; exact geometry and marker policy not finalized. Do not mix superseded earlier HUD mockups.
- Modern Workbench: approved near-1:1 design, Weapons/Ammo/Gear/Repair/Salvage, live inventory and requirements, compatible recipe search. Approved Universal Salvage Ch02 and Ammunition Crafting Ch03 on feature/unfiltered-native-ui-content at a0c773c1ee90ebfa1e90afa667676e75868f04c8. Exact remaining repair economy and Gunsmith not automatically approved. Distinguish UI implementation from crafting economy and other mechanics.
- UCM: native configuration direction accepted, native Gunplay configuration requirements approved in Chapters 01–05. Complete UCM UI design and external MCM registration compatibility contract pending. Keep MCM/UIO and other legacy dependencies until verified replacements; no promise of complete MCM.esp-free compatibility.

## Approved Gunplay chapters (design, not verified implementation)
1. [Universal Gunplay Framework & Presets](CHAPTER-01-UNIVERSAL-FRAMEWORK.md) — 15 decisions, approved. Modern default; Competitive, Tactical, Hybrid, Classic, Custom; independent pattern/recovery overrides; shared core.
2. [Weapon Framework, ADS & Alignment](CHAPTER-02-WEAPON-FRAMEWORK-ADS.md) — 15 decisions, approved. Diagnose ADS bug first; calibration, state controller, FOV, fallback, inspector.
3. [Advanced Recoil & Spray Patterns](CHAPTER-03-ADVANCED-RECOIL.md) — 16 decisions, approved. Isolated game-camera/visual effects, lifecycle, recovery, original spread until separate accuracy stage.
4. [Advanced Gun Sway, Weapon Inertia & Movement](CHAPTER-04-WEAPON-MOTION.md) — 18 decisions, approved. Native motion composer, HIP/ADS, movement bob, breathing, sprint/jump/landing, comfort.
5. [Accuracy, Spread, Bloom & RPG Stat Integration](CHAPTER-05-ACCURACY-RPG.md) — 20 decisions, approved. Separate accuracy stage after recoil; mild configurable RPG modifiers, no duplicate penalties, preserve NPC/VATS, no changes to ballistics or HP.
Total: 84 approved Gunplay section decisions. Existing Gunplay 0.1.0 experimental source is not proof of working implementation; audit before use.
6. [Advanced Weapon Handling, Reload & Animation System](CHAPTER-06-WEAPON-HANDLING-DRAFT.md) — 21 proposed decisions, NOT approved. Saved to resume review.
7. Native Combat Extensions — Bash, Quick Throw, Selective Fire: intended native replacements, detailed scope/variants pending. Advanced optics also intended, design pending.
 
## Previously approved or accepted planned features outside current chapter sequence
- Light Overhaul: ballistics and health/HP approved as separate scope; no silent change through accuracy work. Bodycam reported complete by user, runtime status not verified here.
- Native Akimbo: approved planned feature (AKIMBO-NATIVE-DESIGN.md on feature/unfiltered-native-ui-content); perk-gated eligible semiauto pistols, independent item instances. Working perk metadata/automatic-pistol eligibility and dual HUD details remain open. Later stage.
- Native content integration: direction accepted for mod weapons, compatible optics, enemy loadouts/loot; exact distribution rates and rules pending (NATIVE-CONTENT-INTEGRATION.md).
- Optional Survival in future full overhaul; exact details pending. Not mandatory.
- Gunsmith: paused; no implementation. Leaning: excluded entirely.
- Further replacements (UIO/MCM compatibility, item sorting/search/descriptions, AI and other mechanical mods): audit, detailed designs and validation before removal. Not blanket approval of all mechanics.

## Gates and resume point
UI stabilization first; then Weapon Framework/ADS, then staged Gunplay with Modern first and Classic fallback, then later combat extensions and integration. Design checkpoint pauses here. Review Chapter 06 before approving it. All new code stages require compilation, lint/regression checks, Windows build on successful checks, and separate actual in-game validation before removing legacy mods. Maintain branches, no automatic merge. This register does not reopen or supersede approved source chapters; unresolved items remain unresolved.
