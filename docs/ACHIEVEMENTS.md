# Achievement data

The catalog contains 54 game-reported records plus the local 0G “Vice Got a Price!” completion aggregate. Achievement names, descriptions, Gamerscore, and secret flags are triangulated from public Xbox-derived lists and community catalogs; the project does not have an official Microsoft metadata export. Polish achievement text is a community translation, not an official localization.

The runtime reports numeric IDs and completion percentages. Their mapping to catalog names, descriptions, Gamerscore, hidden flags, and artwork is **not independently verified**. Existing catalogs use positional rows, which do not prove the live mapping. Do not treat matching achievement counts or total Gamerscore as proof.

The Mythic aggregate is derived from all 54 native records. It has no game report ID and is never persisted as a game event.

Sources used for catalog research include [GTA6DB](https://gta6db.io/trophies), [TrueAchievements](https://www.trueachievements.com/game/Grand-Theft-Auto-VI/achievements), the [GTABase achievement guide](https://www.gtabase.com/articles/gta-6/gta-6-achievements-trophies-list-ps5-xbox-series), [Sumo1433/larp-achievements](https://github.com/Sumo1433/larp-achievements), and [alonesch/ViceTrack](https://github.com/alonesch/ViceTrack). These sources corroborate catalog content but do not establish the runtime ID crosswalk. Metadata/source licenses are separate from the MIT license for code; see `pack/achievements/CREDITS.txt`.

Third-party achievement artwork is not included in the repository or default build. See [PRIVATE_ARTWORK.md](PRIVATE_ARTWORK.md) for the optional local import workflow and its limitations.
