//! Exports the two data symbols the D3D12 loader reads to pick the Agility
//! SDK's runtime (`src/agility.rs`), and compiles the replacement shaders.
//!
//! The replacement shaders (`shaders/replace/`, its `README.md`) are loaded
//! by the layer from `target/shader-replace/`, compiled. They are compiled
//! here so that no build of the program leaves them out or behind their
//! sources: each `<16 hex>.<stage>.hlsl` into `<16 hex>.<stage>.dxil` when
//! that is missing or older than the source or than any include (`*.hlsli`,
//! `*.h` under `shaders/`); and a `.views` or `.interface` file beside a
//! source is copied beside the output. A file that fails, or is misnamed,
//! fails the build.
//!
//! The compiler is dxc: the one `DXC` names, else on a Windows host the
//! newest of the Windows Kits, else `dxc` on the path. Flags: `-O3` (dxc's
//! default, stated), plus a separate -Od tiled-shadow variant for affected
//! Blackwell drivers. Validation is on and also writes the container's hash
//! (native D3D12 refuses a container without one outside developer mode);
//! `-Qstrip_reflect` drops the reflection part, which no runtime reads.
//!
//! The script runs again when anything under `shaders/` changes, and when
//! the output folder does: a compiled file taken out of it (to see a fault
//! go with a replacement) is put back by the next build. A build that
//! wrote into that folder is therefore followed by one more run of the
//! script, which writes nothing.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

#[path = "build_support/shader_output.rs"]
mod shader_output;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build_support/shader_output.rs");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKVersion,DATA");
        println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKPath,DATA");
    }
    replacements();
    build_id();
}

/// Embeds `VIKING_BUILD_ID` (set by `scripts/build-release.ps1` to the commit
/// and a per-build nonce; `dev` otherwise) as `BUILD_ID` in `main.rs`. The
/// release script looks for that exact text in the executable it packages,
/// so it cannot ship an executable left over from an earlier build.
fn build_id() {
    println!("cargo:rerun-if-env-changed=VIKING_BUILD_ID");
    let id = std::env::var("VIKING_BUILD_ID").ok().filter(|v| !v.is_empty());
    println!("cargo:rustc-env=VIKING_BUILD_ID={}", id.as_deref().unwrap_or("dev"));
}

/// A replacement's stage names and dxc's target profiles.
const STAGES: [(&str, &str); 4] = [("compute", "cs_6_6"), ("pixel", "ps_6_6"), ("vertex", "vs_6_6"), ("mesh", "ms_6_6")];

/// The target profile of a file named `<16 hex>.<stage>` (without its
/// extension); `None` for any other name.
fn profile(name: &str) -> Option<&'static str> {
    let (hash, stage) = name.split_once('.')?;
    if hash.len() != 16 || !hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return None;
    }
    STAGES.iter().find(|(s, _)| *s == stage).map(|(_, p)| *p)
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// The newest include under `dir`, by modification time.
fn newest_include(dir: &Path, newest: &mut Option<SystemTime>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            newest_include(&path, newest);
        } else if matches!(path.extension().and_then(|e| e.to_str()), Some("hlsli" | "h")) {
            *newest = (*newest).max(modified(&path));
        }
    }
}

fn dxc() -> PathBuf {
    if let Some(named) = std::env::var_os("DXC").filter(|d| !d.is_empty()) {
        return named.into();
    }
    #[cfg(windows)]
    {
        let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
        let mut found: Vec<PathBuf> = std::fs::read_dir(kits)
            .into_iter()
            .flatten()
            .flatten()
            .map(|version| version.path().join("x64").join("dxc.exe"))
            .filter(|exe| exe.is_file())
            .collect();
        found.sort();
        if let Some(newest) = found.pop() {
            return newest;
        }
    }
    "dxc".into()
}

/// One file compiled; written beside the output and renamed, so a reader
/// never sees half a file, and on failure the old output stays.
fn compile(dxc: &Path, from: &Path, to: &Path, profile: &str, opt: &str) -> Result<(), String> {
    let part = to.with_extension("dxil.part");
    let run = Command::new(dxc)
        .args(["-nologo", "-T", profile, "-E", "main", "-HV", "2021", opt, "-Qstrip_reflect"])
        .arg(from)
        .arg("-Fo")
        .arg(&part)
        .output()
        .map_err(|e| format!("dxc ({}) did not start: {e}; name the compiler in DXC", dxc.display()))?;
    if !run.status.success() {
        return Err(format!("{}:\n{}", from.display(), String::from_utf8_lossy(&run.stderr)));
    }
    std::fs::rename(&part, to).map_err(|e| format!("{}: {e}", to.display()))
}

