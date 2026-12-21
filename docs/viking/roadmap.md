# VIking roadmap

The goal: the most efficient translation layer for the weakest PCs that can run the game, without
taking picture quality away from strong PCs. Reference machine: GTX 1650 Ti (4 GB, no DXR),
i7-10750H (6 cores, 12 threads), 16 GB RAM. There the limit is the CPU (100%), and the GPU sits
near 60%. So GPU-side quality that costs no memory is close to free, and every CPU saving is FPS.

Rules for every stage:

- A change that costs GPU time or memory is opt-in or limited to presets that have room for it.
  Strong PCs keep their look.
- Each stage ends with tests passing, a changelog entry, and a list of what still needs an in-game
  check. Speed claims need a like-for-like run (`docs/development/performance.md`).
- Work one stage at a time and update the status here when it is done.

## Stage 0: base (done in 0.1.0)

- [x] Fork of VODKA 0.8.1, renamed, own launcher look, data folder on any drive.
- [x] 4 GB VRAM preset (Series S, FSR, low shadows and water), peak 3.96 GB on the reference PC.
- [x] Miss mode for cards without DXR (`docs/viking/no-dxr.md`).

## Stage 1: free quality and the ports (0.1.1)

- [x] AURA: the sun visibility rays count as blocked in miss mode (no more sunlit rooms).
- [x] AURA: even frame pacing, opt-in (Settings → Performance).
- [x] AMER: fast heap table check per draw.
- [x] AMER: forced 16x anisotropic filtering (`LARP_FORCE_AF`), on in every preset.
- [x] Stronger RCAS sharpening (0.4) in the 4 GB preset, where FSR draws 960x540.
- [x] Ship the 64 `shader-replace/miss/` builds in the package (0.1.0 left them out, so the miss
      mode dropped those replacements and translated the programs during play).
- [ ] Release 0.1.1.
- In-game check: rooms by day, roads at a distance, frame time graph with even pacing on and off.

## Stage 2: CPU, the real limit

Checked already: release builds use AVX2 (`x86-64-v3`), fat LTO and one codegen unit; every spin
wait in the layer yields after a few dozen rounds; the 4 GB preset cuts crowds and traffic to 25%;
six recording threads on a 6-core/12-thread CPU. The next gains need a measurement first.

- [x] PC Setup: Power row (battery, efficiency and balanced power modes).

- [x] Profile the reference PC. 2,065 in-world frames of one session (4 GB preset, 0.1.0):
      a frame takes 105 ms at the median (9.5 FPS), and 81 ms of it is the submission waiting
      for the title's command lists to be translated (`thin_wait`, about 6,800 draws a frame).
      Next: the title's own frame preparation (`prep`, 13 ms); presenting 1 ms; GPU wait, pipeline
      waits, residency and copies near 0. **The limit is translating the command lists.**
- [ ] Find out whether that wait is CPU time (inline on the game thread) or the six list workers
      starved by the title's own threads: `scripts/viking/measure-cpu.ps1` with
      `LARP_THIN_TRACE_MS`, then `-ThinThreads 4`, `6` (default here) and `8` on the same route.
- [ ] Rendering threads (`subrenderWorkers`): pick a default for 6-core CPUs from measurements.
- [x] Shader translation during play already runs below normal priority, in background mode,
      with a worker count fitted to free RAM (two in the world on the reference PC).
- [ ] Regenerate the embedded translation manifest from the user's own game files, so that
      prepared shaders are reused instead of translated again (needs a run on the user's PC).
- [x] Per-draw work that repeats with unchanged state: root arguments, root tables and pipelines
      are already skipped when unchanged; heap tables were the one missing (0.1.1).
- [ ] Per-draw translation cost: once the measurement says it is CPU time, profile one list
      worker (Tracy build, `--features tracy`) and cut the top cost.

## Stage 3: video memory

The layer already keeps the card under its budget on its own: past the target it drops its
caches, moves what it can to system memory and thins far streamed textures first
(`crate::cardmem`). On the reference PC the 4 GB preset peaked at 3.96 GB, so there is no room
to raise texture detail there.

- [ ] AMER's half-size interface targets (about 130 MB on 4 GB cards). Needs every copy of those
      targets sized for the half copy, and an in-game check of menus, HUD, map and phone.
- [x] Texture streaming budget for 4 GB cards: no room at the measured peak (3.96 GB of 4).
      Cards with 6 GB and more keep their presets.

## Stage 4: quality for strong and weak PCs

- [ ] Optional software shadows on cards without DXR (AURA's voxel grid), only where the GPU has
      room. Large: VIking's translator turns walks into host queries, AURA kept the walks. AURA
      measured about 17 instead of 27 FPS on a GTX 1660, so it only makes sense on a PC that is
      not CPU-limited; on the reference PC the GPU waits 0 ms a frame, so there is room, but the
      frame rate is set by the CPU. Start after Stage 2 lowers the CPU cost.
- [ ] Presets above 4 GB stay as they are unless a measurement shows a free gain.

## Stage 5: release hygiene

- [x] Release script: package the miss builds (outside the shader pack pin).
- [x] Remove stale `miss/` files on update when a release drops a replacement (kept in the
      update's backup folder like the other retired shaders).
- [x] Developer builds refresh a `shader-replace` folder staged before the rename from VODKA
      (its `.vodka-build` marker made the build leave it as a custom folder, with old shaders).
- [ ] A warm-restart check of each release (`AGENTS.md`).
