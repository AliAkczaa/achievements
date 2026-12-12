# Compatibility

| Runtime / build | Status |
|---|---|
| Darner | User-tested with V2 code at `7c12f43`: overlay, both capture hooks, and silent initial recovery of 23 reports worked. The final stable packaging build has not had a separate in-game run. |
| LARP 1.3.0 | An earlier V1 DLL was tested. V2 has not had a LARP regression run. |
| CNF-LARP / Vodka | Not runtime-tested. |
| Other loaders/runtimes | Compatibility is unconfirmed. |

The tested game build was Cyberleek GTA VI Xbox 1.0.2.1. The hook identifies prepared images by shared content ID and then performs binary identity, PE, hash, export, and IAT checks. A runtime name or matching filename prefix is not sufficient. Failed or ambiguous checks leave capture disabled.

The project aims to work across runtimes that preserve the required game/provider interfaces; this is a design goal, not a compatibility guarantee. The overlay may still load when achievement capture cannot be safely enabled.

XInput controls are implemented but have not been runtime-tested. PlayStation glyphs are a display option; direct DualShock/DualSense input is not implemented. Input is not globally blocked, and Escape remains available to the game.
