use crate::models::{Project, Settings};
use serde::{de::DeserializeOwned, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ConfigStore {
    root: PathBuf,
}

impl ConfigStore {
    pub fn new_default() -> Self {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        let root = base.join("pfn-hub");
        Self { root }
    }

    #[cfg(test)]
    pub fn with_root(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root_dir(&self) -> &Path {
        &self.root
    }

    pub fn thumbs_dir(&self) -> PathBuf {
        self.root.join("thumbs")
    }

    pub fn projects_path(&self) -> PathBuf {
        self.root.join("projects.json")
    }

    pub fn settings_path(&self) -> PathBuf {
        self.root.join("settings.json")
    }

    pub fn ensure_dirs(&self) -> Result<(), String> {
        fs::create_dir_all(&self.root).map_err(|e| format!("Failed to create config dir: {e}"))?;
        fs::create_dir_all(self.thumbs_dir())
            .map_err(|e| format!("Failed to create thumbs dir: {e}"))?;
        Ok(())
    }

    pub fn load_projects(&self) -> Vec<Project> {
        read_json(&self.projects_path()).unwrap_or_default()
    }

    pub fn save_projects(&self, projects: &[Project]) -> Result<(), String> {
        self.ensure_dirs()?;
        write_json_atomic(&self.projects_path(), projects)
    }

    pub fn load_settings(&self) -> Settings {
        read_json(&self.settings_path()).unwrap_or_default()
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<(), String> {
        self.ensure_dirs()?;
        write_json_atomic(&self.settings_path(), settings)
    }

    pub fn thumb_path(&self, project_id: &str) -> PathBuf {
        let safe: String = project_id
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        self.thumbs_dir().join(format!("{safe}.png"))
    }
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn write_json_atomic<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<(), String> {
    let data = serde_json::to_string_pretty(value)
        .map_err(|e| format!("Failed to serialize JSON: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, data).map_err(|e| format!("Failed to write temp file: {e}"))?;
    if fs::rename(&tmp, path).is_err() {
        // Windows rename can fail if target exists; remove target first then rename.
        if path.exists() {
            let _ = fs::remove_file(path);
        }
        fs::rename(&tmp, path).map_err(|e| format!("Failed to commit config file: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{BrowserMode, ThemeMode};
    use std::collections::BTreeMap;

    #[test]
    fn roundtrip_projects_and_settings() {
        let tmp_dir = std::env::temp_dir().join(format!("pfn_hub_test_{}", uuid::Uuid::new_v4()));
        let store = ConfigStore::with_root(tmp_dir.clone());

        let projects = vec![Project {
            id: "demo-1".into(),
            name: "Demo".into(),
            directory: "/tmp/demo".into(),
            command: "npm run dev".into(),
            url: "http://127.0.0.1:5173".into(),
            port: Some(5173),
            favorite: true,
            env: BTreeMap::new(),
            quick_routes: vec![],
            quick_actions: vec![],
        }];
        store.save_projects(&projects).expect("save projects");
        assert_eq!(store.load_projects(), projects);

        let settings = Settings {
            language: "en".into(),
            theme: ThemeMode::Dark,
            browser_mode: BrowserMode::Custom,
            custom_browser_path: "firefox".into(),
            auto_open_browser: true,
            sidebar_collapsed: true,
            last_project_id: Some("demo-1".into()),
        };
        store.save_settings(&settings).expect("save settings");
        assert_eq!(store.load_settings(), settings);

        let _ = fs::remove_dir_all(tmp_dir);
    }
}
