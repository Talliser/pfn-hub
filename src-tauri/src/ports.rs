use crate::models::PortListener;
use crate::platform;
use std::collections::HashSet;
use tokio::process::Command;

pub async fn inspect_port(port: u16) -> Result<Vec<PortListener>, String> {
    if port == 0 {
        return Ok(vec![]);
    }
    #[cfg(target_os = "windows")]
    {
        inspect_port_windows(port).await
    }
    #[cfg(not(target_os = "windows"))]
    {
        inspect_port_unix(port).await
    }
}

pub async fn free_port(port: u16) -> Result<Vec<u32>, String> {
    let listeners = inspect_port(port).await?;
    let self_pid = std::process::id();
    let mut killed = Vec::new();
    let mut seen = HashSet::new();

    for listener in listeners {
        if listener.pid == 0 || listener.pid == self_pid || !seen.insert(listener.pid) {
            continue;
        }
        kill_pid(listener.pid).await?;
        killed.push(listener.pid);
    }
    Ok(killed)
}

#[cfg(target_os = "windows")]
async fn inspect_port_windows(port: u16) -> Result<Vec<PortListener>, String> {
    let mut cmd = Command::new("netstat.exe");
    cmd.args(["-ano", "-p", "TCP"]);
    platform::configure_background_command(&mut cmd);

    let out = cmd
        .output()
        .await
        .map_err(|e| format!("Failed to run netstat: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let suffix = format!(":{port}");
    let mut pids = Vec::new();
    let mut seen = HashSet::new();

    for line in text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 5 {
            continue;
        }
        if !parts[0].eq_ignore_ascii_case("TCP") {
            continue;
        }
        if !parts[3].eq_ignore_ascii_case("LISTENING") {
            continue;
        }
        if parts[1].ends_with(&suffix) {
            if let Ok(pid) = parts[4].parse::<u32>() {
                if pid > 0 && seen.insert(pid) {
                    pids.push(pid);
                }
            }
        }
    }

    let mut result = Vec::with_capacity(pids.len());
    for pid in pids {
        let name = lookup_windows_process_name(pid).await;
        result.push(PortListener {
            port,
            pid,
            process_name: name,
        });
    }
    Ok(result)
}

#[cfg(target_os = "windows")]
async fn lookup_windows_process_name(pid: u32) -> String {
    let mut cmd = Command::new("tasklist.exe");
    cmd.args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"]);
    platform::configure_background_command(&mut cmd);
    if let Ok(out) = cmd.output().await {
        let line = String::from_utf8_lossy(&out.stdout);
        if let Some(first_col) = line.lines().next().and_then(|l| l.split(',').next()) {
            let trimmed = first_col.trim().trim_matches('"');
            if !trimmed.is_empty() && !trimmed.starts_with("INFO:") {
                return trimmed.to_string();
            }
        }
    }
    format!("PID {pid}")
}

#[cfg(not(target_os = "windows"))]
async fn inspect_port_unix(port: u16) -> Result<Vec<PortListener>, String> {
    let mut cmd = Command::new("lsof");
    cmd.args(["-nP", &format!("-iTCP:{port}"), "-sTCP:LISTEN", "-F", "pc"]);
    platform::configure_background_command(&mut cmd);

    if let Ok(out) = cmd.output().await {
        let text = String::from_utf8_lossy(&out.stdout);
        let mut current_pid: Option<u32> = None;
        let mut seen = HashSet::new();
        let mut listeners = Vec::new();

        for line in text.lines() {
            if let Some(rest) = line.strip_prefix('p') {
                current_pid = rest.trim().parse::<u32>().ok();
            } else if let Some(rest) = line.strip_prefix('c') {
                if let Some(pid) = current_pid {
                    if pid > 0 && seen.insert(pid) {
                        listeners.push(PortListener {
                            port,
                            pid,
                            process_name: rest.trim().to_string(),
                        });
                    }
                }
            }
        }
        return Ok(listeners);
    }

    // Fallback on Linux minimal distros without lsof: try `ss -ltnp`.
    let mut ss = Command::new("ss");
    ss.args(["-ltnp"]);
    platform::configure_background_command(&mut ss);
    let out = ss
        .output()
        .await
        .map_err(|e| format!("Failed to inspect ports (lsof/ss unavailable): {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let needle = format!(":{port}");
    let re = regex::Regex::new(r#"\("([^"]+)",pid=(\d+)"#).map_err(|e| e.to_string())?;
    let mut seen = HashSet::new();
    let mut listeners = Vec::new();

    for line in text.lines() {
        if !line.contains(&needle) {
            continue;
        }
        for caps in re.captures_iter(line) {
            let name = caps
                .get(1)
                .map(|m| m.as_str().to_string())
                .unwrap_or_default();
            if let Some(pid) = caps.get(2).and_then(|m| m.as_str().parse::<u32>().ok()) {
                if pid > 0 && seen.insert(pid) {
                    listeners.push(PortListener {
                        port,
                        pid,
                        process_name: name,
                    });
                }
            }
        }
    }
    Ok(listeners)
}

async fn kill_pid(pid: u32) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let mut cmd = Command::new("taskkill.exe");
        cmd.args(["/PID", &pid.to_string(), "/T", "/F"]);
        platform::configure_background_command(&mut cmd);
        let status = cmd
            .status()
            .await
            .map_err(|e| format!("Failed to run taskkill for PID {pid}: {e}"))?;
        if status.success() {
            Ok(())
        } else {
            Err(format!(
                "taskkill exited with status {status} for PID {pid}"
            ))
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut term = Command::new("kill");
        term.args(["-TERM", &pid.to_string()]);
        platform::configure_background_command(&mut term);
        let _ = term.status().await;

        tokio::time::sleep(std::time::Duration::from_millis(250)).await;

        let mut kill = Command::new("kill");
        kill.args(["-KILL", &pid.to_string()]);
        platform::configure_background_command(&mut kill);
        let _ = kill.status().await;
        Ok(())
    }
}
