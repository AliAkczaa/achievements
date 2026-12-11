# Compatibility

## Tested

A private build from source revision `adf9aa0` was exercised in game with Cyberleek GTA VI Xbox 1.0.2.1 and LARP 1.3.0 Stable NVIDIA FULL. The user confirmed the overlay and smooth scrolling. Earlier runtime sessions confirmed hook loading, progress recovery, and deduplication.

The public/default DLL omits local achievement artwork and has not been separately exercised in game.

## Not tested

LARP 1.3.1 RC4, Vodka, CNF, Darner, and other runtimes have no runtime compatibility claim. The hook validates the expected executable/import identity and fails closed if checks do not match.
