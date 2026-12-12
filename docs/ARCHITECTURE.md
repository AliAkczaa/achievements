# Architecture

The mod is a standalone Rust `cdylib`. It observes the game's existing achievement progress reports and uses the existing runtime's DLL loader; it does not calculate mission, kill, or travel conditions itself.

Before enabling capture, the hook validates the target game/provider identity, PE structure, required exports, import slots, and hashes. Prepared module filenames are used to find candidates only; their shared content IDs and binary checks establish identity. Hook installation is conditional and rolls back the first IAT change if the second cannot be installed. Any failed validation leaves capture disabled.

Progress is stored locally in the existing text format with a backup and guarded atomic writes. Updates keep the highest reported percentage and do not assign a real unlock date to recovered progress. The initial import uses a short-settle heuristic because the game provides no explicit “initial sync complete” marker.

The menu retains cached panel/card rasters while scrolling. Metadata, translations, the project logo, UI, and notification sound are embedded in the DLL. The default build has fallback achievement icons; locally supplied art is an explicit build-time option described in [PRIVATE_ARTWORK.md](PRIVATE_ARTWORK.md).

The 55th “Vice Got a Price!” row is a local 0G completion aggregate derived from the 54 title-owned records. It is not assigned a native report ID or written as a game event.
