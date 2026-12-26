mod config;
mod git;
mod models;
mod platform;
mod ports;
mod preview;
mod process;
mod qr;
mod thumbnails;

use crate::config::ConfigStore;
use crate::models::{
    BootstrapPayload, GitStatusInfo, PortListener, PreviewBounds, Project, QrPayload, Settings,
};
use crate::preview::PreviewController;
use crate::process::{ProcessManager, ProjectThumbnailEvent};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};

pub struct AppState {
    pub store: ConfigStore,
    pub projects: Mutex<Vec<Project>>,
    pub settings: Mutex<Settings>,
    pub processes: ProcessManager,
    pub preview: PreviewController,
}

#[tauri::command]
async fn bootstrap(state: State<'_, AppState>) -> Result<BootstrapPayload, String> {
    let projects = state
        .projects
        .lock()
        .map_err(|_| "Projects lock poisoned")?
        .clone();
    let settings = state
        .settings
        .lock()
        .map_err(|_| "Settings lock poisoned")?
        .clone();
    let runtime = state.processes.snapshots(&projects).await;
    Ok(BootstrapPayload {
        projects,
        settings,
        runtime,
        config_dir: state.store.root_dir().to_string_lossy().to_string(),
        platform: platform::platform_name().to_string(),
    })
}

#[tauri::command]
async fn save_project(
    state: State<'_, AppState>,
    mut project: Project,
) -> Result<Vec<Project>, String> {
    if project.name.trim().is_empty() {
        return Err("Project name cannot be empty".to_string());
    }
    if project.id.trim().is_empty() {
        project.id = uuid::Uuid::new_v4().to_string();
    }
    let mut list = state
        .projects
        .lock()
        .map_err(|_| "Projects lock poisoned")?;
    if let Some(pos) = list.iter().position(|p| p.id == project.id) {
        list[pos] = project;
    } else {
        list.push(project);
    }
    state.store.save_projects(&list)?;
    Ok(list.clone())
}

