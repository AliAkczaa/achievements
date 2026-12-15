<p align="center">
  <img src="docs/assets/banner.png" alt="GTA VI Achievements Enhanced — More than just achievements. — V3.1" width="100%">
</p>

<p align="center">
  <img src="docs/assets/version.svg" alt="V3.1.0">
  <img src="docs/assets/platform.svg" alt="Windows x64">
  <img src="docs/assets/achievements.svg" alt="55 achievements">
  <img src="docs/assets/languages.svg" alt="12 languages">
  <img src="docs/assets/controller.svg" alt="Controller support">
</p>

<p align="center"><a href="https://github.com/AliAkczaa/gta-vi-achievements-enhanced/releases/latest"><b>Download for Windows</b></a> · <a href="#install-or-update">Installation</a> · <a href="#controls">Controls</a> · <a href="README.pl.md">Polski</a></p>

# GTA VI Achievements Enhanced

Press **F4** to see what you’ve unlocked and what to tackle next. Track all 55 achievements, explore detailed game statistics for Jason and Lucia, and follow your progress toward 100% completion. One Windows x64 DLL. No account and no runtime network connection.

<p align="center"><img src="docs/assets/features.png" alt="Achievements, Extended Statistics, and 100% Completion Tracking" width="100%"></p>

## Inside the overlay

These previews use the native Windows renderer with synthetic progress and save data. Open any preview at full size to read the details.

### Achievements

- 54 game achievements worth 1000G, plus a local 0G Mythic award for unlocking them all
- Progress recovery and local persistence
- Unlock notifications, secret achievements, filters, and detailed conditions

| Achievement list | Achievement details |
|---|---|
| ![Achievement list](docs/assets/previews/list.png) | ![Achievement details](docs/assets/previews/detail.png) |

<p align="center"><img src="docs/assets/previews/toast.png" alt="Achievement unlocked notification" width="70%"></p>

### Extended Statistics

Compare Jason and Lucia side by side or select one character to inspect their Criminal Profile. Shared statistics stay in the general view.

| Category | What you can check |
|---|---|
| Overview | Play time, distance traveled and game progress |
| Character Development | Fitness levels, Criminal Profile and relationship meter |
| Finances | Bank balance, cash, earnings and spending |
| Combat & Police | Combat totals and wanted history across six levels |
| Travel & Vehicles | Distances, travel time and vehicles |
| Activities | Participation and activity counters |
| Collections & Discovery | Collectibles and map exploration |
| Records & Favorites | Personal records and identified favorites |

![Statistics overview](docs/assets/previews/overview.png)

| Character comparison | Criminal Profile |
|---|---|
| ![Character development](docs/assets/previews/development.png) | ![Criminal Profile](docs/assets/previews/profile.png) |

### Statistics at a glance

V3.1 includes 249 catalogued statistics and 18 dynamic wanted-level counters across eight categories. The examples below use synthetic preview data.

| Finances | Combat and pursuits | Travel and vehicles | Activities | Collections | Records and favorites |
|---|---|---|---|---|---|
| ![Finances](docs/assets/previews/finances.png) | ![Combat](docs/assets/previews/combat.png) | ![Travel](docs/assets/previews/travel.png) | ![Activities](docs/assets/previews/activities.png) | ![Collections](docs/assets/previews/collections.png) | ![Records and favorites](docs/assets/previews/records.png) |

### 100% Completion Tracking

Follow 35 checklist entries across story, exploration and discovery. Look for `≈` beside estimates and `—` where no reliable reading is available. The live total and latest save are shown separately.

![100% checklist](docs/assets/previews/completion.png)

## What’s new in V3.1

V3.1 expands the statistics catalog to 249 statistics and 18 dynamic per-level counters. It improves verified save-value presentation, finance grouping, police and combat sections, travel, activities, collections, records, scrolling, and the general, Jason, and Lucia views across all eight categories. V3.0 introduced the 100% checklist, Extended Statistics, save-backed character data and Criminal Profile, twelve UI languages, and the dark-and-gold interface. See [the changelog](CHANGELOG.md).

## Install or update

