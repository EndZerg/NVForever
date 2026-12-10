# Wasteland Unfiltered development progress

## 2026-12-10 · ammunition launch

- Started from `wu-dev` at `3b857483009ee65de1d110366c5add20b51f823c`. [GitHub Actions run 48515213722](https://github.com/EndZerg/NVForever/actions/runs/48515213722) passed ammunition, health, difficulty and combined Windows cargo checks at `e0bd1528bcf5de71ea7628712c398184c00a7480`.
- Both native launch paths now carry the actual AMMO identity and a damage snapshot through flight and deferred impact. Regular Guns and Big Guns use the opt-in table. Explicit energy and explosive categories retain their native rules. If the policy is active but an eligible shot has no usable profile, it logs why and deals zero direct damage. The projectile reference exposes the actual AMMO and starting damage to scripts. An explicit script edit still applies through WU armor.
- Baseline `cargo test --locked -p fnv-combat -p fnv-game --lib` passed 809 tests with one ignored. After the change, `cargo test --locked -p fnv-combat --lib wu_ammo` passed five and `cargo test --locked -p fnv-game --lib projectile` passed two. The new engine launch regression and combined engine check are pending.
- The exact ammunition and health tables, final Focus tuning, and the gameplay checks against local animation assets remain open. No Windows artifact has been built for this revision.
- Next, check the patched movement engine and validate the native prone admission and movement bindings before extending projectile penetration or explosion cover.
