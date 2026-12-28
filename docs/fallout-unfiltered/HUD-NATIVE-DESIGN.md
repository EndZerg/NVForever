# Unfiltered Immersive HUD — approved visual design
Decision: 2026-12-28. Target: NVForever v0.10.2 Stable, Fallout Unfiltered singleplayer only. The second, subdued mockup is the approved visual reference; the brighter first concept is rejected as too intrusive. Design approved, implementation not started.

![Approved subdued immersive HUD reference](references/unfiltered-hud-approved.webp)

Reference is a reduced WebP copy of the exact approved concept image (384 × 216, original 1672 × 941 PNG SHA-256 54b91b7b49a46fa6d1c3279decb168d039c0233e974acd7504a61f80fe758192). This is concept art, not a game screenshot. Preserve composition, not the depicted world or weapon model. Use original PNG locally for detailed work if available.

## Binding visual requirements
- Muted amber, restrained contrast and small screen footprint, translucent low-key panels, no conspicuous glow. Readable without breaking immersion.
- Left bottom: HP and AP only, current/max numeric values and bars. Both rows, labels, digits and bars follow the inward-leaning panel perspective, not merely italic numerals.
- Right bottom: mirrored inward-leaning panel, silhouette of the currently held weapon, loaded rounds/max magazine capacity and adjacent reserve count (example 15/15 | 90). All elements follow the inward perspective. No weapon name, caliber, ammo type or other metadata. Silhouette must represent the equipped weapon; generic fallback if an asset is unavailable.
- Top center: subtly curved compass. Keep visual weight low. Cardinal directions and unobtrusive ticks; detailed marker policy remains to be decided.
- Fire-mode indicator is a possible later enhancement, not mandatory. Do not add unsolicited indicators.
- Keep size, opacity, color and positioning configurable where practical; original HUD fallback/compatibility mode recommended. Exact numerical geometry, font, thresholds and opacity values are not locked by concept approval.
- The reference's HUD shape and visual weight are decisive; do not make a bright neon or bulky frame. Preserve transparent gameplay view. Maintain aspect-ratio and resolution scaling.

## Implementation stages
1. HUD 0.1.0: HP/AP only. Use native engine health and AP, actual maximums, existing coordinate/rendering path, and inward transformation on complete primitives and text. Avoid changing underlying stats. Verify alignment, clipping, resolution, scaling, color, HUD visibility, menus and other overlays. Preserve XML/UIO/MCM compatibility and original fallback where applicable.
2. Compass: top-center subtle arc, native heading data, preserve functional quest/marker semantics pending decisions.
3. Weapon panel: real magazine and reserve counts (avoid double-counting loaded rounds; support reload, equip, empty, melee/unarmed, and mod weapons). Weapon silhouette catalog or validated generated silhouettes, cache and fallback; no unlicensed copied assets. Mirrored inward geometry. No caliber or ammo type.
4. Optional fire-mode indicator only once native gunplay exposes verified mode state; pending later decision.

No engine edits or binaries included in this design commit. Do not claim test or implementation completion. Native Gunplay remains in separate feature/unfiltered-gunplay; integrate later via reviewed changes, not automatic merge.
