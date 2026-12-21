use crate::config::{Config, GAME_EXE, Paths};
use std::{
    env,
    path::{Path, PathBuf},
};
/// Use the Windows display language, which may differ from the regional format.
pub fn system_language() -> Option<String> {
    #[cfg(windows)]
    {
        use windows::Win32::Globalization::{GetUserDefaultUILanguage, LCIDToLocaleName};
        let mut name = [0u16; 85];
        // SAFETY: the default sort ID is zero. The binding supplies the buffer length.
        let n =
            unsafe { LCIDToLocaleName(u32::from(GetUserDefaultUILanguage()), Some(&mut name), 0) };
        if n > 1 {
            return String::from_utf16(&name[..n as usize - 1]).ok();
        }
    }
    None
}

pub fn initial(base: &Path) -> Config {
    let from_env = |key| {
        env::var_os(key)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let cwd = env::current_dir().ok();
    let launcher = env::current_exe().ok();
    let beside = launcher.as_deref().and_then(Path::parent);
    let game_dir = from_env("LARP_GAME_DIR")
        .or_else(|| {
            [cwd.as_deref(), beside, beside.and_then(Path::parent)]
                .into_iter()
                .flatten()
                .find(|dir| dir.join(GAME_EXE).is_file())
                .map(Path::to_owned)
        })
        .unwrap_or_default();
    let larp_exe = [beside, cwd.as_deref(), Some(game_dir.as_path())]
        .into_iter()
        .flatten()
        .filter(|dir| !dir.as_os_str().is_empty())
        .flat_map(|dir| {
            [
                dir.join("viking.exe"),
                dir.join("bin").join("viking.exe"),
                dir.join("larp.exe"),
                dir.join("bin").join("larp.exe"),
            ]
        })
        .find(|file| file.is_file())
        .unwrap_or_default();
    let bindings = from_env("LARP_MNK_BINDINGS").unwrap_or_else(|| {
        let file = game_dir.join("bindings.ini");
        if file.is_absolute() && file.is_file() {
            file
        } else {
            PathBuf::new()
        }
    });
    // VIking: in the storage folder the game's files sit beside the launcher's, where the
    // core puts them when started on its own (`storage_home`).
    let root = launcher
        .as_deref()
        .and_then(|exe| storage_home(exe, |key| env::var_os(key)))
        .filter(|home| base == home.join("launcher"))
        .unwrap_or_else(|| base.to_owned());
    let data_dir = from_env("LARP_DATA_DIR")
        .or_else(|| existing_subdir(&game_dir, "data"))
        .or_else(|| beside.and_then(|dir| existing_subdir(dir, "data")))
        .unwrap_or_else(|| root.join("data"));
    // A portable install keeps its cache beside the launcher (#709).
    let cache_dir = from_env("LARP_CACHE_DIR")
        .or_else(|| beside.and_then(|dir| existing_subdir(dir, "cache")))
        .unwrap_or_else(|| root.join("cache"));
    Config {
        paths: Paths {
            game_dir,
            larp_exe,
            data_dir,
            bindings,
            cache_dir,
            shader_replace: from_env("LARP_SHADER_REPLACE").unwrap_or_default(),
            mods_dir: PathBuf::new(),
        },
        ..Config::default()
    }
}
/// `<dir>/<name>` when `dir` is absolute and already holds that folder:
/// the `data` and `cache` folders of a packaged or portable install.
pub(crate) fn existing_subdir(dir: &Path, name: &str) -> Option<PathBuf> {
    let sub = dir.join(name);
    (sub.is_absolute() && sub.is_dir()).then_some(sub)
}

pub(crate) fn save_candidates() -> Vec<(PathBuf, String)> {
    use std::fs;
    let mut candidates: Vec<(PathBuf, String)> = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        candidates.push((local.join("larp").join("data"), "LarpCity (AppData)".into()));
        for entry in fs::read_dir(&local).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if !(name.contains("larp") || name.contains("americas")) {
                continue;
            }
            for sub in fs::read_dir(entry.path()).into_iter().flatten().flatten() {
                candidates.push((
                    sub.path().join("data"),
                    entry.file_name().to_string_lossy().into_owned(),
                ));
                for deeper in fs::read_dir(sub.path()).into_iter().flatten().flatten() {
                    candidates.push((
                        deeper.path().join("data"),
                        entry.file_name().to_string_lossy().into_owned(),
                    ));
                }
            }
        }
    }
    candidates
}

