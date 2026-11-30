//! Where Nimbra keeps its files, on each system: its own (the window's frame, the place it
//! was left, shortcuts) and the engine's (settings, the encrypted stores, caches).
//!
//! On macOS these are the folders Nimbra always had, which the engine also knows by itself.
//! Elsewhere the app tells the engine at launch (`tell_engine`), so both keep their files
//! in the same place, where that system expects them.

use std::path::PathBuf;

/// The folder for settings and stores:
/// - macOS: `~/Library/Application Support/Nimbra`
/// - Windows: `%APPDATA%\Nimbra`
/// - Linux: `$XDG_DATA_HOME/nimbra`, by default `~/.local/share/nimbra`
pub fn data() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    let folder = home()?.join("Library/Application Support/Nimbra");
    #[cfg(target_os = "windows")]
    let folder = absolute_var("APPDATA")?.join("Nimbra");
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let folder = xdg("XDG_DATA_HOME", ".local/share")?.join("nimbra");
    Some(folder)
}

/// The folder for what can be downloaded or made again:
/// - macOS: `~/Library/Caches/Nimbra`
/// - Windows: `%LOCALAPPDATA%\Nimbra\Cache`
/// - Linux: `$XDG_CACHE_HOME/nimbra`, by default `~/.cache/nimbra`
pub fn cache() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    let folder = home()?.join("Library/Caches/Nimbra");
    #[cfg(target_os = "windows")]
    let folder = absolute_var("LOCALAPPDATA")?.join("Nimbra").join("Cache");
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let folder = xdg("XDG_CACHE_HOME", ".cache")?.join("nimbra");
    Some(folder)
}

/// Where saved attachments go: the Downloads folder in the home folder (the user's profile
/// on Windows).
pub fn downloads() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let home = absolute_var("USERPROFILE")?;
    #[cfg(not(target_os = "windows"))]
    let home = home()?;
    Some(home.join("Downloads"))
}

/// Gives the engine the same folders, before it opens anything. On macOS it already uses
/// them.
pub fn tell_engine() {
    #[cfg(not(target_os = "macos"))]
    if let (Some(data), Some(cache)) = (data(), cache())
        && let Err(error) = nimbra_core::paths::set(&data, &cache)
    {
        eprintln!("nimbra: {error:#}");
    }
}

/// The home folder, from `HOME` (which test copies point elsewhere).
#[cfg(not(target_os = "windows"))]
fn home() -> Option<PathBuf> {
    absolute(std::env::var_os("HOME")?)
}

/// A folder named by an environment variable, when it is set to an absolute path.
#[cfg(not(target_os = "macos"))]
fn absolute_var(name: &str) -> Option<PathBuf> {
    absolute(std::env::var_os(name)?)
}

fn absolute(path: std::ffi::OsString) -> Option<PathBuf> {
    let path = PathBuf::from(path);
    path.is_absolute().then_some(path)
}

/// An XDG base folder: the variable when it holds an absolute path (the spec says to ignore
/// a relative one), else its default under the home folder.
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn xdg(variable: &str, default: &str) -> Option<PathBuf> {
    absolute_var(variable).or_else(|| Some(home()?.join(default)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relative_folder_is_not_used() {
        assert_eq!(absolute("relative/folder".into()), None);
        assert!(absolute(std::env::temp_dir().into_os_string()).is_some());
    }

    #[test]
    fn both_folders_are_nimbras_own() {
        // Every system names them for Nimbra, whatever it calls its own folders.
        for folder in [data(), cache()].into_iter().flatten() {
            assert!(
                folder
                    .components()
                    .any(|part| part.as_os_str().eq_ignore_ascii_case("nimbra")),
                "{folder:?}"
            );
        }
    }
}
