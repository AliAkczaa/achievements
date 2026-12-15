# Required achievement artwork

The 55 required images are numbered `1.png` through `54.png` and `55.png` (JPEG is also supported), using the project's provisional Sumo-local IDs. Row `55` is the locally derived Mythic aggregate icon, not a native game report ID. Every build validates and decodes the complete set at compile time, then embeds raw RGBA in `achievements.dll`; the game does not read these files at runtime. Missing, duplicate, malformed, or out-of-range images stop the build.

The source images are included in the repository.
