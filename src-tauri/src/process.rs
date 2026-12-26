use crate::config::ConfigStore;
use crate::models::{LogLine, Project, ProjectRuntimeSnapshot, ProjectStatus, Settings};
use crate::{platform, thumbnails};
use chrono::Local;
use process_wrap::tokio::{TokioChildWrapper, TokioCommandWrap};
use regex::Regex;
use serde::Serialize;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;
use std::process::Stdio;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, Mutex};
use tokio_util::sync::CancellationToken;

#[cfg(unix)]
use process_wrap::tokio::ProcessGroup;
#[cfg(windows)]
use process_wrap::tokio::{CreationFlags, JobObject};

const MAX_LOG_LINES: usize = 2000;

fn ansi_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\x1B\[[0-9;?]*[ -/]*[@-~]").expect("valid ansi regex"))
}

fn url_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"https?://(?:127\.0\.0\.1|localhost|0\.0\.0\.0|\[::1\]):\d+(?:/[^\s]*)?")
            .expect("valid url regex")
    })
}

pub fn strip_ansi(input: &str) -> String {
    ansi_regex().replace_all(input, "").to_string()
}

pub fn detect_local_url(line: &str) -> Option<String> {
    let m = url_regex().find(line)?;
    let raw = m
        .as_str()
        .trim_end_matches([')', ']', ',', ';', '.', '"', '\'']);
    Some(
        raw.replace("0.0.0.0", "127.0.0.1")
            .replace("[::1]", "127.0.0.1"),
    )
}