1. Download `achievements.dll` from the [latest release](https://github.com/AliAkczaa/gta-vi-achievements-enhanced/releases/latest).
2. Close the game and place the DLL in the loader’s `mods` folder. For updates, replace the existing `achievements.dll`.
3. Keep only one copy of this mod in the loader folder, then start the game.

The mod stores progress and configuration locally in `%LOCALAPPDATA%\GTA VI Achievements Enhanced`. Existing legacy data can be migrated when there is one clear source. Source files are left untouched.

## Controls

| Action | Keyboard | Controller |
|---|---|---|
| Open or close | F4 | LB + RB + D-pad Down |
| Go back | Backspace | B |
| Select | Enter | A |
| Change tab | Tab / Shift+Tab | LB / RB |
| Navigate | Arrows | D-pad |
| Filter or character | Space | Y |

The keyboard toggle is configurable. XInput controllers use Xbox prompts by default. Controller chords must be pressed on one device. Native DualShock 4, DualSense, and DualSense Edge report parsing is implemented. Physical controller testing for this release is not claimed. Analog menu navigation is not implemented.

## Settings and languages

Choose English, Polish, Russian, Ukrainian, German, French, Spanish, Italian, Brazilian Portuguese, Turkish, Simplified Chinese or Traditional Chinese. Set `language` to `auto`, `en`, `pl`, `ru`, `uk`, `de`, `fr`, `es`, `it`, `pt-BR`, `tr`, `zh-CN`, or `zh-TW`. Other settings include scale, sound and volume, toast duration, secret details, controller glyphs, and best-effort input isolation. Edit `config.ini` beside the local data after first launch. Changes apply after restart.

<details>
<summary>Configuration defaults and ranges</summary>

| Setting | Default | Options |
|---|---|---|
| `scale` | 1.0 | 0.6–2.0 |
| `hidden` | hide | hide / show |
| `sound`, `sound_volume` | on, 0.65 | on / off, 0–1 |
| `toast_seconds` | 7 | 2–15 |
| `key` | F4 | F1–F24 with optional Ctrl, Shift or Alt |
| `controller_toggle` | LB+RB+DPadDown | Two or more buttons, or off |
| `controller_glyphs` | auto | auto / xbox / ps |
| `input_isolation` | on | on / off |

</details>

## Compatibility

| Loader | Verified scope |
|---|---|
| LARP | Earlier builds reported working. V3 Game Completion tested in game. |
| Darner | V2 overlay, capture and progress recovery tested in game. |
| Vodka and MiniXS | Earlier builds reported working. Exact versions unknown. |
| Other loaders | Untested. |

Full V3.1.0 compatibility is unconfirmed on all loaders. Hooks stay disabled when executable or import checks fail.

## Privacy and limitations

Achievement progress is observed locally and saved locally. A background worker checks local saves every 60 seconds and caches the latest readable statistics. Save changes can take up to a polling cycle to appear. The 100% page reads live progress while open. It does not write to the game or saves. The DLL makes no runtime network requests.

The selected save cannot be conclusively matched to the live memory reading. Some checklist counts are estimates. Achievement ID-to-title mapping is provisional apart from the documented meditation correlation. Input isolation covers checked host imports and does not block Raw Input, every mouse path, or every controller API. Windows frametime and full current-V3 gameplay compatibility remain unverified.

## Build from source

Windows x64 with Visual Studio C++ tools and Rust:

```powershell
rustup target add x86_64-pc-windows-msvc
cargo test --locked --target x86_64-pc-windows-msvc
cargo build --locked --release --target x86_64-pc-windows-msvc
```

All 55 artwork files are bundled in `pack/achievement-icons/`. Every standard build embeds them. A missing or invalid image stops compilation. See [artwork build requirements](docs/ACHIEVEMENT-ARTWORK.md). The output is `target/x86_64-pc-windows-msvc/release/achievements.dll`.

## Credits

<details>
<summary>View the About screen</summary>

![About screen](docs/assets/previews/about.png)

</details>

Created and maintained by **MowMiAli**. Built on the MIT-licensed Sumo1433/SumoNoir achievement project. Research references include Kerosene, Save Garage, GTA VI Hash Database, LARP Launcher, and GTA VI Explorer. Project contributors, source attribution, and third-party assets are listed in [CREDITS.md](CREDITS.md).

Unofficial community project. Not affiliated with Rockstar Games, Take-Two Interactive, or Microsoft.
