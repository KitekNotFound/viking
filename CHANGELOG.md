# Changelog

VIking starts from VODKA 0.8.1 and keeps its version number until the first VIking release.
For the history of the code VIking is built on, see the
[VODKA releases](https://github.com/skuza-oss/vodka/releases).

## 0.8.1 - VIking pre-alpha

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
PengVIn and VIctory projects they built on. See the README for the full list.