fn now_ts() -> String {
    Local::now().format("%H:%M:%S").to_string()
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectLogsBatchEvent {
    pub id: String,
    pub lines: Vec<LogLine>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectStatusEvent {
    pub id: String,
    pub status: ProjectStatus,
    pub pid: Option<u32>,
    pub detected_url: Option<String>,
    pub started_at_ms: Option<i64>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectThumbnailEvent {
    pub id: String,
    pub thumbnail_data_url: String,
    pub thumbnail_updated_at: String,
}

struct ProjectEntry {
    status: ProjectStatus,
    pid: Option<u32>,
    detected_url: Option<String>,
    started_at_ms: Option<i64>,
    last_error: Option<String>,
    logs: VecDeque<LogLine>,
    child: Option<Arc<Mutex<Box<dyn TokioChildWrapper>>>>,
    cancel: Option<CancellationToken>,
}

impl Default for ProjectEntry {
    fn default() -> Self {
        Self {
            status: ProjectStatus::Stopped,
            pid: None,
            detected_url: None,
            started_at_ms: None,
            last_error: None,
            logs: VecDeque::with_capacity(256),
            child: None,
            cancel: None,
        }
    }
}

struct PendingLog {
    project_id: String,
    line: LogLine,
}

#[derive(Clone)]
pub struct ProcessManager {
    entries: Arc<Mutex<HashMap<String, ProjectEntry>>>,
    captured_once: Arc<Mutex<HashSet<String>>>,
    log_tx: Arc<Mutex<Option<mpsc::UnboundedSender<PendingLog>>>>,
    store: ConfigStore,
}

impl ProcessManager {
    pub fn new(store: ConfigStore) -> Self {
        Self {
            entries: Arc::new(Mutex::new(HashMap::new())),
            captured_once: Arc::new(Mutex::new(HashSet::new())),
            log_tx: Arc::new(Mutex::new(None)),
            store,
        }
    }

    /// Starts a lightweight background flusher that batches stdout/stderr lines
    /// every 80ms so high-volume logs never saturate Tauri IPC or freeze the UI.
    async fn ensure_log_flusher(&self, app: &AppHandle) -> mpsc::UnboundedSender<PendingLog> {
        let mut guard = self.log_tx.lock().await;
        if let Some(tx) = guard.as_ref() {
            return tx.clone();
        }
        let (tx, mut rx) = mpsc::unbounded_channel::<PendingLog>();
        let app_c = app.clone();
        let entries_c = self.entries.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(80));
            let mut buckets: HashMap<String, Vec<LogLine>> = HashMap::new();
            loop {
                tokio::select! {
                    item = rx.recv() => {
                        match item {
                            Some(pending) => {
                                buckets.entry(pending.project_id).or_default().push(pending.line);
                                // Drain immediately available items without blocking
                                while let Ok(more) = rx.try_recv() {
                                    buckets.entry(more.project_id).or_default().push(more.line);
                                }
                            }
                            None => break,
                        }
                    }
                    _ = interval.tick() => {
                        if buckets.is_empty() {
                            continue;
                        }
                        let drained: HashMap<String, Vec<LogLine>> = std::mem::take(&mut buckets);
                        {
                            let mut map = entries_c.lock().await;
                            for (pid, lines) in &drained {
                                let entry = map.entry(pid.clone()).or_default();
                                for line in lines {
                                    if entry.logs.len() >= MAX_LOG_LINES {
                                        entry.logs.pop_front();
                                    }
                                    entry.logs.push_back(line.clone());
                                }
                            }
                        }
                        for (id, lines) in drained {
                            let _ = app_c.emit("project-logs-batch", ProjectLogsBatchEvent { id, lines });
                        }
                    }
                }
            }
        });
        *guard = Some(tx.clone());
        tx
    }

    pub async fn snapshots(&self, projects: &[Project]) -> Vec<ProjectRuntimeSnapshot> {
        let map = self.entries.lock().await;
        projects
            .iter()
            .map(|p| {
                let thumb = thumbnails::read_cached_thumbnail(&self.store, &p.id);
                if let Some(entry) = map.get(&p.id) {
                    ProjectRuntimeSnapshot {
                        id: p.id.clone(),
                        status: entry.status,
                        pid: entry.pid,
                        detected_url: entry.detected_url.clone(),
                        started_at_ms: entry.started_at_ms,
                        last_error: entry.last_error.clone(),
                        logs: entry.logs.iter().cloned().collect(),
                        thumbnail_data_url: thumb.as_ref().map(|t| t.data_url.clone()),
                        thumbnail_updated_at: thumb.as_ref().map(|t| t.updated_at.clone()),
                    }
                } else {
                    ProjectRuntimeSnapshot {
                        id: p.id.clone(),
                        status: ProjectStatus::Stopped,
                        pid: None,
                        detected_url: None,
                        started_at_ms: None,
                        last_error: None,
                        logs: vec![],
                        thumbnail_data_url: thumb.as_ref().map(|t| t.data_url.clone()),
                        thumbnail_updated_at: thumb.as_ref().map(|t| t.updated_at.clone()),
                    }
                }
            })
            .collect()
    }

    pub async fn clear_logs(&self, project_id: &str) {
        let mut map = self.entries.lock().await;
        if let Some(entry) = map.get_mut(project_id) {
            entry.logs.clear();
        }
    }

    pub async fn append_log(&self, app: &AppHandle, project_id: &str, text: String, stream: &str) {
        let clean = strip_ansi(&text);
        let line = LogLine {
            ts: now_ts(),
            text: clean,
            stream: stream.to_string(),
        };
        let tx = self.ensure_log_flusher(app).await;
        let _ = tx.send(PendingLog {
            project_id: project_id.to_string(),
            line,
        });
    }

    async fn emit_status(&self, app: &AppHandle, project_id: &str) {
        let event = {
            let map = self.entries.lock().await;
            let entry = map.get(project_id);
            ProjectStatusEvent {
                id: project_id.to_string(),
                status: entry.map(|e| e.status).unwrap_or(ProjectStatus::Stopped),
                pid: entry.and_then(|e| e.pid),
                detected_url: entry.and_then(|e| e.detected_url.clone()),
                started_at_ms: entry.and_then(|e| e.started_at_ms),
                last_error: entry.and_then(|e| e.last_error.clone()),
            }
        };
        let _ = app.emit("project-status", event);
    }

    pub async fn start_project(
        &self,
        app: AppHandle,
        project: Project,
        settings: Settings,
    ) -> Result<(), String> {
        if !Path::new(&project.directory).exists() {
            return Err(format!(
                "Project directory does not exist: {}",
                project.directory
            ));
        }
        if project.command.trim().is_empty() {
            return Err("Start command cannot be empty".to_string());
        }

        // Prevent duplicate concurrent starts
        {
            let map = self.entries.lock().await;
            if let Some(existing) = map.get(&project.id) {
                if matches!(
                    existing.status,
                    ProjectStatus::Running | ProjectStatus::Starting
                ) {
                    return Ok(());
                }
            }
        }

        let (program, args) = platform::shell_command(&project.command);
        let mut env_map = platform::resolved_env();
        // Ensure Python/Node dev servers stream UTF-8 output promptly in background pipes
        env_map
            .entry("PYTHONUTF8".to_string())
            .or_insert_with(|| "1".to_string());
        env_map
            .entry("PYTHONIOENCODING".to_string())
            .or_insert_with(|| "utf-8".to_string());
        env_map
            .entry("PYTHONUNBUFFERED".to_string())
            .or_insert_with(|| "1".to_string());
        for (k, v) in &project.env {
            env_map.insert(k.clone(), v.clone());
        }

        let mut wrap = TokioCommandWrap::with_new(&program, |cmd| {
            cmd.args(&args)
                .current_dir(&project.directory)
                .envs(&env_map)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
        });

        #[cfg(windows)]
        {
            // NOTE: In process-wrap 8.2.2, `spawn()` moves `self.wrappers` out via `mem::take`
            // before calling `pre_spawn`, so `JobObject::pre_spawn` cannot read an earlier
            // `CreationFlags` wrapper and would overwrite flags with `CREATE_SUSPENDED` alone.
            // Wrapping `JobObject` FIRST and `CreationFlags(CREATE_NO_WINDOW | CREATE_SUSPENDED)`
            // SECOND guarantees BOTH flags are active: hidden background execution with zero
            // console window AND suspended startup so `JobObject::wrap_child` attaches cleanly.
            wrap.wrap(JobObject);
            wrap.wrap(CreationFlags(
                windows::Win32::System::Threading::CREATE_NO_WINDOW
                    | windows::Win32::System::Threading::CREATE_SUSPENDED,
            ));
        }
        #[cfg(unix)]
        {
            wrap.wrap(ProcessGroup::leader());
        }

        let mut child = wrap
            .spawn()
            .map_err(|e| format!("Failed to spawn command '{}': {e}", project.command))?;

        let pid = child.id();
        let stdout = child.stdout().take();
        let stderr = child.stderr().take();
        let child_arc = Arc::new(Mutex::new(child));
        let cancel = CancellationToken::new();
        let started_ms = Local::now().timestamp_millis();

        {
            let mut map = self.entries.lock().await;
            let entry = map.entry(project.id.clone()).or_default();
            if let Some(old_cancel) = entry.cancel.take() {
                old_cancel.cancel();
            }
            entry.status = ProjectStatus::Starting;
            entry.pid = pid;
            entry.detected_url = None;
            entry.started_at_ms = Some(started_ms);
            entry.last_error = None;
            entry.child = Some(child_arc.clone());
            entry.cancel = Some(cancel.clone());
        }

        self.append_log(
            &app,
            &project.id,
            format!("$ {}", project.command),
            "system",
        )
        .await;
        self.emit_status(&app, &project.id).await;

        // Stream stdout
        if let Some(out) = stdout {
            let mgr = self.clone();
            let app_c = app.clone();
            let pid_str = project.id.clone();
            tokio::spawn(async move {
                let mut lines = BufReader::new(out).lines();
                while let Ok(Some(raw)) = lines.next_line().await {
                    let clean = strip_ansi(&raw);
                    if let Some(found) = detect_local_url(&clean) {
                        let mut changed = false;
                        {
                            let mut map = mgr.entries.lock().await;
                            if let Some(entry) = map.get_mut(&pid_str) {
                                if entry.detected_url.as_deref() != Some(&found) {
                                    entry.detected_url = Some(found);
                                    changed = true;
                                }
                            }
                        }
                        if changed {
                            mgr.emit_status(&app_c, &pid_str).await;
                        }
                    }
                    mgr.append_log(&app_c, &pid_str, raw, "stdout").await;
                }
            });
        }

        // Stream stderr
        if let Some(err) = stderr {
            let mgr = self.clone();
            let app_c = app.clone();
            let pid_str = project.id.clone();
            tokio::spawn(async move {
                let mut lines = BufReader::new(err).lines();
                while let Ok(Some(raw)) = lines.next_line().await {
                    let clean = strip_ansi(&raw);
                    if let Some(found) = detect_local_url(&clean) {
                        let mut changed = false;
                        {
                            let mut map = mgr.entries.lock().await;
                            if let Some(entry) = map.get_mut(&pid_str) {
                                if entry.detected_url.as_deref() != Some(&found) {
                                    entry.detected_url = Some(found);
                                    changed = true;
                                }
                            }
                        }
                        if changed {
                            mgr.emit_status(&app_c, &pid_str).await;
                        }
                    }
                    mgr.append_log(&app_c, &pid_str, raw, "stderr").await;
                }
            });
        }

        // Monitor process exit
        {
            let mgr = self.clone();
            let app_c = app.clone();
            let pid_str = project.id.clone();
            let child_wait = child_arc.clone();
            let cancel_wait = cancel.clone();
            tokio::spawn(async move {
                let exit_status = loop {
                    tokio::time::sleep(Duration::from_millis(250)).await;
                    let mut guard = child_wait.lock().await;
                    match guard.try_wait() {
                        Ok(Some(status)) => break Some(status),
                        Ok(None) => continue,
                        Err(_) => break None,
                    }
                };
                cancel_wait.cancel();

                let was_stopping = {
                    let mut map = mgr.entries.lock().await;
                    if let Some(entry) = map.get_mut(&pid_str) {
                        let stopping = entry.status == ProjectStatus::Stopping;
                        entry.child = None;
                        entry.pid = None;
                        entry.started_at_ms = None;
                        entry.cancel = None;
                        if stopping || exit_status.map(|s| s.success()).unwrap_or(false) {
                            entry.status = ProjectStatus::Stopped;
                            entry.last_error = None;
                        } else {
                            entry.status = ProjectStatus::Error;
                            entry.last_error = Some(match exit_status.and_then(|s| s.code()) {
                                Some(code) => format!("Exited with code {code}"),
                                None => "Process terminated unexpectedly".to_string(),
                            });
                        }
                        stopping
                    } else {
                        true
                    }
                };

                if !was_stopping {
                    let msg = match exit_status.and_then(|s| s.code()) {
                        Some(code) => format!("Process exited (code {code})"),
                        None => "Process exited".to_string(),
                    };
                    mgr.append_log(&app_c, &pid_str, msg, "system").await;
                }
                mgr.emit_status(&app_c, &pid_str).await;
            });
        }

        // Adaptive TCP readiness probe + gentle background snapshot capture
        {
            let mgr = self.clone();
            let app_c = app.clone();
            let project_c = project.clone();
            let settings_c = settings.clone();
            let cancel_probe = cancel.clone();
            tokio::spawn(async move {
                let target_port = project_c.effective_port();
                let mut became_ready = false;

                if let Some(port) = target_port {
                    for _ in 0..75 {
                        if cancel_probe.is_cancelled() {
                            return;
                        }
                        if TcpStream::connect(("127.0.0.1", port)).await.is_ok() {
                            became_ready = true;
                            break;
                        }
                        tokio::time::sleep(Duration::from_millis(200)).await;
                    }
                } else {
                    tokio::select! {
                        _ = cancel_probe.cancelled() => return,
                        _ = tokio::time::sleep(Duration::from_millis(1200)) => {
                            became_ready = true;
                        }
                    }
                }

                if cancel_probe.is_cancelled() {
                    return;
                }

                let live_url = {
                    let mut map = mgr.entries.lock().await;
                    if let Some(entry) = map.get_mut(&project_c.id) {
                        if entry.status == ProjectStatus::Starting {
                            entry.status = ProjectStatus::Running;
                        }
                        entry
                            .detected_url
                            .clone()
                            .unwrap_or_else(|| project_c.url.clone())
                    } else {
                        return;
                    }
                };
                mgr.emit_status(&app_c, &project_c.id).await;

                if became_ready && settings_c.auto_open_browser && !live_url.trim().is_empty() {
                    let _ = platform::open_url(
                        &app_c,
                        &live_url,
                        &settings_c.browser_mode,
                        &settings_c.custom_browser_path,
                    );
                }

                // Best-effort snapshot once per successful capture after a short settle delay
                // so it does not compete with initial server boot or UI interaction.
                if became_ready && !live_url.trim().is_empty() {
                    let already_captured = {
                        let set = mgr.captured_once.lock().await;
                        set.contains(&project_c.id)
                    };
                    if already_captured {
                        return;
                    }
                    tokio::select! {
                        _ = cancel_probe.cancelled() => return,
                        _ = tokio::time::sleep(Duration::from_millis(2000)) => {}
                    }
                    if let Some(thumb) =
                        thumbnails::capture_thumbnail(&mgr.store, &project_c.id, &live_url).await
                    {
                        {
                            let mut set = mgr.captured_once.lock().await;
                            set.insert(project_c.id.clone());
                        }
                        let _ = app_c.emit(
                            "project-thumbnail",
                            ProjectThumbnailEvent {
                                id: project_c.id.clone(),
                                thumbnail_data_url: thumb.data_url,
                                thumbnail_updated_at: thumb.updated_at,
                            },
                        );
                    }
                }
            });
        }

        Ok(())
    }

    pub async fn stop_project(&self, app: &AppHandle, project_id: &str) -> Result<(), String> {
        let (child_opt, cancel_opt) = {
            let mut map = self.entries.lock().await;
            let Some(entry) = map.get_mut(project_id) else {
                return Ok(());
            };
            entry.status = ProjectStatus::Stopping;
            (entry.child.clone(), entry.cancel.take())
        };

        if let Some(token) = cancel_opt {
            token.cancel();
        }
        self.emit_status(app, project_id).await;

        if let Some(child_arc) = child_opt {
            let mut guard = child_arc.lock().await;
            let _ = Box::into_pin(guard.kill()).await;
            let _ = tokio::time::timeout(Duration::from_secs(3), Box::into_pin(guard.wait())).await;
        }

        {
            let mut map = self.entries.lock().await;
            if let Some(entry) = map.get_mut(project_id) {
                entry.status = ProjectStatus::Stopped;
                entry.pid = None;
                entry.started_at_ms = None;
                entry.child = None;
                entry.last_error = None;
            }
        }
        self.append_log(app, project_id, "Server stopped".to_string(), "system")
            .await;
        self.emit_status(app, project_id).await;
        Ok(())
    }

    pub async fn restart_project(
        &self,
        app: AppHandle,
        project: Project,
        settings: Settings,
    ) -> Result<(), String> {
        self.stop_project(&app, &project.id).await?;

        if let Some(port) = project.effective_port() {
            for _ in 0..20 {
                if TcpStream::connect(("127.0.0.1", port)).await.is_err() {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(150)).await;
            }
        }

        self.start_project(app, project, settings).await
    }

    pub async fn stop_all(&self, app: &AppHandle) {
        let ids: Vec<String> = {
            let map = self.entries.lock().await;
            map.iter()
                .filter(|(_, e)| {
                    matches!(
                        e.status,
                        ProjectStatus::Running | ProjectStatus::Starting | ProjectStatus::Stopping
                    )
                })
                .map(|(id, _)| id.clone())
                .collect()
        };
        for id in ids {
            let _ = self.stop_project(app, &id).await;
        }
    }

    pub async fn run_quick_action(
        &self,
        app: AppHandle,
        project: Project,
        label: String,
        command: String,
    ) -> Result<(), String> {
        if !Path::new(&project.directory).exists() {
            return Err(format!(
                "Project directory does not exist: {}",
                project.directory
            ));
        }

        self.append_log(
            &app,
            &project.id,
            format!("[{label}] $ {command}"),
            "system",
        )
        .await;

        let (program, args) = platform::shell_command(&command);
        let mut env_map = platform::resolved_env();
        for (k, v) in &project.env {
            env_map.insert(k.clone(), v.clone());
        }

        let mut cmd = tokio::process::Command::new(&program);
        cmd.args(&args)
            .current_dir(&project.directory)
            .envs(&env_map)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        platform::configure_background_command(&mut cmd);

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Failed to run action '{label}': {e}"))?;
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        let mgr = self.clone();
        let app_c = app.clone();
        let pid_str = project.id.clone();

        tokio::spawn(async move {
            let out_task = tokio::spawn({
                let mgr = mgr.clone();
                let app = app_c.clone();
                let pid = pid_str.clone();
                async move {
                    if let Some(out) = stdout {
                        let mut lines = BufReader::new(out).lines();
                        while let Ok(Some(line)) = lines.next_line().await {
                            mgr.append_log(&app, &pid, line, "stdout").await;
                        }
                    }
                }
            });
            let err_task = tokio::spawn({
                let mgr = mgr.clone();
                let app = app_c.clone();
                let pid = pid_str.clone();
                async move {
                    if let Some(err) = stderr {
                        let mut lines = BufReader::new(err).lines();
                        while let Ok(Some(line)) = lines.next_line().await {
                            mgr.append_log(&app, &pid, line, "stderr").await;
                        }
                    }
                }
            });

            let status = child.wait().await;
            let _ = out_task.await;
            let _ = err_task.await;

            let summary = match status {
                Ok(s) if s.success() => format!("[{label}] Done (exit 0)"),
                Ok(s) => format!("[{label}] Failed (exit {:?})", s.code()),
                Err(e) => format!("[{label}] Error: {e}"),
            };
            mgr.append_log(&app_c, &pid_str, summary, "system").await;
        });

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_ansi_sequences() {
        let input = "\x1b[32m➜  Local:\x1b[39m   \x1b[36mhttp://localhost:5173/\x1b[39m";
        assert_eq!(strip_ansi(input), "➜  Local:   http://localhost:5173/");
    }

    #[test]
    fn detects_and_normalizes_local_urls() {
        assert_eq!(
            detect_local_url("Uvicorn running on http://0.0.0.0:8000 (Press CTRL+C)"),
            Some("http://127.0.0.1:8000".to_string())
        );
        assert_eq!(
            detect_local_url("➜  Local:   http://localhost:5173/"),
            Some("http://localhost:5173/".to_string())
        );
        assert_eq!(detect_local_url("no url here"), None);
    }
}
