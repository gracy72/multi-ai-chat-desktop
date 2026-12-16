//! Data directory resolution for the standard and the portable layout.
//!
//! When a `PORTABLE` marker file sits next to the executable, every data file lives under
//! the directory that holds the executable, laid out as `profiles/<provider>/`, `settings/`,
//! `conversations/snapshots/`, `adapters/`. Without the marker the historical per-user
//! app-data layout is kept unchanged.

use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

/// True when a `PORTABLE` marker file sits next to the running executable.
pub(crate) fn portable_marker_exists() -> bool {
    portable_root().is_some()
}

/// Directory holding the executable, when it runs in portable mode (marker next to it).
pub(crate) fn portable_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let parent = exe.parent()?;
    parent.join("PORTABLE").exists().then(|| parent.to_path_buf())
}

/// Root for every data file: the portable root when the marker exists, else the app-data dir.
pub(crate) fn data_root(app: &AppHandle) -> Result<PathBuf, String> {
    match portable_root() {
        Some(root) => Ok(root),
        None => app
            .path()
            .app_data_dir()
            .map_err(|error| error.to_string()),
    }
}

pub(crate) fn settings_path_for(root: &Path, portable: bool) -> PathBuf {
    if portable {
        root.join("settings").join("settings.json")
    } else {
        root.join("settings.json")
    }
}

pub(crate) fn session_checkpoint_path_for(root: &Path, portable: bool) -> PathBuf {
    if portable {
        root.join("settings").join("session-checkpoint.json")
    } else {
        root.join("session-checkpoint.json")
    }
}

pub(crate) fn snapshots_dir_for(root: &Path, portable: bool) -> PathBuf {
    if portable {
        root.join("conversations").join("snapshots")
    } else {
        root.join("snapshots")
    }
}

pub(crate) fn provider_profile_dir_for(root: &Path, portable: bool, provider: &str) -> PathBuf {
    if portable {
        root.join("profiles").join(provider)
    } else {
        root.join("webviews").join(provider)
    }
}

pub(crate) fn adapter_cache_path_for(root: &Path, portable: bool, provider: &str) -> PathBuf {
    if portable {
        root.join("adapters").join(format!("{provider}.json"))
    } else {
        root.join("adapters-cache")
            .join(format!("{provider}.json"))
    }
}

/// WebView2 user-data directory for the main window in portable mode.
/// Creates the portable data directories next to the executable on first launch so that
/// settings/, conversations/snapshots/, adapters/ and profiles/ exist from the start.
pub(crate) fn ensure_portable_dirs(root: &Path) -> Result<(), String> {
    for dir in [
        root.join("settings"),
        root.join("conversations").join("snapshots"),
        root.join("adapters"),
        root.join("profiles"),
    ] {
        std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    }
    Ok(())
}

pub(crate) fn main_webview_data_dir_for(root: &Path) -> PathBuf {
    root.join("profiles").join("_app")
}

pub(crate) fn settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(settings_path_for(&data_root(app)?, portable_marker_exists()))
}

pub(crate) fn session_checkpoint_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(session_checkpoint_path_for(
        &data_root(app)?,
        portable_marker_exists(),
    ))
}

pub(crate) fn snapshots_dir(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(snapshots_dir_for(
        &data_root(app)?,
        portable_marker_exists(),
    ))
}

pub(crate) fn provider_profile_dir(app: &AppHandle, provider: &str) -> Result<PathBuf, String> {
    Ok(provider_profile_dir_for(
        &data_root(app)?,
        portable_marker_exists(),
        provider,
    ))
}

pub(crate) fn adapter_cache_path(app: &AppHandle, provider: &str) -> Result<PathBuf, String> {
    Ok(adapter_cache_path_for(
        &data_root(app)?,
        portable_marker_exists(),
        provider,
    ))
}

#[cfg(test)]
mod tests {
    use super::{
        adapter_cache_path_for, ensure_portable_dirs, main_webview_data_dir_for,
        provider_profile_dir_for, session_checkpoint_path_for, settings_path_for, snapshots_dir_for,
    };
    use std::path::Path;

    #[test]
    fn standard_layout_keeps_historical_paths() {
        let root = Path::new("C:/data");
        assert_eq!(settings_path_for(root, false), root.join("settings.json"));
        assert_eq!(
            session_checkpoint_path_for(root, false),
            root.join("session-checkpoint.json")
        );
        assert_eq!(snapshots_dir_for(root, false), root.join("snapshots"));
        assert_eq!(
            provider_profile_dir_for(root, false, "deepseek"),
            root.join("webviews").join("deepseek")
        );
        assert_eq!(
            adapter_cache_path_for(root, false, "deepseek"),
            root.join("adapters-cache").join("deepseek.json")
        );
    }

    #[test]
    fn portable_layout_uses_portable_subdirectories() {
        let root = Path::new("D:/Multi-AI-Portable");
        assert_eq!(
            settings_path_for(root, true),
            root.join("settings").join("settings.json")
        );
        assert_eq!(
            session_checkpoint_path_for(root, true),
            root.join("settings").join("session-checkpoint.json")
        );
        assert_eq!(
            snapshots_dir_for(root, true),
            root.join("conversations").join("snapshots")
        );
        assert_eq!(
            provider_profile_dir_for(root, true, "deepseek"),
            root.join("profiles").join("deepseek")
        );
        assert_eq!(
            adapter_cache_path_for(root, true, "deepseek"),
            root.join("adapters").join("deepseek.json")
        );
        assert_eq!(
            main_webview_data_dir_for(root),
            root.join("profiles").join("_app")
        );
    }

    #[test]
    fn ensure_portable_dirs_creates_layout() {
        let root = std::env::temp_dir().join(format!(
            "multi-ai-portable-layout-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        ensure_portable_dirs(&root).expect("create portable dirs");
        assert!(root.join("settings").is_dir());
        assert!(root.join("conversations").join("snapshots").is_dir());
        assert!(root.join("adapters").is_dir());
        assert!(root.join("profiles").is_dir());
        let _ = std::fs::remove_dir_all(&root);
    }
}
