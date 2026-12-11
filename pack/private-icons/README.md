# Private build icons

Place locally obtained achievement art here as `1.png` through `54.png` or `1.jpg` through `54.jpg`, using the project's provisional Sumo-local IDs. Row `55` (`55.png`/`.jpg`) is the locally derived Mythic aggregate icon, not a native game report ID. The build validates and decodes PNG/JPEG at compile time, then embeds raw RGBA in `achievements.dll`; the game does not read these files at runtime.

This repository contains no third-party art. ViceTrack's 55 JPEGs are Rockstar-style achievement thumbnails hosted by GTABase; its own credits say they were sourced there and that its maintainer confirmed inclusion in ViceTrack. That does not grant this repository redistribution rights. A local private build may import them for personal testing, but do not commit the image files or publish a DLL containing them without permission from the rights holder. Keep `CREDITS.local.txt` beside imported art with its source and permission basis.
