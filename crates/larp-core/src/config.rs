//! Where the user's files live: each from its environment variable, else
//! the default.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::policy::ensure_outside_repo;

#[derive(Debug, Default, Clone)]
pub struct Config {
    /// The user's dump of the title (`LARP_GAME_DIR`).
    pub game_dir: Option<PathBuf>,
    /// Root for all derived data (`LARP_CACHE_DIR`). Always outside the
    /// repository.
    pub cache_dir: PathBuf,
    /// What titles write and must keep, persistent local storage
    /// (`LARP_DATA_DIR`). Never inside the cache, which may be deleted at
    /// any time.
    pub data_dir: PathBuf,
}

impl Config {
    /// Loads configuration from the environment.
    pub fn load() -> Result<Self> {
        let env_path = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        let cache_dir = env_path("LARP_CACHE_DIR").map_or_else(|| default_dir("cache"), Ok)?;
        let data_dir = env_path("LARP_DATA_DIR").map_or_else(|| default_dir("data"), Ok)?;
        Ok(Config { game_dir: env_path("LARP_GAME_DIR"), cache_dir, data_dir })
    }

    /// Returns `<cache>/<sub>`, creating it, after checking that it is outside the source tree.
    pub fn cache_subdir(&self, sub: &str) -> Result<PathBuf> {
        subdir(&self.cache_dir, sub)
    }

    /// Returns `<data>/<sub>`, creating it, after checking that it is outside the source tree.
    pub fn data_subdir(&self, sub: &str) -> Result<PathBuf> {
        subdir(&self.data_dir, sub)
    }
}

fn subdir(root: &Path, sub: &str) -> Result<PathBuf> {
    let dir = root.join(sub);
    ensure_outside_repo(&dir)?;
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    Ok(dir)
}

/// `<name>` beside the running executable when that folder already exists
/// (a portable install keeps `data` and `cache` there), else in the VIking
/// storage folder ([`storage_home`]), else `%LOCALAPPDATA%/larp/<name>`
/// (elsewhere the XDG or home cache).
fn default_dir(name: &str) -> Result<PathBuf> {
    let exe = std::env::current_exe().ok();
    if let Some(dir) = exe
        .as_deref()
        .and_then(Path::parent)
        .and_then(|dir| portable_dir(dir, name))
    {
        return Ok(dir);
    }
    if let Some(home) = storage_home(exe.as_deref(), |key| std::env::var_os(key)) {
        return Ok(home.join(name));
    }
    default_dir_from(name, |key| std::env::var_os(key))
}

/// The folder VIking keeps its files in when no folder is named for them:
/// `VIKING_HOME` when it is an absolute path, else `<drive>:\VIking-data` on
/// the drive the executable is on, unless that is the system drive (Windows
/// keeps per-user files there in `%LOCALAPPDATA%`). So an install on `D:`
/// writes its caches to `D:` and leaves a full system drive alone. The
/// launcher applies the same rule to its own settings (`platform::base_dir`).
pub fn storage_home(exe: Option<&Path>, var: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    if let Some(home) = var("VIKING_HOME").filter(|v| !v.is_empty()).map(PathBuf::from) {
        return home.is_absolute().then_some(home);
    }
    let drive = drive_of(exe?)?;
    let system = var("SystemDrive").and_then(|d| drive_of(Path::new(&d)));
    (system.as_deref() != Some(drive.as_str())).then(|| PathBuf::from(format!("{drive}\\VIking-data")))
}

