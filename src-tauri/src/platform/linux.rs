use std::collections::HashMap;
use std::process::Command;

pub fn shell_command(command: &str) -> (String, Vec<String>) {
    (
        "/bin/sh".to_string(),
        vec!["-c".to_string(), command.to_string()],
    )
}

pub fn resolved_env() -> HashMap<String, String> {
    std::env::vars().collect()
}

pub fn configure_background_command(_cmd: &mut tokio::process::Command) {}

fn which_exists(bin: &str) -> bool {
    Command::new("which")
        .arg(bin)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn find_headless_browser() -> Option<String> {
    for bin in [
        "google-chrome",
        "google-chrome-stable",
        "chromium",
        "chromium-browser",
        "brave-browser",
        "microsoft-edge",
    ] {
        if which_exists(bin) {
            return Some(bin.to_string());
        }
    }
    None
}

pub fn open_in_chrome(url: &str) -> Result<(), String> {
    for bin in [
        "google-chrome",
        "google-chrome-stable",
        "chromium",
        "chromium-browser",
    ] {
        if which_exists(bin) {
            return Command::new(bin)
                .arg(url)
                .spawn()
                .map(|_| ())
                .map_err(|e| format!("Failed to launch {bin}: {e}"));
        }
    }
    Err("Chrome/Chromium not found".to_string())
}

pub fn open_in_custom_browser(custom_path: &str, url: &str) -> Result<(), String> {
    Command::new(custom_path)
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to launch custom browser '{custom_path}': {e}"))
}

pub fn open_terminal(dir: &str) -> Result<(), String> {
    let attempts: &[(&str, &[&str])] = &[
        ("x-terminal-emulator", &["--working-directory", dir]),
        ("gnome-terminal", &["--working-directory", dir]),
        ("konsole", &["--workdir", dir]),
        ("kitty", &["--directory", dir]),
        ("alacritty", &["--working-directory", dir]),
        ("xfce4-terminal", &["--working-directory", dir]),
    ];
    for (bin, args) in attempts {
        if which_exists(bin) && Command::new(bin).args(*args).spawn().is_ok() {
            return Ok(());
        }
    }
    Err("No supported terminal emulator found on PATH".to_string())
}

pub fn open_editor(dir: &str) -> Result<(), String> {
    for bin in ["code", "cursor"] {
        if which_exists(bin) && Command::new(bin).arg(dir).spawn().is_ok() {
            return Ok(());
        }
    }
    Err("No supported code editor (VS Code / Cursor) found on PATH".to_string())
}
