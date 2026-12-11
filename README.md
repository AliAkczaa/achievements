<p align="center">
  <img src="docs/achievements-logo.png" alt="GTA VI Achievements Enhanced logo" width="128" height="128">
</p>

# GTA VI Achievements Enhanced

**Track. Unlock. Complete.**

An independent, local achievement overlay for GTA VI, developed by MowMiAli. **Version: v1.0.0-beta.1.**

## Features

- One self-contained Windows x64 DLL; no launcher, account, or runtime network connection.
- Local tracking and recovery of progress reported by the game.
- English and Polish interface and achievement text, hidden-achievement controls, filters, details, and Gamerscore.
- Achievement notifications, keyboard and XInput controller navigation.
- Cached rendering for scrolling and embedded project branding.
- Optional compile-time import of artwork supplied locally by the builder. The public source contains no third-party achievement artwork.

## Installation

Build the DLL using the instructions below, then copy only `achievements.dll` to the existing `mods` folder used by a compatible runtime. No extra files or installation process are required. The mod creates its local configuration and progress files on first launch.

## Controls

| Input | Action |
|---|---|
| F4 | Open or close the overlay |
| Backspace | Go back or close the overlay |
| Enter | Select, open details, expand, or reveal |
| Tab / Shift+Tab | Next / previous tab |
| Arrow keys / PgUp / PgDn | Navigate / scroll |
| XInput A / B, D-pad, LB / RB | Select / back, navigate, change tab |

Escape remains available to the game. The overlay does not claim to suppress game input. PlayStation controllers are supported only when another input layer presents them as XInput; direct DualShock/DualSense input is unconfirmed.

## Configuration

On first launch the mod writes `config.ini` beside its local progress data. Supported options are `language`, `hidden`, `sound`, `sound_volume` (0–1), `scale` (0.6–2.0), `toast_seconds` (2–15), and `key` (F1–F12; default F4).

## Compatibility

The current private build from source revision `adf9aa0` was exercised in game with Cyberleek GTA VI Xbox 1.0.2.1 and LARP 1.3.0 Stable NVIDIA FULL; the latest test confirmed smooth list scrolling. The public build omits private artwork and has not itself received a separate in-game run.

LARP 1.3.1 RC4, Vodka, CNF, Darner, and other runtimes have not been tested. The project aims to remain runtime-independent, but compatibility is not implied by that goal. The achievement hook checks the expected game image/imports and stays disabled when those checks fail.

## Building from source

Install stable Rust, the `x86_64-pc-windows-gnu` Rust target, and a MinGW-w64 x64 linker. From the repository root run:

<pre><code>rustup target add x86_64-pc-windows-gnu
cargo test --locked
cargo build --locked --release --target x86_64-pc-windows-gnu</code></pre>

The DLL is written to `target/x86_64-pc-windows-gnu/release/achievements.dll`. The default public build is self-contained and contains no third-party achievement images. The optional `private-art` feature embeds PNG/JPEG files placed locally in `pack/private-icons/`; use only assets you have permission to use, and do not redistribute a build containing uncleared artwork.

## Known limitations

- The game reports numeric IDs and percentages. The mapping from reported IDs to catalog titles, descriptions, Gamerscore, secret flags, and artwork is still provisional; matching catalog order is not proof.
- The catalog contains 54 game-reported records. “Vice Got a Price!” is a local 0G completion aggregate and has no game report ID.
- Achievement metadata is triangulated from public community lists, not an official Microsoft export. Polish achievement text is a community translation.
- The public repository and default build omit Rockstar achievement artwork.
- A recovered achievement may have no known unlock date. Input suppression, direct PlayStation input, and runtime performance with Frame Generation/VRR have not been verified.

## Credits &amp; License

**Developed by MowMiAli.** Based on the MIT-licensed [Sumo1433/larp-achievements](https://github.com/Sumo1433/larp-achievements), whose original author and copyright notices are preserved.

Special thanks to [alonesch](https://github.com/alonesch/ViceTrack) for technical reference, [LARP City](https://github.com/larpcity/larp) developers and contributors, [zorde23](https://github.com/larpcity/larp/pull/3313) and [Amzi-01](https://github.com/larpcity/larp/pull/4686) for their LARP achievement-related proposals, and GTABase as the artwork source credited by ViceTrack. These acknowledgements do not imply direct involvement in this project.

The source code is distributed under the [MIT License](LICENSE); dependency notices are in [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt). This license does not grant rights to third-party metadata or artwork.

*Made by a fan, for the fans.*

Unofficial community project. Not affiliated with Rockstar Games, Take-Two Interactive, or Microsoft.
