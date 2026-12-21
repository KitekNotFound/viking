# VIking: running on a card without inline ray queries

The game traces rays with inline ray queries (DXR tier 1.1). The GTX 1650 Ti has no DXR at all.
AMER's `LARP_ALLOW_NO_RT` only lets the game start. AURA 1.1.2 (`LARP_SOFT_RT`) runs the game's
own ray walks in software on an older translator, at a large GPU cost (AURA's figures: about
17 fps against 27 on a GTX 1660), or answers them with a miss in its "light" mode. VIking's
translator turns those walks into host ray queries, so it adds its own **miss mode**: every ray
query reports "nothing hit", so the pipelines that would be refused are made and the game renders.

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

## Sun light indoors (from AURA)

With every ray a miss, the irradiance cache asks whether the sun reaches each of its probes and is
told yes everywhere, indoors too. In daytime every room's indirect light and fog were lit by the
sun: white rooms and blown-out windows, gone at night. AURA's fix (`OCCLUDED_WALKS`) is ported:
the sun visibility rays of `IrradianceCache_ShadowTrace_WithFar` (`f607780aa8e502d0`) and
`IrradianceCache_ShadowTrace` (`5f13c9550dc4ab39`) answer "blocked". The sun's light then comes
from the cascaded shadow maps (direct light) and the sky's from the gather, which still misses.

| Piece | Where |
|---|---|
| The list and the switch | `crates/larp-shader/src/lib.rs` (`MISS_OCCLUDED`, `miss_sun_occluded_active`) |
| Translated programs | `emit/by_hash.rs` (`occluded_rays`, key tag 17), `emit/rayquery.rs` (`synthetic_miss`) |
| Replacement shaders | `apps/larp/build.rs` (`OCCLUDED_MISS`), `shaders/norq/miss_queries.hlsli` (`VIKING_MISS_OCCLUDED`) |
| Opt-out | `LARP_MISS_SUN_GI=1` gives the old answer. The two replacements are then dropped and their translation (which misses) runs. |

Outdoors this also removes the sun's bounce from indirect light, so open areas can look slightly
darker in the shade. `LARP_MISS_SUN_GI` is in the translation key: changing it translates these
two programs again (cache impact: two programs).

## What to expect visually

Ray-traced shadows and reflections see open sky: shadows from ray queries are missing and
reflections show the sky or the game's fallback. Indoor light is no longer lit by the sun (see
above). Raster shadows, screen-space effects and everything else are unchanged.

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
