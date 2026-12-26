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
/// (Edge/Chrome/Chromium/Brave if present). Never installs or requires any browser.
/// Uses an isolated temporary `--user-data-dir` so an already-open Chrome/Edge window
/// never hijacks or cancels the headless capture.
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

    let run_id = uuid::Uuid::new_v4().simple().to_string();
    let work_dir = std::env::temp_dir().join(format!("pfn_hub_snap_{run_id}"));
    let profile_dir = work_dir.join("profile");
    let tmp_png = work_dir.join("capture.png");
    if fs::create_dir_all(&profile_dir).is_err() {
        return None;
    }

    let user_data_arg = format!("--user-data-dir={}", profile_dir.to_string_lossy());
    let screenshot_arg = format!("--screenshot={}", tmp_png.to_string_lossy());

    let mut cmd = Command::new(browser);
    cmd.args([
        "--headless=new",
        &user_data_arg,
        "--disable-gpu",
        "--disable-extensions",
        "--disable-background-networking",
        "--disable-sync",
        "--hide-scrollbars",
        "--no-first-run",
        "--no-default-browser-check",
        "--virtual-time-budget=3000",
        "--window-size=1280,800",
        &screenshot_arg,
        target_url,
    ]);
    platform::configure_background_command(&mut cmd);

    let out_path = store.thumb_path(project_id);
    let result = tokio::time::timeout(Duration::from_secs(14), cmd.output()).await;
    let captured = match result {
        Ok(Ok(_)) if tmp_png.exists() => {
            if fs::metadata(&tmp_png).map(|m| m.len() > 0).unwrap_or(false) {
                if fs::copy(&tmp_png, &out_path).is_ok() {
                    read_cached_thumbnail(store, project_id)
                } else {
                    None
                }
            } else {
                None
            }
        }
        _ => None,
    };

    let _ = fs::remove_dir_all(&work_dir);
    captured
}
