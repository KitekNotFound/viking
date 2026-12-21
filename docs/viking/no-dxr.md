# VIking: running on a card without inline ray queries

The game traces rays with inline ray queries (DXR tier 1.1). The GTX 1650 Ti has no DXR at all,
and none of the reference layers can run the ray-traced shaders on such a card (AMER's
`LARP_ALLOW_NO_RT` only lets the game start). VIking adds a **miss mode**: every ray query
reports "nothing hit", so the pipelines that would be refused are made and the game renders.

## What it does

| Piece | Where | In miss mode |
|---|---|---|
| Mode switch | `apps/larp/src/dxr.rs` | When `LARP_RAY_QUERIES` is unset, a child process (`viking probe-dxr`) checks the GPU the run will use. Below tier 1.1, the run sets `LARP_RAY_QUERIES=miss`. |
| Title shaders | `crates/larp-shader/src/emit/rayquery.rs` | Each ray-query site is translated without ray ops: `Proceed` returns false, the committed status is "nothing", and the committed T is the ray's TMax. A translation that still declares ray queries is refused. |
| Replacement shaders | `apps/larp/build.rs`, `shaders/norq/miss_queries.hlsli` | Each `.hlsl` that uses `RayQuery` is also built against a stand-in with no ray ops, into `shader-replace/miss/`. The build fails if any of these still declares ray queries. |
| Replacement loader | `crates/larp-gpu/src/shader_replace.rs` (`take_miss_variants`) | Each replacement that traces is swapped for its `miss/` build and binds no acceleration structure. Without a usable miss build it is dropped, and the translated title shader runs instead. |
| Cache | `emit/key.rs` `LATER_SWITCHES` | `LARP_RAY_QUERIES` is in the translation key when set, so miss and hardware translations never mix. |

## Settings

- `LARP_RAY_QUERIES` unset (the default): chosen automatically from the probe.
- `LARP_RAY_QUERIES=miss`: always miss, even on an RTX card (useful to compare speed and look).
- `LARP_RAY_QUERIES=hardware`: always trace. On a GTX 16 card the driver will refuse those pipelines.

## What to expect visually

Ray-traced shadows, reflections and indirect light see open sky: shadows from ray queries are
missing, reflections show the sky or the game's fallback, and interiors may look too bright.
Raster shadows, screen-space effects and everything else are unchanged.

## Verified so far (no game run)

- `larp-shader`: 303 library tests and 12 key tests pass. The key test proves that setting
  `LARP_RAY_QUERIES` changes the translation signature.
- `larp` app: 206 tests pass, including the mode and probe-output tests in `dxr.rs`.
- `larp-gpu` `shader_replace`: 11 tests pass.
- Build: all 64 replacement shaders that use ray queries compile into `shader-replace/miss/`
  with no ray-query flag in `SFI0`.
- The `v072_cache_compat` source pins fail on purpose. They pin VODKA v0.7.2's translator and
  loader source, which VIking changes, so the translation cache from VIking is not reused (cache impact:
  one fresh shader preparation).
- Not tested: the probe on the device. It fails here with `0x887E0003` because the Agility SDK
  runtime (`D3D12\D3D12Core.dll`) is not beside the debug build yet. With no tier from the probe,
  the run keeps tracing on the card (the safe default). Set `LARP_RAY_QUERIES=miss` by hand until
  the runtime is installed.
