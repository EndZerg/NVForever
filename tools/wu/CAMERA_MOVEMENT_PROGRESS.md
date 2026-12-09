# Camera & Movement development status
First source integration (not release):
- Native Wasteland Unfiltered category; live Bodycam toggle/directional and seven sliders, using native settings persistence. Vertical slider capped at 5 degrees per user.
- Optional grounded crouch actor-spread and view-recoil modifiers for player. Working defaults 0.75/0.8, not final balance. Does not replace weapon minimum spread. Noise and full pose stability remain pending.
- Reuse native crippled-leg speed/jump penalties with WU toggle. Visual limp native, no custom medical integration yet.
- Experimental optional carried-load ratio affecting ground pace and sprint AP cost; OFF by default pending recovered original equipment weight rules. Illustrative maximum 30% slowdown and 50% extra AP. This measures inventory load relative to capacity, not specifically worn gear; must be reconciled before finalizing.
- No changes to native ADS, sprint camera, jump, swim, VATS, or core accepted Bodycam motion.
- Preflight only (source anchors and pure math / Bodycam standalone tests), not full Windows compile. Native settings menu and ECS integrations remain uncompiled and untested in game.
Still pending: actual prone, lean, vault, climb + lawful animation assets and collision/transition integration, Power Armor profile, noise and full stance stability, custom preset manager, final equipment rules and full test/build/package.

## Stance/traversal foundation
- Added pure state controller with native stance synchronization, prone requests and safe rise, animation/context gating, traversal classification, cancellation and collision-limited lean shares. Tested separately; not yet wired to actual player physics/rig/input.
- Added local animation inventory helper, source/permission notes and adapter requirements. No external assets bundled. See WU_STANCE_INTEGRATION.md.
