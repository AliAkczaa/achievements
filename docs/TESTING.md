# Validation

- `cargo test --locked`: 56 unit tests passed on Linux for V2. The tests cover catalog consistency, progress import/deduplication, migration, configuration, PE parsing, UI states, and the retained renderer.
- Windows x64 release DLL: built successfully with MSVC for this stable source. The public release build omits the optional `private-art` feature.
- Darner: user-run test of V2 code at commit `7c12f43` confirmed overlay loading, both hooks, and silent import of 23 progress reports. The stable packaging build was not separately exercised in-game.
- LARP: V1 was tested previously; V2 regression is pending. CNF-LARP/Vodka and controller runtime operation are untested.
- Renderer: offline V1/V2 benchmark results are recorded in [PERFORMANCE.md](PERFORMANCE.md); no in-game FG/MFG/VRR benchmark is claimed.

The captured numeric progress proves report capture and recovery only. It does not prove which catalog title corresponds to a numeric game ID.
