# Fallout Unfiltered V2 — Native UI

Status: approved visual concept; diagnostic HUD 0.4.0 source implemented, Lua 5.4 regression/config tests and TOML validation passed; actual NVForever host/game tests pending. See [0.4 audit](HUD-IMPLEMENTATION-0.4.md), [package](../../codemods/unfiltered-immersive-hud/README.md) and [initial Pip-Boy exact-tag audit](PIPBOY-API-AUDIT-0.10.2.md).

## A — Immersive HUD
- Player HP: continuous red bar, current/max numeric readout; AP: continuous amber bar.
- HP/AP lower left, compass top center, ammunition lower right (magazine large, reserve smaller, caliber and actual fire mode if exposed, condition bar). Minimal crosshair.
- Subtle inward perspective tilt of lower panels, not simply rotating the whole screen. Compass gently curved if supported. Preserve readability and warning colors.
- Proposed settings: tilt 0–20 degrees (10 default), scale, opacity, color, position, optional camera sway. Keep native enemy HP and unrelated alerts.
- One HUD 1.3.1 and Simple Health and AP Bars are fallback candidates only. No full FO4 HUD overhaul. Keep vanilla HUD until safe replacement is proven.

## B — Pip-Boy (after successful HUD)
- Approved: complete redesign of the wrist device display, retain original physical device, animations and diegetic interaction. Five tabs: STATUS, INVENTORY, DATA, MAP, RADIO. Unified amber-on-dark terminal styling; fine borders, readable text, consistent navigation, restrained CRT treatment.
- See [approved five-screen specification](PIPBOY-DESIGN.md).
- Existing approved Pip-Boy/UI packages remain until equivalent behavior is proven. Preserve quests, maps, radio, repair, item actions, hotkeys and controller input. A custom menu is not automatically a replacement for the wrist display.

## Technical evidence and implementation gate
- https://github.com/LootJunkieAzza/NVForever/releases/tag/v0.10.2 : release notes explicitly exclude larger main-branch Code Mod and menu features intended for v0.11.0.
- https://wiki.nv-forever.com/code-mods/api-versions : current development documentation describes API 0.2 HUD overlays and API 0.3 interactive menus; neither availability nor exact signature is established for 0.10.2 by this documentation.
- https://wiki.nv-forever.com/code-mods/permissions : ui.overlay and ui.menus are distinct permissions.
- https://wiki.nv-forever.com/mods/mod-support : existing Pip-Boy XML support; most HUD still engine-drawn.
- Exact upstream tag v0.10.2 now accessible. Manifest accepts 0.1, 0.2, 0.3, 0.3.1, 0.4; source confirms overlay primitives and interactive menu host. Tagged engine codemod_hud.rs confirms global HudView.shown also hides custom overlays. Hand-built native HUD Hide HUD Key supports grouped corner visibility, not tile HUD. 0.4.0 retains projection-derived heading and conditional weapon telemetry, adds native configuration, animated HP/AP/CND and mirrored condition meter. Full compass markers, selected alternate ammo/fire mode and automatic hiding remain unresolved. Pip-Boy audit confirms wrist render texture and native XML tile path; API 0.3 panel binding to wrist is unverified. Hybrid XML + narrowly scoped Luau is the leading candidate; no engine modifications. See [static audit](CODEMOD-API-AUDIT-0.10.2.md); runtime acceptance remains required.
- Prefer Luau for proof of concept if supported; Rust/Wasm if required and supported. Use only declared permissions, avoid native DLLs, external dependencies and memory access. No fabricated API calls.
- Gate 1: minimal overlay and correct HP/AP, show/hide native elements selectively, compass heading, ammo data. If unavailable, report the gap; keep original HUD. Alternative XML layout or future stable release needs evaluation, not automatic engine upgrade.
- Gate 2: perspective rendering, screen anchors/aspect ratios, menus/dialogue/VATS/loading/death/save/load, controller, performance, disabling mod restores original HUD.
- Gate 3: Pip-Boy prototype after gate 2, verify real device render target and input; alternative original XML assets if needed. Do not remove existing UI mods before acceptance.
- Keep clean co-op profile, original archive branch and old development branch unchanged. No gameplay changes from UI module.
