# Performance on the 4 GB target (GTX 1650 Ti, i7-10750H, 16 GB)

## First run: what the log shows

Settings: the "4 GB VRAM" preset (Series S, 30 FPS cap, FSR Performance, textures two levels down, draw scale 40%, densities 25%, LOD 0.5), no frame generation. No ray tracing: the card has no DXR, so every ray query is a miss.

| Measure | Value |
|---|---|
| Frame time in the city | 86–135 ms (7–12 FPS) |
| Waiting for list translation (`thin_wait_ms` in the hitch lines) | 65–130 ms of each frame |
| Waiting for the GPU (`gpu_wait_ms`) | 0 ms; the driver reports the GPU 57% busy |
| Draw calls per frame | 5,500–8,000 |
| Card memory | 3,959 MB used against a 3,325 MB budget; pressure level 4 of 4 for the whole run |
| Process commit | 15.4 GB; 1.1 GB of the system's commit left |
| Menu (about 80 draws) | a steady 30 FPS |

**The bottleneck is the processor.** The title's submissions wait for VIking's threads to translate their command lists. Those are the deferred lists in `crates/larp-gpu/src/list/thin.rs`.

On 12 logical / 6 physical cores, the layer starts several groups of threads:
- 6 translation threads (`threads_for`: logical / 2);
- the title's 6 render workers (`subrender ... mode=cap6`);
- the title's own simulation threads.

That is more busy threads than the processor has, on a laptop processor that is also thermally limited.

## What to try, in order

Each test is one launch from PowerShell. Close the launcher first: a second copy hands over to the first. Variables the launcher does not manage pass through to the game.

```powershell
$env:LARP_THIN_THREADS = '4'      # fewer translation threads (default here: 6)
& 'path\to\viking-launcher.exe'
```

| Test | Variables | What it checks |
|---|---|---|
| A (control) | none | the default |
| B | `LARP_THIN_THREADS=4` | less oversubscription |
| C | `LARP_THIN_THREADS=3` | the same, further |
| D | `LARP_DEFER_LISTS=0` | the title's own threads translate their lists; no extra threads |

Compare the same place and time of day. Use the `fps` and `times between presents` lines in `launcher.log`, and their tails, not only the average. A default changes only on both speed and visual evidence (`docs/development/performance.md`).

## Outside the layer

- **Power and heat.** Keep the laptop on its charger, set Windows to *Best performance*, and give it airflow. At 100% CPU and 83 °C on the GPU, the processor is most likely throttling.
- **Page file.** The process commits about 15 GB. Set a fixed page file of 24–32 GB on D: instead of a system-managed one that grows during play.
- **Draws.** Draw scale 20% and densities of 0–10% cut the draw calls, which are this run's real cost.