/// The loader checks beside the executable and two directories above it.
/// Only the usual `target/<triple>/<profile>` layout reaches the packager's
/// shader folder that way. Stage the same files beside other Cargo builds.
fn stage_replacements(out: &Path, built: &[PathBuf]) {
    let cargo_out = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    // <profile>/build/larp-<hash>/out
    let Some(bin) = cargo_out.ancestors().nth(2)
        .filter(|p| p.ends_with("build")).and_then(Path::parent) else {
        println!("cargo:warning=Cannot locate the profile folder from {}", cargo_out.display());
        return;
    };
    if bin.ancestors().nth(2) == out.parent() {
        return;
    }
    let dir = bin.join("shader-replace");
    println!("cargo:rerun-if-changed={}", dir.display());
    let stage = |dir: &Path, files: &[PathBuf]| {
        if !shader_output::stage(dir, files).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            println!("cargo:warning=Leaving custom shader folder intact: {}", dir.display());
            return false;
        }
        true
    };
    if stage(&dir, built) {
        let sidecar = out.join("nvidia-od").join("191ecaed66eea3b1.compute.dxil");
        if sidecar.is_file() {
            stage(&dir.join("nvidia-od"), &[sidecar]);
        }
        let miss: Vec<PathBuf> = std::fs::read_dir(out.join(MISS_DIR))
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "dxil"))
            .collect();
        if !miss.is_empty() {
            stage(&dir.join(MISS_DIR), &miss);
        }
    }
}

/// VIking: the folder, beside the replacements, of their builds for cards without DXR
/// (`LARP_RAY_QUERIES=miss`, `larp-gpu` `shader_replace::take_miss_variants`).
const MISS_DIR: &str = "miss";

/// The header the miss builds put first (`shaders/norq/miss_queries.hlsli`).
const MISS_HEADER: &str = "norq/miss_queries.hlsli";

/// The programs whose miss build is told every ray hit (`VIKING_MISS_OCCLUDED` in the header):
/// the irradiance cache's sun visibility. The same list as `larp_shader::MISS_OCCLUDED`, which
/// a `larp-gpu` test checks against this one.
const OCCLUDED_MISS: &[&str] = &["f607780aa8e502d0.compute", "5f13c9550dc4ab39.compute"];

/// `text` with every `RayQuery<...>` spelled `VikingMissQuery` (the header's stand-in), and
/// whether there was one. The flags inside the angle brackets hold no `>`.
fn miss_text(text: &str) -> (String, bool) {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut found = false;
    while let Some(at) = rest.find("RayQuery<") {
        let Some(close) = rest[at..].find('>') else { break };
        out.push_str(&rest[..at]);
        out.push_str("VikingMissQuery");
        rest = &rest[at + close + 1..];
        found = true;
    }
    out.push_str(rest);
    (out, found)
}

/// Writes `text` to `to` unless it already holds it (so its time, which the freshness check
/// reads, moves only when the text does).
fn write_if_changed(to: &Path, text: &str) -> Result<(), String> {
    if std::fs::read_to_string(to).is_ok_and(|old| old == text) {
        return Ok(());
    }
    std::fs::write(to, text).map_err(|e| format!("{}: {e}", to.display()))
}

/// The miss sources: each `*.hlsl` and `*.hlsli` of `sources` rewritten by [`miss_text`]
/// into `into` (includes resolve beside the including file, so the rewritten includes are
/// the ones read), the header first in each program that traces. Returns the programs that
/// trace: (rewritten source, its name without extension).
fn miss_sources(shaders: &Path, sources: &[PathBuf], into: &Path) -> Result<Vec<(PathBuf, String)>, String> {
    std::fs::create_dir_all(into).map_err(|e| format!("{}: {e}", into.display()))?;
    let header = shaders.join(MISS_HEADER);
    let header = header.to_str().ok_or("the shader folder's path is not UTF-8")?.replace('\\', "/");
    let mut programs = Vec::new();
    for path in sources {
        let (Some(file), Some(kind)) =
            (path.file_name().and_then(|s| s.to_str()), path.extension().and_then(|e| e.to_str()))
        else {
            continue;
        };
        if !matches!(kind, "hlsl" | "hlsli") {
            continue;
        }
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let (text, traces) = miss_text(&text);
        let traces = traces || text.contains("RaytracingAccelerationStructure");
        let to = into.join(file);
        if kind == "hlsl" && traces {
            let name = file.trim_end_matches(".hlsl");
            let occluded = if OCCLUDED_MISS.contains(&name) { "#define VIKING_MISS_OCCLUDED 1\n" } else { "" };
            write_if_changed(&to, &format!("{occluded}#include \"{header}\"\n{text}"))?;
            programs.push((to, file.trim_end_matches(".hlsl").to_owned()));
        } else {
            write_if_changed(&to, &text)?;
        }
    }
    Ok(programs)
}

/// Fails when a miss build still declares inline ray queries (`SFI0` bit
/// `D3D_SHADER_REQUIRES_RAYTRACING_TIER_1_1`): a card without DXR would refuse it.
fn check_miss_build(path: &Path) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let parts = bytes.get(28..32).map(|b| u32::from_le_bytes(b.try_into().unwrap())).unwrap_or(0) as usize;
    for k in 0..parts {
        let Some(at) = bytes.get(32 + 4 * k..36 + 4 * k).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize)
        else {
            break;
        };
        if bytes.get(at..at + 4) == Some(b"SFI0".as_slice())
            && let Some(flags) = bytes.get(at + 8..at + 12).map(|b| u32::from_le_bytes(b.try_into().unwrap()))
            && flags & 0x10_0000 != 0
        {
            return Err(format!("{}: the miss build still declares ray queries", path.display()));
        }
    }
    Ok(())
}

