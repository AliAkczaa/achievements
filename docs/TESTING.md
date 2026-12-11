# Testing

For the latest public snapshot, `cargo test --locked` passed all 49 unit tests. The offline PL/EN simulator generated its UI and toast previews using only synthetic sample progress. A release-profile Windows GNU target `cargo check` and the optional scroll-profile example check both passed.

The full Windows DLL link was not run in this WSL environment because the MinGW-w64 linker is not installed. The target game has been exercised with the private build from `adf9aa0`; the public/default build has not been separately run in game. Offline tests do not verify runtime compatibility, game-ID mapping, controller input in game, audio output, desktop composition, or FG/VRR performance.
