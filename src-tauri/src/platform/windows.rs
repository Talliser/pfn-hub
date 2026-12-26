use std::collections::HashMap;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn shell_command(command: &str) -> (String, Vec<String>) {
    (
        "cmd.exe".to_string(),
        vec!["/C".to_string(), command.to_string()],
    )
}

pub fn resolved_env() -> HashMap<String, String> {
    std::env::vars().collect()
}

pub fn configure_background_command(cmd: &mut tokio::process::Command) {
    cmd.creation_flags(CREATE_NO_WINDOW);
}

fn find_chrome_binary() -> Option<String> {
    let mut candidates = vec![
        r"C:\Program Files\Google\Chrome\Application\chrome.exe".to_string(),
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe".to_string(),
    ];
    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        candidates.push(format!(r"{local_app}\Google\Chrome\Application\chrome.exe"));
    }
    candidates.into_iter().find(|p| Path::new(p).exists())
}

pub fn find_headless_browser() -> Option<String> {
    if let Some(chrome) = find_chrome_binary() {
        return Some(chrome);
    }
    let mut edge_candidates = vec![
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe".to_string(),
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe".to_string(),
    ];
    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        edge_candidates.push(format!(
            r"{local_app}\Microsoft\Edge\Application\msedge.exe"
        ));
    }
    edge_candidates.into_iter().find(|p| Path::new(p).exists())
}

pub fn open_in_chrome(url: &str) -> Result<(), String> {
    let chrome = find_chrome_binary().ok_or_else(|| "Chrome not found".to_string())?;
    Command::new(chrome)
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to launch Chrome: {e}"))
}

pub fn open_in_custom_browser(custom_path: &str, url: &str) -> Result<(), String> {
    Command::new(custom_path)
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to launch custom browser '{custom_path}': {e}"))
}

pub fn open_terminal(dir: &str) -> Result<(), String> {
    if Command::new("wt.exe").args(["-d", dir]).spawn().is_ok() {
        return Ok(());
    }
    Command::new("powershell.exe")
        .args([
            "-NoExit",
            "-Command",
            &format!("Set-Location -LiteralPath '{dir}'"),
        ])
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to open terminal: {e}"))
}

pub fn open_editor(dir: &str) -> Result<(), String> {
    for bin in ["code.cmd", "code", "cursor.cmd", "cursor"] {
        if Command::new(bin)
            .arg(dir)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .is_ok()
        {
            return Ok(());
        }
    }
    Err("No supported code editor (VS Code / Cursor) found on PATH".to_string())
}
