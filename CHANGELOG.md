# Changelog

## 2.0.0 — V2 stable (December 12, 2026)

- Added runtime-neutral local storage and safe one-time migration from an unambiguous legacy data folder; `ACH_DIR` remains supported.
- Added configurable keyboard/XInput overlay toggles and controller glyph preferences.
- Matched prepared title/provider images by their shared content IDs while retaining executable, PE, hash, export, and hook rollback checks.
- User-tested on Darner: overlay, both achievement hooks, and silent initial recovery of 23 reports.
- Kept a single self-contained DLL, local progress, and the optimized retained renderer.
- Default builds omit third-party achievement artwork. Optional locally supplied art is documented in [PRIVATE_ARTWORK.md](docs/PRIVATE_ARTWORK.md).
- Achievement ID-to-title mapping remains provisional; Vodka/CNF-LARP and in-game FG/MFG/VRR performance are not verified.

## 1.0.0-beta.1 — V1 baseline

- First public beta based on the MIT-licensed Sumo1433 `larp-achievements` 2.1.0 codebase.
