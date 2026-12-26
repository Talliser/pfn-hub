use crate::models::BrowserMode;
use std::collections::HashMap;
use std::path::Path;
use tauri_plugin_opener::OpenerExt;

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
use windows as imp;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as imp;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as imp;

pub fn platform_name() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "windows"
    }
    #[cfg(target_os = "macos")]
    {
        "macos"
    }
    #[cfg(target_os = "linux")]
    {
        "linux"
    }
}

pub fn shell_command(command: &str) -> (String, Vec<String>) {
    imp::shell_command(command)
}

pub fn resolved_env() -> HashMap<String, String> {
    imp::resolved_env()
}

pub fn configure_background_command(cmd: &mut tokio::process::Command) {
    imp::configure_background_command(cmd);
}

pub fn open_folder(app: &tauri::AppHandle, dir: &str) -> Result<(), String> {
    if !Path::new(dir).exists() {
        return Err(format!("Directory does not exist: {dir}"));
    }
    app.opener()
        .open_path(dir, None::<&str>)
        .map_err(|e| format!("Failed to open folder: {e}"))
}

pub fn open_url(
    app: &tauri::AppHandle,
    url: &str,
    mode: &BrowserMode,
    custom_path: &str,
) -> Result<(), String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return Err("Only http:// and https:// URLs are supported".to_string());
    }

    match mode {
        BrowserMode::System => app
            .opener()
            .open_url(trimmed, None::<&str>)
            .map_err(|e| format!("Failed to open system browser: {e}")),
        BrowserMode::Chrome => {
            if imp::open_in_chrome(trimmed).is_ok() {
                Ok(())
            } else {
                // Graceful fallback if Chrome is not installed on the user's machine.
                app.opener()
                    .open_url(trimmed, None::<&str>)
                    .map_err(|e| format!("Chrome not found and fallback failed: {e}"))
            }
        }
        BrowserMode::Custom => {
            let custom = custom_path.trim();
            if custom.is_empty() {
                return app
                    .opener()
                    .open_url(trimmed, None::<&str>)
                    .map_err(|e| format!("Failed to open system browser: {e}"));
            }
            imp::open_in_custom_browser(custom, trimmed)
        }
    }
}

pub fn open_terminal(dir: &str) -> Result<(), String> {
    if !Path::new(dir).exists() {
        return Err(format!("Directory does not exist: {dir}"));
    }
    imp::open_terminal(dir)
}

pub fn open_editor(dir: &str) -> Result<(), String> {
    if !Path::new(dir).exists() {
        return Err(format!("Directory does not exist: {dir}"));
    }
    imp::open_editor(dir)
}

pub fn find_headless_browser() -> Option<String> {
    imp::find_headless_browser()
}
