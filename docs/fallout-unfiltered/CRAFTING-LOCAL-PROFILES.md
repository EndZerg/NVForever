# Universal Salvage local content authoring — NVForever 0.10.2

[design] Implementation contract for approved chapters 2 and 3. This is a draft mapping worksheet, not a loaded catalog or a verified game-data export. No game assets, invented FormIDs, guessed EDIDs or finalized yields are shipped. All content discovery is performed against the user's active PCR English/DLC/mod VFS.

## Local catalog

Place `unfiltered/salvage-catalog.json` in the active local Unfiltered content mod (not the game directory). Existing numeric `materials` and `profiles` fields remain mandatory; both may be empty. Optional `named_materials` and `named_junk` allow explicitly authored origin plugin + exact EDID references; the loader resolves them to stable numeric identity from the actual winning MISC records. Duplicate, missing, ambiguous, deleted, incorrectly typed or conflicting records fail closed. No name substring matching. The named junk path has no condition scaling. Numeric profiles support WEAP/ARMO/MISC/IMOD and authored condition/unique flags.

Example schema only (synthetic identifiers and illustrative yield, **do not install as real content**):

```json
{
  "materials": {},
  "profiles": [],
  "named_materials": {
    "ScrapMetal": {"plugin": "Example.esp", "edid": "ExampleMaterial"}
  },
  "named_junk": [
    {
      "item": {"plugin": "Example.esp", "edid": "ExampleJunk"},
      "yields": {"ScrapMetal": 1},
      "unique": false
    }
  ]
}
```

## Material mapping worksheet

All 25 keys must be audited individually. Use real existing compatible records where appropriate, otherwise author a new original MISC record in a dedicated local content package. Each identity must be distinct; never silently replace a missing record by a similarly named one.

| Group | Approved material keys |
|---|---|
| Basic | ScrapMetal, ScrapElectronics, ScrapPolymer, Wood, Rubber, Cloth, Leather, Glass, Adhesive, DuctTape, Ceramic, Graphite, Paper |
| Mechanical | MechanicalParts, Springs, Fasteners, PrecisionParts, ArmorPlates, Lubricant |
| Advanced | ElectronicComponents, CircuitBoards, OpticalGlass, OpticalComponents, EnergyComponents, AdvancedAlloys |

## Initial junk profile matrix

[design: CRAFTING-CH02-SALVAGE.md §2.10] Find the exact records locally, excluding scripted, quest, nonplayable, currency and special items. Names below are descriptions from the design, not asserted winning FULL/EDID strings. Amounts are deliberately not finalized.

| Item description | Draft material keys |
|---|---|
| Desk fan | ScrapMetal, MechanicalParts |
| Chessboard | Wood |
| Telephone | ScrapPolymer, ElectronicComponents |
| Typewriter | ScrapMetal, Springs, MechanicalParts |
| Clock | PrecisionParts, MechanicalParts |
| Bottle | Glass |
| Mug | Ceramic |
| Scissors | ScrapMetal |
| Teddy bear | Cloth |
| Suitcase | Leather, Fasteners |
| Radio | CircuitBoards, ElectronicComponents |
| Lighter | ScrapMetal |
| Pencil | Wood, Graphite |
| Newspaper | Paper |
| Plate | Ceramic |
| Tin can | ScrapMetal |
| Toaster | ScrapMetal, ScrapElectronics |
| Pool ball | ScrapPolymer |

Add exact per-record weapon, armor, clothing, and loose-mod profiles from the approved chapter; do not infer unique status or dynamic attachments from names alone. Keep recovered mods separate from dismantled source. Existing first live slice refuses loaded magazines, scripted/overridden/equip-locked records and items authored as recipe outputs; relax only with an evidence-backed audit. Test all protected cases, actual native inventory observer, save/load, repair/condition yields, and direct/multi-recipe/vendor cycles. Use working quantities documented separately; do not claim final balance.

## Ammunition

Actual NAM0 AMMO/FLST relationships define initial family filters; nested lists are followed with cycle protection, multiple incompatible list memberships stay singleton. Multiple distinct ammo outputs remain visible in All ammo families rather than guessed. Local `unfiltered/ammo-skill-policy.json` remains explicit stable RCPE references for basic manufacture. Advanced thresholds and actual family naming need local verification.

## Acceptance

Generate the actual catalog from the user's loaded winning records and review the mapping and economy locally. Do not commit game dumps. Verify all 25 keys, profile coverage, actual supported variants, inventory transactions and UI at the user's resolution, then record results in PROGRESS.md. No TTW, no Gunsmith, no main merge.