#[tauri::command]
async fn delete_project(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<Project>, String> {
    let _ = state.processes.stop_project(&app, &id).await;
    let mut list = state
        .projects
        .lock()
        .map_err(|_| "Projects lock poisoned")?;
    list.retain(|p| p.id != id);
    state.store.save_projects(&list)?;
    let _ = std::fs::remove_file(state.store.thumb_path(&id));
    Ok(list.clone())
}

#[tauri::command]
async fn save_settings(state: State<'_, AppState>, settings: Settings) -> Result<Settings, String> {
    let mut guard = state
        .settings
        .lock()
        .map_err(|_| "Settings lock poisoned")?;
    *guard = settings.clone();
    state.store.save_settings(&guard)?;
    Ok(settings)
}

#[tauri::command]
async fn start_project(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), String> {
    let project = {
        let list = state
            .projects
            .lock()
            .map_err(|_| "Projects lock poisoned")?;
        list.iter()
            .find(|p| p.id == id)
            .cloned()
            .ok_or_else(|| format!("Project '{id}' not found"))?
    };
    let settings = state
        .settings
        .lock()
        .map_err(|_| "Settings lock poisoned")?
        .clone();
    state.processes.start_project(app, project, settings).await
}

#[tauri::command]
async fn stop_project(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), String> {
    state.processes.stop_project(&app, &id).await
}

#[tauri::command]
async fn restart_project(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), String> {
    let project = {
        let list = state
            .projects
            .lock()
            .map_err(|_| "Projects lock poisoned")?;
        list.iter()
            .find(|p| p.id == id)
            .cloned()
            .ok_or_else(|| format!("Project '{id}' not found"))?
    };
    let settings = state
        .settings
        .lock()
        .map_err(|_| "Settings lock poisoned")?
        .clone();
    state
        .processes
        .restart_project(app, project, settings)
        .await
}

#[tauri::command]
async fn stop_all_projects(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    state.processes.stop_all(&app).await;
    Ok(())
}

#[tauri::command]
async fn clear_project_logs(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.processes.clear_logs(&id).await;
    Ok(())
}

#[tauri::command]
async fn run_quick_action(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    label: String,
    command: String,
) -> Result<(), String> {
    let project = {
        let list = state
            .projects
            .lock()
            .map_err(|_| "Projects lock poisoned")?;
        list.iter()
            .find(|p| p.id == project_id)
            .cloned()
            .ok_or_else(|| format!("Project '{project_id}' not found"))?
    };
    state
        .processes
        .run_quick_action(app, project, label, command)
        .await
}

#[tauri::command]
async fn refresh_thumbnail(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    url: String,
) -> Result<Option<String>, String> {
    if let Some(thumb) = thumbnails::capture_thumbnail(&state.store, &id, &url).await {
        let data_url = thumb.data_url.clone();
        let _ = app.emit(
            "project-thumbnail",
            ProjectThumbnailEvent {
                id,
                thumbnail_data_url: thumb.data_url,
                thumbnail_updated_at: thumb.updated_at,
            },
        );
        return Ok(Some(data_url));
    }
    Ok(None)
}

#[tauri::command]
async fn open_browser(
    app: AppHandle,
    state: State<'_, AppState>,
    url: String,
) -> Result<(), String> {
    let settings = state
        .settings
        .lock()
        .map_err(|_| "Settings lock poisoned")?
        .clone();
    platform::open_url(
        &app,
        &url,
        &settings.browser_mode,
        &settings.custom_browser_path,
    )
}

#[tauri::command]
async fn open_folder(app: AppHandle, dir: String) -> Result<(), String> {
    platform::open_folder(&app, &dir)
}

#[tauri::command]
async fn open_terminal(dir: String) -> Result<(), String> {
    platform::open_terminal(&dir)
}

#[tauri::command]
async fn open_editor(dir: String) -> Result<(), String> {
    platform::open_editor(&dir)
}

#[tauri::command]
async fn get_git_status(dir: String) -> Result<GitStatusInfo, String> {
    Ok(git::get_git_status(&dir).await)
}

#[tauri::command]
async fn inspect_port(port: u16) -> Result<Vec<PortListener>, String> {
    ports::inspect_port(port).await
}

#[tauri::command]
async fn free_port(port: u16) -> Result<Vec<u32>, String> {
    ports::free_port(port).await
}

#[tauri::command]
async fn get_lan_qr(url: String, port: Option<u16>) -> Result<QrPayload, String> {
    qr::build_lan_qr(&url, port)
}

#[tauri::command]
async fn preview_sync(
    app: AppHandle,
    state: State<'_, AppState>,
    url: Option<String>,
    bounds: Option<PreviewBounds>,
    visible: bool,
    gen_id: u64,
) -> Result<(), String> {
    state
        .preview
        .sync(&app, url.as_deref(), bounds.as_ref(), visible, gen_id)
}

#[tauri::command]
async fn preview_reload(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    state.preview.reload(&app)
}

#[tauri::command]
async fn preview_hide(
    app: AppHandle,
    state: State<'_, AppState>,
    gen_id: u64,
) -> Result<(), String> {
    state.preview.hide(&app, gen_id);
    Ok(())
}

#[tauri::command]
async fn preview_destroy(
    app: AppHandle,
    state: State<'_, AppState>,
    gen_id: u64,
) -> Result<(), String> {
    state.preview.destroy(&app, gen_id);
    Ok(())
}

#[tauri::command]
async fn set_window_fullscreen(app: AppHandle, fullscreen: bool) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("main") {
        win.set_fullscreen(fullscreen)
            .map_err(|e| format!("Failed to toggle fullscreen: {e}"))?;
    } else if let Some(win) = app.get_window("main") {
        win.set_fullscreen(fullscreen)
            .map_err(|e| format!("Failed to toggle fullscreen: {e}"))?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let store = ConfigStore::new_default();
    let _ = store.ensure_dirs();
    let projects = store.load_projects();
    let settings = store.load_settings();
    let processes = ProcessManager::new(store.clone());

    let app_state = AppState {
        store,
        projects: Mutex::new(projects),
        settings: Mutex::new(settings),
        processes,
        preview: PreviewController::default(),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.unminimize();
                let _ = win.set_focus();
            }
        }))
        .manage(app_state)
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let tauri::WindowEvent::CloseRequested { .. } = event {
                    let app = window.app_handle().clone();
                    let state = app.state::<AppState>();
                    state.preview.destroy(&app, u64::MAX);
                    let procs = state.processes.clone();
                    tauri::async_runtime::block_on(async move {
                        procs.stop_all(&app).await;
                    });
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            bootstrap,
            save_project,
            delete_project,
            save_settings,
            start_project,
            stop_project,
            restart_project,
            stop_all_projects,
            clear_project_logs,
            run_quick_action,
            refresh_thumbnail,
            open_browser,
            open_folder,
            open_terminal,
            open_editor,
            get_git_status,
            inspect_port,
            free_port,
            get_lan_qr,
            preview_sync,
            preview_reload,
            preview_hide,
            preview_destroy,
            set_window_fullscreen,
        ])
        .run(tauri::generate_context!())
        .expect("error while running PFN Hub");
}
