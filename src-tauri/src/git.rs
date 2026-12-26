use crate::models::GitStatusInfo;
use crate::platform;
use std::path::Path;
use std::time::Duration;
use tokio::process::Command;

async fn run_git(dir: &str, args: &[&str]) -> Option<String> {
    let mut cmd = Command::new("git");
    cmd.args(args).current_dir(dir);
    platform::configure_background_command(&mut cmd);
    let out = tokio::time::timeout(Duration::from_secs(4), cmd.output())
        .await
        .ok()?
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

pub async fn get_git_status(dir: &str) -> GitStatusInfo {
    if !Path::new(dir).exists() {
        return GitStatusInfo {
            available: false,
            is_repo: false,
            branch: String::new(),
            last_commit: String::new(),
            changed_files: vec![],
            dirty_count: 0,
        };
    }

    let is_repo = run_git(dir, &["rev-parse", "--is-inside-work-tree"])
        .await
        .map(|s| s == "true")
        .unwrap_or(false);

    if !is_repo {
        return GitStatusInfo {
            available: true,
            is_repo: false,
            branch: String::new(),
            last_commit: String::new(),
            changed_files: vec![],
            dirty_count: 0,
        };
    }

    let branch = run_git(dir, &["rev-parse", "--abbrev-ref", "HEAD"])
        .await
        .unwrap_or_else(|| "HEAD".to_string());
    let last_commit = run_git(dir, &["log", "-1", "--format=%h %s"])
        .await
        .unwrap_or_default();
    let status_raw = run_git(dir, &["status", "--porcelain"])
        .await
        .unwrap_or_default();

    let changed_files: Vec<String> = status_raw
        .lines()
        .filter(|l| !l.trim().is_empty())
        .take(50)
        .map(|l| l.trim().to_string())
        .collect();
    let dirty_count = status_raw.lines().filter(|l| !l.trim().is_empty()).count();

    GitStatusInfo {
        available: true,
        is_repo: true,
        branch,
        last_commit,
        changed_files,
        dirty_count,
    }
}
