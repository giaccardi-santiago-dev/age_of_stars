# Age of Stars — Engineering & Architecture Guardrails

1. **Engine & Build:** Target Bevy 0.20. Always verify changes with `cargo check --features bevy/dynamic_linking` and `cargo test`.
2. **Command Pattern (Multiplayer-Ready):** Never mutate simulation components directly from input handlers or UI callbacks. Serialize player actions into `PlayerCommand` and execute them inside `FixedUpdate`.
3. **Network-Safe IDs:** Reference entities across components and commands using `NetId` and `NetIdMap`, never raw `Entity` handles inside serialized structs.
4. **Headless Simulation Decoupling:** Keep simulation data (`Hull`, `StandingOrder`, `CombatStance`, `GridTile`) 100% separate from rendering (`Mesh3d`) and audio components.
5. **Module Isolation:** Implement new systems in dedicated submodules (`src/galaxy.rs`, `src/data.rs`, `src/camera.rs`) rather than crowding `src/main.rs` so parallel Git worktrees merge cleanly.
