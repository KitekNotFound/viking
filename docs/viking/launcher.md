# The VIking launcher

## Look

- **Layout.** The primary views sit in a rail down the left side, under the helmet, instead of upstream's bar across the top. The page, the section tabs and the action bar with Play share the column to the right. The chosen view is a raised plate with a green edge. Nothing slants.
- **Colours.** The colours come from the logo:
  - night-steel ground;
  - silver text;
  - rune green (`#7dfa3c`) as the one action colour: Play and the chosen view;
  - horn cyan as the ready colour.

  This is the default theme: `ember` in `src/theme.css` and `src/palette.ts`, shown as "VIking". The other themes in Palette Studio are unchanged.
- **Type.** Bundled Archivo, wide and heavy for the name and Play. Normal case everywhere else.
- **Styles.** `src/viking.css` holds every override and loads last. `src/splash.css` is the startup animation.
- **Logo.** The project's logo (`logo-viking.png`, 1024×1024) is turned into transparent art by `scripts/viking-logo.py`, which turns the dark ground into transparency and keeps the glow:

  | File | Used for |
  |---|---|
  | `public/brand/viking-logo.png` | the startup splash |
  | `public/brand/viking-helmet.png` | the rail; the helmet alone, wordmark faded out |
  | `public/brand/viking-favicon.png` | the page icon |
  | `src-tauri/icons/icon.ico`, `icon.png` | the window and file icon: the helmet on a dark rounded tile |

## Differences from upstream

- **Name.** The product is VIking:
  - binaries `viking.exe` and `viking-launcher.exe`;
  - app identifier `app.viking.launcher`;
  - build ID `VIKING_BUILD_ID`.

  Credits to the people whose work VIking carries keep their original project names, as does every URL. So does the salt of every cache and approval digest: renaming those would throw away every player's prepared shaders and pending approvals.
- **Updates.** Updates are manual (`platform::UPDATES = false`). The upstream updater installs VODKA's releases. The update menu no longer links to upstream releases.
- **Problem reports.** "Report a problem" copies the diagnostics to paste on VIking's server, instead of opening upstream's issue form.
- **Community.** The rail's community button opens VIking's own Fluxer server.
- **4 GB cards.** Cards under 5 GiB get a "4 GB VRAM" preset, listed first.

## Building

```powershell
cd launcher
npx --yes pnpm@11.21.0 install --frozen-lockfile
npx --yes pnpm@11.21.0 build
cd src-tauri
$env:CARGO_TARGET_DIR = '..\..\target\launcher'; $env:VIKING_BUILD_ID = 'viking-dev'
cargo build --release --locked
```

Build `viking.exe` with the same `VIKING_BUILD_ID`. Put the launcher beside it as `viking-launcher.exe`. If the IDs differ, the launcher reports a core mismatch.

After the rename the NVIDIA driver profile must name `viking.exe`. Run `viking.exe nvprofile` once as administrator.
