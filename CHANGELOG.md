# Changelog

VIking starts from VODKA 0.8.1. Its own version numbers start again at 0.1.0.
For the history of the code VIking is built on, see the
[VODKA releases](https://github.com/skuza-oss/vodka/releases).

## 0.1.1 - Sharper picture, same speed

On a CPU-limited PC the graphics card has time to spare, so this release spends some of it where
it costs no memory and next to no frame time.

### Picture
- **Sharper textures** (Settings → Performance, on in every graphics preset): 16x filtering on the
  game's anisotropic samplers, so roads, floors and walls stay sharp further away. Adapted from
  AMER's `LARP_FORCE_AF`. No video memory and no shader change.
- The **4 GB VRAM** preset sharpens the upscaled picture a little more (0.4 instead of 0.2). FSR
  Performance draws 960x540 for a 1080p window, and RCAS brings back edges for well under a
  millisecond.

### Cards without ray tracing
- Ship the 64 builds of the replacement shaders for cards without DXR (`shader-replace/miss/`).
  0.1.0 left them out, so those cards dropped these replacements and translated the programs while
  playing. Cache impact: these programs are prepared once.

### CPU
- PC Setup has a **Power** row. It warns when a laptop runs on battery or in the Best power efficiency
  mode, which slow the CPU down a lot, and suggests Best performance otherwise. Advice only:
  VIking changes no Windows setting.

### Updates and builds
- An update moves the `shader-replace/miss/` builds of replacements it no longer ships into the
  update's backup folder, as it does for the other retired shaders.
- Builds from source refresh a shader folder made before the rename from VODKA again. Until now
  it was kept as a custom folder, so it kept old shaders.

### Ported from AURA and AMER
- **Darker, correct rooms on cards without ray tracing.** In daytime, rooms, windows and fog were
  lit by the sun as if there were no walls. The sun visibility rays of the indirect light now count
  as blocked, as in AURA. `LARP_MISS_SUN_GI=1` brings back the old look. Cache impact: two
  programs are translated again.
- **Even frame pacing** (Settings → Performance, off by default). Holds frames that would come too
  early, so motion looks smoother at low frame rates. Costs a little average FPS. Adapted from
  AURA's `LARP_EVEN_PACE`.
- **Fewer heap lookups per draw.** When the same descriptor heaps stay bound, a draw reuses the heap
  table it found last time instead of looking the heap up again, as in AMER.
  `LARP_FAST_HEAP_TABLES=0` turns it off.

## 0.1.0 - VIking pre-alpha

**Pre-alpha.** Expect rough edges. On a GTX 1650 Ti (4 GB) with an i7-10750H the game currently
runs at about 6 to 15 FPS without frame generation. The limit is the CPU, not the graphics card.

### Low-end PCs
- Add a **4 GB VRAM** graphics preset that keeps texture streaming, shadows and reflections within
  the memory of 4 GB cards. On the test machine it peaked at 3.96 GB of video memory.
- Keep every file VIking writes (shader cache, logs, settings, saves) under one data folder that you
  choose in the launcher. By default it sits on the same drive as `viking.exe`, so a full system
  drive no longer stops the game from starting.

### Launcher
- New look: dark slate background, VIking green accent, the VIking logo and a matching in-game overlay.
- Rename everything from VODKA to VIking: `viking.exe`, `viking-launcher.exe`, build markers and the
  window titles.
- Turn automatic updates off. Download new versions from the GitHub releases page.
- Copy diagnostics to the clipboard for bug reports instead of opening an issue page.
- Add links to the VIking community on Fluxer and to the Ko-fi support page.
- Remove the backup update server. Updates come only from VIking's GitHub releases.

### Credits
VIking exists because of the work of skuza and the VODKA contributors, and of the larp, Darner,
PengVIn and VIctory projects they built on. The ports above come from AURA 1.1.2 and from AMER by
MorizBrasco (both GPL-3.0). See the README for the full list.
