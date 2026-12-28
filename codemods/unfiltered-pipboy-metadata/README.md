# Unfiltered Pip-Boy Metadata Bridge 0.2.0
**Source only, not a compiled mod.** Exact upstream tag v0.10.2, Code Mod API 0.3. Rust SDK/WIT forms getters provide name, form type, base record value and base record weight. Inventory still provides aggregate form/count; no instance data, damage, effective price, condition or DPS. No game.write, no script calls, no native menu changes. Caller restricted to unfiltered-pipboy; no writes or storage.

## Build gate (not performed in authoring environment)
From this directory with Rust and network access to the exact tag and dependencies:
```sh
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2
```
Review generated Cargo.lock and exact source revision; retain the lockfile for reproducibility. Copy target/wasm32-wasip2/release/unfiltered_pipboy_metadata.wasm to mod.wasm alongside codemod.toml in a separate package directory. Validate with the exact 0.10.2 fnvtool codemod check command. Do not install the source-only folder as a working mod. Run Rust tests where the guest SDK supports native tests, or use a compatible test harness; no Rust tests have run here. Verify actual interop authorization, host getters, load order, callback/fuel limits and form data in game. Both packages must be enabled to use metadata; preview degrades to ID/count if the bridge is absent or fails. Keep existing native Pip-Boy/UI mods. No Nightly or co-op profile changes.
