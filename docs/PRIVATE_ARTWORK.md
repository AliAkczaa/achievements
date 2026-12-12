# Optional private artwork build

The public source and default DLL intentionally contain no third-party achievement artwork. The project does not download artwork automatically.

## Obtain and prepare files

1. Obtain image files only from a source and under terms that allow your intended use. [GTABase's GTA VI achievement guide](https://www.gtabase.com/articles/gta-6/gta-6-achievements-trophies-list-ps5-xbox-series) lists the achievement cards and is the source credited by ViceTrack for its thumbnails. You can save the corresponding card image locally where the site's terms and rights allow; the credit is provenance, not permission to redistribute it. Check the rights and terms yourself before using or sharing any asset.
2. Save the images locally as PNG or JPEG, at most 1024 × 1024 pixels and 4 MiB each.
3. Name each file by its **local catalog row**, not by a presumed game report ID: `1.png` through `54.png` (or `.jpg` / `.jpeg`). The row-to-runtime-ID mapping is still provisional. `55.png` is the optional local 0G Mythic completion icon; Mythic has no native game report ID.
4. Put the files in `pack/private-icons/`. Create that folder if needed. Keep any source/permission notes in `pack/private-icons/CREDITS.local.txt`.

No downloader or scraper is included. If an image cannot be lawfully saved from its source, do not bypass access controls or use it. Do not copy artwork into a public commit or release DLL unless the relevant rights holder has granted permission for that distribution.

## Build

From the repository root, build with the optional feature enabled:

```powershell
cargo build --locked --release --features private-art --target x86_64-pc-windows-msvc
```

The images are validated, decoded during compilation, and embedded into `target/x86_64-pc-windows-msvc/release/achievements.dll`; the running game does not read the image files. Without `private-art`, the build ignores local art and uses built-in fallback icons.

The patterns in `.gitignore` exclude local PNG/JPEG files and `CREDITS.local.txt`. Verify before committing:

```sh
git status --short --ignored pack/private-icons
```

This build option does not change the license or ownership of the supplied artwork.
