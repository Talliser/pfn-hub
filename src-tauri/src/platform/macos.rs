use std::collections::HashMap;
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;

static LOGIN_PATH: OnceLock<String> = OnceLock::new();

pub fn shell_command(command: &str) -> (String, Vec<String>) {
    (
        "/bin/sh".to_string(),
        vec!["-c".to_string(), command.to_string()],
    )
}

fn resolve_login_path() -> String {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".to_string());
    let output = Command::new(&shell)
        .args(["-lc", "printf '%s' \"$PATH\""])
        .output();
    if let Ok(out) = output {
        if out.status.success() {
            let p = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !p.is_empty() {
                return p;
            }
        }
    }
    let current = std::env::var("PATH").unwrap_or_default();
    format!("/opt/homebrew/bin:/usr/local/bin:{current}")
}

pub fn resolved_env() -> HashMap<String, String> {
    let mut env: HashMap<String, String> = std::env::vars().collect();
    let path = LOGIN_PATH.get_or_init(resolve_login_path).clone();
    env.insert("PATH".to_string(), path);
    env
}

pub fn configure_background_command(cmd: &mut tokio::process::Command) {
    let path = LOGIN_PATH.get_or_init(resolve_login_path);
    cmd.env("PATH", path);
}

pub fn find_headless_browser() -> Option<String> {
    let candidates = [
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Chromium.app/Contents/MacOS/Chromium",
        "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser",
        "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
    ];
    candidates
        .iter()
        .find(|p| Path::new(p).exists())
        .map(|s| (*s).to_string())
}

pub fn open_in_chrome(url: &str) -> Result<(), String> {
    let status = Command::new("open")
        .args(["-a", "Google Chrome", url])
        .status()
        .map_err(|e| format!("Failed to run open: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("Google Chrome is not installed".to_string())
    }
}

pub fn open_in_custom_browser(custom_path: &str, url: &str) -> Result<(), String> {
    if custom_path.ends_with(".app") {
        let status = Command::new("open")
            .args(["-a", custom_path, url])
            .status()
            .map_err(|e| format!("Failed to open browser app '{custom_path}': {e}"))?;
        if status.success() {
            return Ok(());
        }
        return Err(format!("Browser app '{custom_path}' failed to launch"));
    }
    Command::new(custom_path)
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to launch custom browser '{custom_path}': {e}"))
}

pub fn open_terminal(dir: &str) -> Result<(), String> {
    Command::new("open")
        .args(["-a", "Terminal", dir])
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to open Terminal: {e}"))
}

pub fn open_editor(dir: &str) -> Result<(), String> {
    let env = resolved_env();
    for bin in ["code", "cursor"] {
        if Command::new(bin).arg(dir).envs(&env).spawn().is_ok() {
            return Ok(());
        }
    }
    if Command::new("open")
        .args(["-a", "Visual Studio Code", dir])
        .spawn()
        .is_ok()
    {
        return Ok(());
    }
    Err("No supported code editor (VS Code / Cursor) found".to_string())
}
