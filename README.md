<p align="center">
  <img src="launcher/public/brand/viking-logo.png" alt="VIking" width="280">
</p>

<p align="center">
  A launcher and Xbox Series compatibility layer for low-end Windows PCs.<br>
  Built for 4 GB graphics cards, 6-core laptop processors and 16 GB of RAM.
</p>

<p align="center">
  <a href="https://fluxer.gg/aiDnzPjs">Community on Fluxer</a> ·
  <a href="https://ko-fi.com/viking6">Support on Ko-fi</a> ·
  <a href="docs/viking/user-guide.md">User guide</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

---

VIking runs the title from an Xbox Series copy that you own and tries to keep it inside the memory
of a 4 GB card. It is a fork of [VODKA](https://github.com/skuza-oss/vodka) by **skuza** and its
contributors, and keeps everything VODKA does. VIking adds a preset, defaults and a launcher made for
machines that VODKA's 8 GB minimum leaves out.

> [!IMPORTANT]
> **Pre-alpha.** VIking is not playable at 30 FPS yet. Read [Where it stands](#where-it-stands) before
> you download anything.

> [!NOTE]
> This repository and its release files contain **no game files**, game code, assets, saves, keys or
> proprietary SDK binaries, and VIking does not remove or bypass any copy protection. You need your own
> legally obtained copy of the title. VIking is not affiliated with, endorsed by or connected to the
> game's developer or publisher.

## Where it stands

One test machine so far: GTX 1650 Ti (4 GB), Core i7-10750H, 16 GB of RAM, Windows 11.

| | Result |
| --- | --- |
| Starts and reaches gameplay | Yes |
| Video memory with the 4 GB preset | 3.96 GB at peak |
| Frame rate, no frame generation | **6 to 15 FPS** |
| CPU load | 100% |
| GPU load | about 60% |
| Bottleneck | CPU: translating the game's command lists takes 65 to 130 ms per frame |

The graphics card is waiting on the processor, so lowering graphics settings further barely helps.
The work now goes into the CPU side: spreading command list translation across more threads and
deferring the lists that can wait. 30 FPS is the goal, not a promise.

If you have a 4 GB card, test results are the most useful thing you can send. Post them in
`#performance` on [Fluxer](https://fluxer.gg/aiDnzPjs) with your GPU, CPU, RAM and driver version.

## What VIking changes

- **4 GB VRAM preset.** Series S profile, FSR Performance, a 30 FPS cap, textures two levels down,
  low shadows, reflections and water, and no frame generation. It is offered only on cards with under
  5 GB of memory. The launcher's memory estimate is calibrated against a real run on a 4 GB card.
- **One data folder you choose.** The shader cache, logs, settings and saves all go under one folder.
  By default it sits on the same drive as `viking.exe`, so a full system drive does not stop the game.
  See [storage](docs/viking/storage.md).
- **Cards without ray tracing.** GTX 16 series cards have no DXR tier 1.1. VIking runs without ray
  tracing there. See [no-DXR](docs/viking/no-dxr.md).
- **Its own launcher.** New look, the VIking logo, a matching in-game overlay, and links to the
  community and support pages. See [launcher](docs/viking/launcher.md).
- **No automatic updates.** The launcher never downloads anything on its own. New versions are
  published on this repository's [releases page](../../releases).

## Requirements

- Windows 10 or 11, 64-bit.
- A CPU with AVX2 (x86-64-v3). Intel 4th gen (Haswell) or newer, AMD Ryzen or newer.
- A Direct3D 12 GPU with Shader Model 6.6, enhanced barriers and Resource Binding Tier 3. The test
  card is an NVIDIA GTX 1650 Ti. 4 GB cards from AMD and Intel are untested.
- 16 GB of RAM, with the Windows page file turned on.
- Several GB of free space on the drive that holds the VIking data folder, for the shader cache.
- Microsoft Edge WebView2 Runtime for the launcher. It ships with Windows 11.
- Your own copy of the Xbox Series title.

## Install

1. Download `viking-win64.zip` and `SHA256SUMS.txt` from the [releases page](../../releases).
2. Check the download: run `Get-FileHash -Algorithm SHA256 .\viking-win64.zip` in PowerShell and compare
   the result with the line in `SHA256SUMS.txt`.
3. Extract the ZIP to its own folder, outside the game folder, for example `D:\VIking`.
4. Start `viking-launcher.exe`. Choose your game folder and the data folder in
   **Settings → Launcher → Folders**.
5. Under **System → Runtimes**, let the launcher install the Direct3D 12 Agility SDK and FSR.
6. In **Settings → Graphics**, pick the **4 GB VRAM** preset and select **Play**.

The first start translates and compiles the game's shaders. It can take a long time and stutter
heavily. Later starts reuse the shader cache.

## Tips for 4 GB cards

- Plug the laptop in and use the Windows **Best performance** power mode. On battery the CPU is
  throttled, and the CPU is the limit.
- Close browsers and overlays before playing. Each one takes video memory and CPU time.
- Run `viking.exe nvprofile` once as administrator on NVIDIA cards. It raises the driver's shader heap
  for `viking.exe`.
- Keep the data folder on an SSD. Shader cache reads from a hard disk cause long stutters.
- **F9** shows FPS and frame times in game, **F10** opens the in-game settings.

The [4 GB performance notes](docs/viking/performance-4gb.md) explain the measurements and what is
being worked on.

## Build from source

You need Rust through rustup (the toolchain is pinned in `rust-toolchain.toml`), Visual Studio Build
Tools with the C++ x64 workload and the Windows SDK, an x64 DirectX Shader Compiler, Node.js 24 and
pnpm 11. Run the checks, then package:

```powershell
.\scripts\check.ps1
```

```powershell
.\scripts\build-release.ps1 -SkipInstaller
```

The release script writes `viking.exe`, `viking-launcher.exe` and the replacement shaders to `dist\`.
Keep them together. The [user guide](docs/viking/user-guide.md#build-from-source) covers the options.
None of the checks need game files.

## Community and support

- **[Fluxer](https://fluxer.gg/aiDnzPjs)**: help, bug reports, test results and development news.
- **[Ko-fi](https://ko-fi.com/viking6)**: if VIking is useful to you, support pays for test hardware
  and development time. It is optional and unlocks nothing.
- Bugs can also go to this repository's issues. Select **Copy diagnostics** under **System** or
  **Logs** in the launcher and paste the result. Personal paths are removed.

Piracy, cracks and requests for game files are not allowed in any VIking space.

## License and credits

VIking is licensed under **GPL-3.0-or-later**, like VODKA and larp. Third-party source keeps its own
notices. See [LICENSE](LICENSE).

VIking would not exist without the people below. Everything they made is theirs; VIking only tunes it
for smaller machines.

- **[VODKA](https://github.com/skuza-oss/vodka)**, by **skuza** and contributors: the base of VIking.
- **[VIctory](https://github.com/Marvisak/VIctory)**, by Marvisak and contributors: the original Xbox
  Series compatibility layer.
- **[XCL](https://github.com/ivall/xcl)**, by ivall and contributors: a reference for title behavior.
- **[larpcity/larp](https://github.com/larpcity/larp)** and its contributors (GPL-3.0-or-later): dozens
  of CPU, GPU, DXR, shader and correctness improvements.
- **larp (CNF build)**, by roystonfernz21 and contributors: VODKA's direct source base.
- **[gamingwithhomie/larp](https://github.com/gamingwithhomie/larp)** (Community Enhanced larp):
  correctness, stability, performance and screen-effect fixes.
- **[larp-more-better](https://github.com/larp-more-better/larp-more-better)** (GPL-3.0-or-later):
  **EmanuelErnesto** provided single-pass mip-0 detiling and direct DirectStorage reads.
- **Darner**, by TrustNo1 and contributors: mouse and keyboard bindings, 1:1 mouse look, map and menu
  hooks, post-processing toggles, and the benchmark baseline.
- **PengVIn**, by joshdude (GPL-3.0-or-later): Linux PCIe and Resizable BAR diagnostics, ANSI-aware log
  search, and the sharded texture layout cache.
- **[VI-Ultrawide](https://github.com/outcome/VI-Ultrawide)**, by outcome: ultrawide and any-resolution
  support with a scaled HUD.
- **[MFG-Unlocker](https://github.com/dashdogy/MFG-Unlocker)**, by dashdogy: native DLSS Frame
  Generation on RTX 20/30/40 cards.
- **[OceanDrive](https://oceanport.site/SpaYco/OceanDrive)**, by SpaYco and contributors (GPL-3.0):
  async PSO compilation, stall diagnostics and the NVIDIA shader-heap profile.
- **GIMZZY** (GPL-3.0-or-later): the audio crackling fixes and RAM/VRAM leak and settle-hitch fixes.
- **DropItLikeItsHot** (RicerBoy), **MiniXS** (Androtim) and **Boxon** (CaullenOmdahl), all
  GPL-3.0-or-later: filled levels, descriptor fixes, dirty tracking and worker scheduling.
- **[@frizzynero](https://github.com/nerofrizzy)**: the shader cache write fallback and sun-shadow tile
  packing from [Whiskey](https://github.com/nerofrizzy/Whiskey).
- **oVolkra**, **wh0am-i**, **borxR**, **YCX81**, **CreativeNa**, **VGLALALA**, **geektechniquestudios**
  and **rinsrevenge**: fixes, designs and reports credited in the
  [VODKA repository](https://github.com/skuza-oss/vodka).
- **DarlingLucia** 2.4.19: the Low Spec settings the 4 GB preset is adapted from.
- **AURA** 1.1.2 (GPL-3.0): the blocked sun rays for indoor light on cards without ray tracing, and
  even frame pacing.
- **AMER** by MorizBrasco (GPL-3.0): the fast heap table check.
