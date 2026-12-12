<p align="center">
  <img src="docs/achievements-logo.png" alt="GTA VI Achievements Enhanced logo" width="128" height="128">
</p>

# GTA VI Achievements Enhanced

**Track. Unlock. Complete.**

An independent, local achievement overlay for GTA VI, developed by MowMiAli. **Stable V2: v2.0.0.**

## Features

- One self-contained Windows x64 DLL; no launcher, account, or runtime network connection.
- Local recovery and persistence of progress reported by the game.
- English and Polish interface and achievement text, hidden-achievement controls, filters, details, and Gamerscore.
- Achievement notifications, keyboard and XInput controller navigation.
- Cached scrolling renderer and embedded project logo.
- Optional build-time import of artwork supplied locally by the builder. The public source and default DLL omit third-party achievement artwork.

## Installation

Download `achievements.dll` from the [v2.0.0 release](https://github.com/AliAkczaa/achievements/releases/tag/2.0.0) and copy it into the existing `mods` folder used by a compatible runtime. No extra process, installer, environment variable, or resource directory is required. The mod creates its local configuration and progress files on first start.

The default data folder is `%LOCALAPPDATA%\GTA VI Achievements Enhanced`. Set `ACH_DIR` only if you want to use another folder. On first run, valid progress/configuration can be migrated from one unambiguous legacy LARP data folder when the new destination has no data; source files are left untouched. Conflicting legacy sources are not merged.

## Controls

| Input | Action |
|---|---|
| F4 | Open or close the overlay (default; configurable) |
| Backspace | Go back or close the overlay |
| Enter | Select, open details, expand, or reveal |
| Tab / Shift+Tab | Next / previous tab |
| Arrow keys / PgUp / PgDn | Navigate / scroll |
| XInput A / B | Select / go back |
| XInput D-pad | Navigate |
| XInput LB / RB | Change tab |
| Configured XInput chord | Open or close the overlay (default `LB+RB+DPadDown`) |

Escape remains available to the game. The overlay does not suppress game input. XInput controller input is implemented, but controller runtime operation has not been tested. PlayStation pads may work when Windows or Steam Input exposes them through XInput; direct DualShock/DualSense input is not implemented.

## Configuration

`config.ini` is created beside the local progress file on first launch. Changes take effect after restart.

| Option | Default | Values |
|---|---:|---|
| `language` | `auto` | `auto`, `en`, `pl`, `ru`, `uk`, `de`, `fr`, `es`, `it`, `pt-BR`, `tr`, `zh-CN`, `zh-TW` |
| `hidden` | `hide` | `hide` or `show` secret achievement details before unlock |
| `sound` | `on` | `on` / `off` |
| `sound_volume` | `0.65` | `0.0`–`1.0` |
| `scale` | `1.0` | `0.6`–`2.0` |
| `toast_seconds` | `7.0` | `2`–`15` seconds |
| `key` | `F4` | `F1`–`F24`, optionally with Ctrl/Shift/Alt, e.g. `Ctrl+Shift+F12` |
| `controller_toggle` | `LB+RB+DPadDown` | XInput chord of at least two buttons, or `off`; button aliases include D-pad directions, LB/L1, RB/R1, View/Back, Start, A/B/X/Y and PlayStation glyph names |
| `controller_glyphs` | `auto` | `auto`, `xbox`, or `ps`; controls labels only, not input mapping |

The chord must be pressed on one controller. Navigation buttons themselves are fixed. `auto` uses Xbox glyphs because XInput does not reliably identify controller type.

## Compatibility

| Runtime | Evidence |
|---|---|
| Darner | User-tested with V2 commit `7c12f43`: overlay, both capture hooks, and silent recovery of 23 reports confirmed. |
| LARP | An earlier V1 build was tested with LARP 1.3.0. V2 has not had a LARP regression run. |
| CNF-LARP / Vodka | Not runtime-tested. |
| Other runtimes | Compatibility is unconfirmed; shared implementation details alone are not proof. |

The hook validates game/provider identity and required PE imports/exports and stays disabled when checks fail. See [compatibility notes](docs/COMPATIBILITY.md). The numeric game-ID to display-record mapping remains provisional; see [metadata notes](docs/ACHIEVEMENTS.md).

## Building from source

Install stable Rust and the Visual Studio Build Tools C++ x64 toolchain. From Windows PowerShell at the repository root:

```powershell
rustup target add x86_64-pc-windows-msvc
cargo test --locked --target x86_64-pc-windows-msvc
cargo build --locked --release --target x86_64-pc-windows-msvc
```

The DLL is written to `target/x86_64-pc-windows-msvc/release/achievements.dll`. Host-side tests can also be run on Linux with `cargo test --locked`. The default build is self-contained and contains no third-party achievement artwork. For locally supplied art, follow [Private artwork build instructions](docs/PRIVATE_ARTWORK.md). The opt-in `private-art` feature embeds files at compile time; the game does not load them from disk.

## Known limitations

- The game reports numeric IDs and percentages. Mapping IDs to catalog titles, descriptions, Gamerscore, secret flags, and artwork is not independently verified. Catalog order is not proof.
- The catalog includes 54 game-reported records. “Vice Got a Price!” is a local 0G completion aggregate with no native game report ID.
- Metadata is triangulated from public community lists, not an official Microsoft export. Polish achievement text is a community translation.
- Controller runtime use, direct PlayStation input, input suppression, Windows idle cost, in-game frametime, DLSS FG/MFG, Streamline, and VRR/G-Sync have not been verified.
- V2 runtime testing is confirmed on Darner only; see the compatibility table above.

## Credits & License

**Developed by MowMiAli.** Based on the MIT-licensed [Sumo1433/larp-achievements](https://github.com/Sumo1433/larp-achievements); original author and copyright notices are preserved.

Special thanks to [alonesch](https://github.com/alonesch/ViceTrack) for technical reference, [LARP City](https://github.com/larpcity/larp) developers and contributors, [zorde23](https://github.com/larpcity/larp/pull/3313) and [Amzi-01](https://github.com/larpcity/larp/pull/4686) for achievement-related proposals, and GTABase as the artwork source credited by ViceTrack. These acknowledgements do not imply direct involvement in this project.

The source code is distributed under the [MIT License](LICENSE); dependency notices are in [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt). MIT covers the code, not third-party metadata or artwork. This unofficial community project is not affiliated with Rockstar Games, Take-Two Interactive, or Microsoft.
