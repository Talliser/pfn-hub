use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct QuickRoute {
    pub label: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct QuickAction {
    pub id: String,
    pub label: String,
    pub command: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub directory: String,
    pub command: String,
    pub url: String,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(default)]
    pub quick_routes: Vec<QuickRoute>,
    #[serde(default)]
    pub quick_actions: Vec<QuickAction>,
}

impl Project {
    pub fn effective_port(&self) -> Option<u16> {
        if let Some(p) = self.port {
            if p > 0 {
                return Some(p);
            }
        }
        extract_port_from_url(&self.url)
    }
}

pub fn extract_port_from_url(raw_url: &str) -> Option<u16> {
    let parsed = url::Url::parse(raw_url).ok()?;
    parsed.port_or_known_default()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum BrowserMode {
    #[default]
    System,
    Chrome,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Settings {
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub theme: ThemeMode,
    #[serde(default)]
    pub browser_mode: BrowserMode,
    #[serde(default)]
    pub custom_browser_path: String,
    #[serde(default)]
    pub auto_open_browser: bool,
    #[serde(default)]
    pub sidebar_collapsed: bool,
    #[serde(default)]
    pub last_project_id: Option<String>,
}

fn default_language() -> String {
    "ru".to_string()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: default_language(),
            theme: ThemeMode::System,
            browser_mode: BrowserMode::System,
            custom_browser_path: String::new(),
            auto_open_browser: false,
            sidebar_collapsed: false,
            last_project_id: None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ProjectStatus {
    #[default]
    Stopped,
    Starting,
    Running,
    Stopping,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogLine {
    pub ts: String,
    pub text: String,
    pub stream: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRuntimeSnapshot {
    pub id: String,
    pub status: ProjectStatus,
    pub pid: Option<u32>,
    pub detected_url: Option<String>,
    pub started_at_ms: Option<i64>,
    pub last_error: Option<String>,
    pub logs: Vec<LogLine>,
    pub thumbnail_data_url: Option<String>,
    pub thumbnail_updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootstrapPayload {
    pub projects: Vec<Project>,
    pub settings: Settings,
    pub runtime: Vec<ProjectRuntimeSnapshot>,
    pub config_dir: String,
    pub platform: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitStatusInfo {
    pub available: bool,
    pub is_repo: bool,
    pub branch: String,
    pub last_commit: String,
    pub changed_files: Vec<String>,
    pub dirty_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortListener {
    pub port: u16,
    pub pid: u32,
    pub process_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QrPayload {
    pub url: String,
    pub lan_ip: String,
    pub svg: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviewBounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_port_from_urls() {
        assert_eq!(extract_port_from_url("http://127.0.0.1:5173/"), Some(5173));
        assert_eq!(
            extract_port_from_url("http://localhost:8000/docs"),
            Some(8000)
        );
        assert_eq!(extract_port_from_url("http://localhost/"), Some(80));
        assert_eq!(extract_port_from_url("not-a-url"), None);
    }
}
