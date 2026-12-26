use crate::config::ConfigStore;
use crate::platform;
use base64::Engine;
use chrono::{DateTime, Local};
use std::fs;
use std::time::Duration;
use tokio::process::Command;

#[derive(Debug, Clone)]
pub struct CachedThumbnail {
    pub data_url: String,
    pub updated_at: String,
}

pub fn read_cached_thumbnail(store: &ConfigStore, project_id: &str) -> Option<CachedThumbnail> {
    let path = store.thumb_path(project_id);
    let bytes = fs::read(&path).ok()?;
    if bytes.is_empty() {
        return None;
    }
    let updated_at = fs::metadata(&path)
        .and_then(|m| m.modified())
        .ok()
        .map(|t| {
            let dt: DateTime<Local> = DateTime::from(t);
            dt.format("%Y-%m-%d %H:%M").to_string()
        })
        .unwrap_or_default();

    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    Some(CachedThumbnail {
        data_url: format!("data:image/png;base64,{encoded}"),
        updated_at,
    })
}

/// Optional best-effort thumbnail capture using an already-installed system browser
/// (Edge on Windows, Chrome/Chromium/Brave if present on macOS/Linux).
/// Never installs or requires any external browser; returns None cleanly if unavailable.
pub async fn capture_thumbnail(
    store: &ConfigStore,
    project_id: &str,
    target_url: &str,
) -> Option<CachedThumbnail> {
    let browser = platform::find_headless_browser()?;
    if !(target_url.starts_with("http://") || target_url.starts_with("https://")) {
        return None;
    }
    if store.ensure_dirs().is_err() {
        return None;
    }

    let out_path = store.thumb_path(project_id);
    let tmp_path = out_path.with_extension("png.tmp");
    let screenshot_arg = format!("--screenshot={}", tmp_path.to_string_lossy());

    let mut cmd = Command::new(browser);
    cmd.args([
        "--headless=new",
        "--disable-gpu",
        "--disable-extensions",
        "--disable-background-networking",
        "--disable-sync",
        "--hide-scrollbars",
        "--no-first-run",
        "--no-default-browser-check",
        "--window-size=1280,800",
        &screenshot_arg,
        target_url,
    ]);
    platform::configure_background_command(&mut cmd);

    let result = tokio::time::timeout(Duration::from_secs(10), cmd.output()).await;
    if let Ok(Ok(output)) = result {
        if output.status.success() && tmp_path.exists() {
            if fs::rename(&tmp_path, &out_path).is_err() {
                let _ = fs::remove_file(&out_path);
                let _ = fs::rename(&tmp_path, &out_path);
            }
            return read_cached_thumbnail(store, project_id);
        }
    }
    let _ = fs::remove_file(&tmp_path);
    None
}
