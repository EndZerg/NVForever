# Changelog

## 0.5.1 candidate

- Replace the separated tilted digits, text and stair-step bars with upright amber readouts on one baseline above the native gauges.
- Rely on native meters, ammunition and compass markers. Add only exact numerical values.
- Remove the obsolete overlay assets and controls. Keep the existing install/rollback workflow and the same permissions.

## 0.5.0 candidate

- Validated against the official NVForever 0.10.2 Windows binaries and the bundled Luau host.
- Read current HP/AP and label their base or permanent reference explicitly. Keep other panels available if a vital is missing.
- Use supported read-only native getters for equipped-weapon condition in Extended. Guard the engine's 100% response for an empty slot. Defer weapon ammunition and caliber to the native HUD.
- Tighten digit and text spacing, align the right-side condition meter with the left-side readouts, and skip unchanged tilted rows and bar strips. The tilted handle bound drops from 126 to 90.
- Add a staged installer and backup-based uninstall. Keep the existing native HUD controls and all other mod dependencies independent.