pub(crate) fn base_dir(
    launcher: &Path,
    fallback: impl FnOnce() -> anyhow::Result<PathBuf>,
) -> anyhow::Result<PathBuf> {
    use crate::{portable_directory, use_legacy_directory};
    let legacy = Path::new("F:/UserData/larp-launcher");
    let portable = launcher.parent().map(Path::to_owned)
        .filter(|dir| portable_directory(dir));
    let base = if let Some(dir) = portable {
        dir
    } else if use_legacy_directory(legacy, cfg!(debug_assertions)) {
        legacy.to_owned()
    } else {
        let usual = fallback()?;
        let var = |key: &str| env::var_os(key);
        match storage_home(launcher, var) {
            // A configuration already in the usual folder stays where it is.
            Some(home) if !usual.join("launcher-config.json").is_file() => home.join("launcher"),
            _ => usual,
        }
    };
    Ok(base)
}

/// VIking: the folder its files go in when none is named, as the core decides it
/// (`larp_core::config::storage_home`, kept the same here): `VIKING_HOME` when absolute, else
/// `<drive>:\VIking-data` on the launcher's drive unless that is the system drive. The
/// launcher's settings and interface data go in `launcher`, the game's `data` and `cache`
/// beside it ([`initial`] puts them under the base).
pub(crate) fn storage_home(
    exe: &Path,
    var: impl Fn(&str) -> Option<std::ffi::OsString>,
) -> Option<PathBuf> {
    if let Some(home) = var("VIKING_HOME").filter(|v| !v.is_empty()).map(PathBuf::from) {
        return home.is_absolute().then_some(home);
    }
    let drive = |path: &Path| {
        let text = path.to_str()?;
        let text = text.strip_prefix(r"\\?\").unwrap_or(text);
        let mut chars = text.chars();
        let (letter, colon) = (chars.next()?, chars.next()?);
        (letter.is_ascii_alphabetic() && colon == ':')
            .then(|| format!("{}:", letter.to_ascii_uppercase()))
    };
    let own = drive(exe)?;
    let system = var("SystemDrive").and_then(|d| drive(Path::new(&d)));
    (system.as_deref() != Some(own.as_str())).then(|| PathBuf::from(format!("{own}\\VIking-data")))
}

#[test]
fn storage_follows_the_launcher_drive_but_not_the_system_drive() {
    let vars = |list: &'static [(&'static str, &'static str)]| {
        move |k: &str| list.iter().find(|(n, _)| *n == k).map(|(_, v)| v.into())
    };
    const SYS: &[(&str, &str)] = &[("SystemDrive", "C:")];
    let home = |exe: &str| storage_home(Path::new(exe), vars(SYS));
    assert_eq!(home(r"D:\VIking\VIking.exe"), Some(PathBuf::from(r"D:\VIking-data")));
    assert_eq!(home(r"\\?\d:\VIking\VIking.exe"), Some(PathBuf::from(r"D:\VIking-data")));
    assert_eq!(home(r"C:\Program Files\VIking\VIking.exe"), None);
    const MINE: &[(&str, &str)] = &[("SystemDrive", "C:"), ("VIKING_HOME", r"E:\Mine")];
    assert_eq!(storage_home(Path::new(r"C:\x.exe"), vars(MINE)), Some(PathBuf::from(r"E:\Mine")));
    const REL: &[(&str, &str)] = &[("VIKING_HOME", "rel")];
    assert_eq!(storage_home(Path::new(r"D:\x.exe"), vars(REL)), None);
}

pub(crate) fn shader_dir(root: &Path) -> Option<PathBuf> {
    let source_shaders = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shaders/replace");
    [root.join("shader-replace"), source_shaders]
        .into_iter()
        .find(|p| p.is_dir())
}

pub(crate) use crate::config::validate_path as check_path;

pub(crate) use crate::config::migrate_core_exe as migrate_core;