// The output directory is locked across builds. Within a build every job
// owns a distinct destination (and staging file). Limit parallel DXC memory
// use even on large machines, and keep cargo -j1 serial.
fn compile_pending(jobs: Vec<(&Path, PathBuf, &str, &str)>, failed: &mut Vec<String>) {
    if jobs.is_empty() {
        return;
    }
    let compiler = dxc();
    let workers = std::env::var("NUM_JOBS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(1)
        .clamp(1, 4)
        .min(jobs.len());
    let queue = std::sync::Mutex::new(jobs.into_iter());
    let worker = || {
        std::iter::from_fn(|| queue.lock().unwrap().next())
            .filter_map(|(from, to, profile, opt)| compile(&compiler, from, &to, profile, opt).err())
            .collect::<Vec<_>>()
    };
    std::thread::scope(|scope| {
        let others: Vec<_> = (1..workers).map(|_| scope.spawn(worker)).collect();
        failed.extend(worker());
        for handle in others {
            failed.extend(handle.join().unwrap());
        }
    });
    failed.sort_unstable();
}

fn replacements() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap();
    let shaders = repo.join("shaders");
    let sources = shaders.join("replace");
    let out = repo.join("target").join("shader-replace");
    println!("cargo:rerun-if-changed={}", shaders.display());
    println!("cargo:rerun-if-changed={}", out.display());
    println!("cargo:rerun-if-env-changed=DXC");
    let Ok(entries) = std::fs::read_dir(&sources) else {
        return;
    };
    let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    files.sort();
    std::fs::create_dir_all(&out).unwrap_or_else(|e| panic!("{}: {e}", out.display()));
    // Debug, release and cross-target builds share this output, even with
    // separate Cargo target directories. Serialize the freshness check and
    // publication so another build cannot rename the same DXC staging file.
    let guard = std::fs::File::options().create(true).truncate(false).read(true).write(true)
        .open(repo.join("target").join("shader-replace.lock"))
        .expect("open shader replacement build lock");
    guard.lock().expect("lock shader replacement outputs");
    let mut include = None;
    newest_include(&shaders, &mut include);
    let mut failed: Vec<String> = Vec::new();
    // VIking: the same programs for cards without DXR, every ray query a miss.
    let miss_src = repo.join("target").join("shader-replace-miss-src");
    let miss_out = out.join(MISS_DIR);
    let miss_programs = miss_sources(&shaders, &files, &miss_src).unwrap_or_else(|e| {
        failed.push(e);
        Vec::new()
    });
    std::fs::create_dir_all(&miss_out).unwrap_or_else(|e| panic!("{}: {e}", miss_out.display()));
    println!("cargo:rerun-if-changed={}", miss_out.display());
    let mut jobs = Vec::new();
    let mut built = Vec::new();
    for path in &files {
        let (Some(name), Some(kind)) =
            (path.file_stem().and_then(|s| s.to_str()), path.extension().and_then(|e| e.to_str()))
        else {
            continue;
        };
        if !matches!(kind, "hlsl" | "views" | "interface" | "cbvs" | "srvs" | "tsrvs" | "tuavs") {
            continue;
        }
        let Some(profile) = profile(name) else {
            failed.push(format!("{}: not named <16 hex digits>.<compute|pixel|vertex|mesh>.{kind}", path.display()));
            continue;
        };
        let from = modified(path);
        let extension = if kind == "hlsl" { "dxil" } else { kind };
        let to = out.join(format!("{name}.{extension}"));
        built.push(to.clone());
        if kind != "hlsl" {
            if modified(&to) < from
                && let Err(e) = std::fs::copy(path, &to)
            {
                failed.push(format!("{}: {e}", to.display()));
            }
            continue;
        }
        let fresh = |to: &Path| modified(to).is_some_and(|made| Some(made) >= from && Some(made) >= include);
        if !fresh(&to) {
            jobs.push((path.as_path(), to, profile, "-O3"));
        }
        if name == "191ecaed66eea3b1.compute" {
            let dir = out.join("nvidia-od");
            std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
            println!("cargo:rerun-if-changed={}", dir.display());
            let od = dir.join(format!("{name}.dxil"));
            if !fresh(&od) {
                jobs.push((path.as_path(), od, profile, "-Od"));
            }
        }
    }
    let mut miss_built = Vec::new();
    for (from, name) in &miss_programs {
        let Some(profile) = profile(name) else { continue };
        let to = miss_out.join(format!("{name}.dxil"));
        let made = modified(&to);
        if !(made.is_some() && made >= modified(from) && made >= include) {
            jobs.push((from.as_path(), to.clone(), profile, "-O3"));
        }
        miss_built.push(to);
    }
    compile_pending(jobs, &mut failed);
    failed.extend(miss_built.iter().filter_map(|p| check_miss_build(p).err()));
    assert!(failed.is_empty(), "replacement shaders:\n{}", failed.join("\n"));
    stage_replacements(&out, &built);
}
