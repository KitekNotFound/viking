# VIking Phase 0: hardware go/no-go

Base: VODKA 0.8.1, imported unchanged (first commit of this repository).
Probe: `tools/viking-probe/viking-probe.ps1` (PowerShell 7, no SDK or game files needed).
Full output: `tools/viking-probe/probe-result.json`.

## Result: GO on the GTX 1650 Ti (adapter 0)

| Requirement (VIking `pipeline/host.rs`, GimzzyLarp `hostcaps.rs`) | GTX 1650 Ti | Effect |
|---|---|---|
| Shader model 6.6 | 6.8 | OK |
| Mesh shaders | tier 1.0 | OK: the world's mesh draws run |
| Resource binding tier 3 | 3 | OK |
| 32-lane waves | 32-32 | OK |
| Ray tracing tier 1.1 | none | Host ray tracing off: needs the No-RT lighting path (Phase 2) |
| Barycentrics | yes | OK |
| Stencil reference output | no | Same as every NVIDIA card, RTX included: not new for this card |
| GPU upload heaps (Resizable BAR) | no | Scratch memory read over PCIe |
| Tensor cores | no | No DLSS: FSR 3 or XeSS |
| WDDM local budget | **3,344 MB** | The main gap: VIking's VRAM model starts the Series S profile at ~5.6 GB |

The Intel UHD iGPU (adapter 1) is NO-GO (shader model 6.5, no mesh shaders, 16-lane waves).
The NVIDIA card is adapter 0, so the runtime picks it by default; keep it set to
"High performance" in Windows Graphics settings.

## PC

- i7-10750H, 6 cores / 12 threads, AVX2: the x86-64-v3 builds run.
- 15.8 GB RAM visible.
- **No page file is configured.** The commit limit is physical RAM only. Every reference
  (VIking, AMER, DarlingLucia, larp-more-better) treats this as a crash cause on 16 GB PCs
  and recommends 24-32 GB. Fix before any shader compilation or play.
- Hardware-accelerated GPU scheduling: not set in the registry (Windows default).

## Toolchain (installed 2026-12-21)

- Rust 1.98.1 (rustup 1.29.x, pinned by `rust-toolchain.toml`).
- Visual Studio 2022 Build Tools, MSVC 14.44.35207, Windows SDK 10.0.26100.0.
- DXC: the Windows SDK's `dxc.exe` + `dxil.dll` (dxcompiler 1.9.2602.17), the same source
  VIking's CI uses. Set `DXC` and `LARP_DXIL` to the SDK's `bin\10.0.26100.0\x64` files.

## Build of the unchanged runtime: OK

`cargo build --release --locked -p larp -j 2` with `RUSTFLAGS=-C target-cpu=x86-64-v3`,
**but with `CARGO_PROFILE_RELEASE_LTO=off` and `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`**:
only 4.6 GB of commit was free (no page file), too little for the release profile's Fat LTO
with one codegen unit. This is a compile check, not a release-equivalent binary.

- `target\release\viking.exe` (38 MB), 197 files in `shader-replace`. 9.8 minutes.
- Fat-LTO release build: still to do once a page file is configured.

## Runtime checks (`scripts/check.ps1 -Scope Runtime`, run step by step)

| Check | Result |
|---|---|
| Library tests, 11 runtime crates | 3,040 passed, 0 failed, 76 ignored |
| `larp` app tests | 203 + 3 + 1 passed, 0 failed |
| `v072_cache_compat`: pipeline keys, disk formats, translation and replacement inputs | 4 passed |
| `v072_cache_compat`: `shipped_replacements` | **failed: all 97 DXIL files differ** from the pinned v0.7.2 hashes; all 86 metadata files match |

Notes:

- The first full run of the library tests failed once with exit code 101. The cause was hidden
  by the output filter and the rerun passed, so it was not reproduced (memory pressure while
  compiling is the likeliest cause).
- Run from PowerShell 7, `shipped_replacements` first fails because the child
  `powershell.exe` 5.1 inherits PowerShell 7's `PSModulePath` and cannot load `Get-FileHash`.
  Clear `PSModulePath` before running the test.
- The DXIL mismatch is a compiler-version difference: same sources and inputs, different
  DXC output. VIking's own builds are self-consistent, but they will not byte-match VIking's
  published `shader-replace`, so a VIking shader cache will not be warm for a VIking build.
  To match upstream exactly, use the shaders from VIking's published release instead.

## Still open in Phase 0

- Configure a page file (24-32 GB), then the Fat-LTO release build.
- Baseline run with the user's own game files: frame times, peak VRAM, spill into system RAM.