/// `X:` for a path on a lettered drive (also `\\?\X:`), upper case.
fn drive_of(path: &Path) -> Option<String> {
    let text = path.to_str()?;
    let text = text.strip_prefix(r"\\?\").unwrap_or(text);
    let mut chars = text.chars();
    let (letter, colon) = (chars.next()?, chars.next()?);
    (letter.is_ascii_alphabetic() && colon == ':').then(|| format!("{}:", letter.to_ascii_uppercase()))
}

fn default_dir_from(name: &str, var: impl Fn(&str) -> Option<OsString>) -> Result<PathBuf> {
    // An empty base would put user data in the current working directory.
    let var = |key| var(key).filter(|value| !value.is_empty());
    let base = var("LOCALAPPDATA")
        .or_else(|| var("XDG_CACHE_HOME"))
        .map(PathBuf::from)
        .or_else(|| var("HOME").map(|home| PathBuf::from(home).join(".cache")))
        .context("cannot determine a user directory; set LARP_CACHE_DIR and LARP_DATA_DIR")?;
    Ok(base.join("larp").join(name))
}

/// `<dir>/<name>` when it is an existing folder outside the source tree.
/// A build run from the repository never picks up a folder inside it.
fn portable_dir(dir: &Path, name: &str) -> Option<PathBuf> {
    let candidate = dir.join(name);
    (candidate.is_dir() && ensure_outside_repo(&candidate).is_ok()).then_some(candidate)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home(exe: &str, vars: &[(&str, &str)]) -> Option<PathBuf> {
        storage_home(Some(Path::new(exe)), |k| {
            vars.iter().find(|(name, _)| *name == k).map(|(_, v)| OsString::from(v))
        })
    }

    #[test]
    fn storage_follows_the_install_drive_but_not_the_system_drive() {
        let sys = [("SystemDrive", "C:")];
        assert_eq!(home(r"D:\Games\VIking\viking.exe", &sys), Some(PathBuf::from(r"D:\VIking-data")));
        assert_eq!(home(r"\\?\e:\VIking\viking.exe", &sys), Some(PathBuf::from(r"E:\VIking-data")));
        assert_eq!(home(r"C:\Games\VIking\viking.exe", &sys), None);
        assert_eq!(home(r"c:\Games\viking.exe", &sys), None);
        assert_eq!(home("/opt/viking/viking", &sys), None);
    }

    #[test]
    fn viking_home_wins_when_absolute() {
        let vars = [("SystemDrive", "C:"), ("VIKING_HOME", r"F:\Mine")];
        assert_eq!(home(r"C:\viking.exe", &vars), Some(PathBuf::from(r"F:\Mine")));
        // A relative folder would follow the working directory: ignored, and no drive guess either.
        assert_eq!(home(r"D:\viking.exe", &[("VIKING_HOME", "rel")]), None);
        assert_eq!(home(r"D:\viking.exe", &[("VIKING_HOME", "")]), Some(PathBuf::from(r"D:\VIking-data")));
    }

    use crate::Scratch;

    fn dir(vars: &[(&str, &str)]) -> Option<PathBuf> {
        let var = |k: &str| {
            vars.iter()
                .find(|(name, _)| *name == k)
                .map(|(_, v)| OsString::from(v))
        };
        default_dir_from("cache", var).ok()
    }

    #[test]
    fn the_default_directory_is_the_first_base_that_is_set() {
        let all = [
            ("HOME", "/home/u"),
            ("XDG_CACHE_HOME", "/xdg"),
            ("LOCALAPPDATA", "/local"),
        ];
        assert_eq!(
            dir(&all).unwrap(),
            Path::new("/local").join("larp").join("cache")
        );
        assert_eq!(
            dir(&all[..2]).unwrap(),
            Path::new("/xdg").join("larp").join("cache")
        );
        assert_eq!(
            dir(&all[..1]).unwrap(),
            Path::new("/home/u")
                .join(".cache")
                .join("larp")
                .join("cache")
        );
        assert_eq!(dir(&[]), None);
    }

    #[test]
    fn an_empty_base_is_read_as_unset() {
        // An empty value would otherwise make the directory relative to
        // wherever the program was started.
        assert_eq!(
            dir(&[
                ("LOCALAPPDATA", ""),
                ("XDG_CACHE_HOME", ""),
                ("HOME", "/home/u")
            ])
            .unwrap(),
            Path::new("/home/u")
                .join(".cache")
                .join("larp")
                .join("cache")
        );
        assert_eq!(dir(&[("XDG_CACHE_HOME", "")]), None);
        assert_eq!(dir(&[("HOME", "")]), None);
    }

    #[test]
    fn portable_dir_uses_an_existing_folder_beside_the_executable() {
        let install = Scratch::new("existing");
        std::fs::create_dir(install.0.join("data")).unwrap();

        assert_eq!(
            portable_dir(&install.0, "data"),
            Some(install.0.join("data"))
        );
        assert_eq!(
            portable_dir(&install.0, "cache"),
            None,
            "a missing folder falls back to the default"
        );
    }

    #[test]
    fn portable_dir_ignores_a_file_with_the_folder_name() {
        let install = Scratch::new("file");
        std::fs::write(install.0.join("cache"), b"").unwrap();

        assert_eq!(portable_dir(&install.0, "cache"), None);
    }

    #[test]
    fn portable_dir_never_picks_a_folder_inside_the_source_tree() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
        // `crates` always exists in the workspace; it stands in for a `data`
        // folder next to a binary built into the checkout.
        assert_eq!(portable_dir(&root, "crates"), None);
    }
}
