# Achievement artwork build requirements

Every production and test build includes the same 55 achievement images in `achievements.dll`. There is no reduced-art or artwork feature flag. `build.rs` validates the complete set and fails compilation if the source directory is absent, any row from 1 through 55 is missing or duplicated, or an image is invalid or exceeds the supported size limits.

## Local build inputs

The source images are kept in `pack/achievement-icons/` as rows `1` through `55`, in PNG or JPEG format. Row 55 is the local 0G Mythic completion icon; it is not a game-reported achievement ID. The source images are tracked. See [credits](../CREDITS.md) for attribution.

A complete checkout includes all 55 files for tests, previews and release builds. The build decodes them during compilation and embeds the resulting RGBA pixels; the running mod does not load source art from disk.

## Standard commands

From a Windows x64 Visual Studio developer shell:

```powershell
cargo test --locked --target x86_64-pc-windows-msvc
cargo build --locked --release --target x86_64-pc-windows-msvc
```


Image constraints: PNG/JPEG, dimensions from 1 through 1024 pixels per side, maximum 4 MiB per source file, and 32 MiB maximum total decoded RGBA data.
