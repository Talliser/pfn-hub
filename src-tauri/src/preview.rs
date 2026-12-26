use crate::models::PreviewBounds;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, Rect, WebviewBuilder, WebviewUrl};

const PREVIEW_LABEL: &str = "preview_frame";

#[derive(Default)]
pub struct PreviewController {
    last_url: Mutex<Option<String>>,
    generation: AtomicU64,
}

impl PreviewController {
    pub fn sync(
        &self,
        app: &AppHandle,
        raw_url: Option<&str>,
        bounds: Option<&PreviewBounds>,
        visible: bool,
        gen_id: u64,
    ) -> Result<(), String> {
        let current = self.generation.load(Ordering::SeqCst);
        if gen_id < current {
            return Ok(());
        }
        self.generation.store(gen_id, Ordering::SeqCst);

        if !visible {
            self.hide_inner(app);
            return Ok(());
        }

        let Some(bounds) = bounds else {
            self.hide_inner(app);
            return Ok(());
        };
        if bounds.width < 32.0 || bounds.height < 32.0 {
            self.hide_inner(app);
            return Ok(());
        }

        let Some(raw_url) = raw_url.map(str::trim).filter(|s| !s.is_empty()) else {
            self.hide_inner(app);
            return Ok(());
        };

        let parsed = url::Url::parse(raw_url)
            .map_err(|e| format!("Invalid preview URL '{raw_url}': {e}"))?;
        if !matches!(parsed.scheme(), "http" | "https") {
            return Err("Preview only supports http:// and https:// URLs".to_string());
        }

        if let Some(existing) = app.get_webview(PREVIEW_LABEL) {
            let need_nav = {
                let mut guard = self.last_url.lock().map_err(|_| "Lock poisoned")?;
                let changed = guard.as_deref() != Some(raw_url);
                if changed {
                    *guard = Some(raw_url.to_string());
                }
                changed
            };

            if need_nav {
                existing
                    .navigate(parsed)
                    .map_err(|e| format!("Failed to navigate preview webview: {e}"))?;
            }
            existing
                .set_bounds(Rect {
                    position: LogicalPosition::new(bounds.x, bounds.y).into(),
                    size: LogicalSize::new(bounds.width, bounds.height).into(),
                })
                .map_err(|e| format!("Failed to position preview webview: {e}"))?;
            existing
                .show()
                .map_err(|e| format!("Failed to show preview webview: {e}"))?;
            return Ok(());
        }

        let main_win = app
            .get_window("main")
            .ok_or_else(|| "Main window not found".to_string())?;
        let builder = WebviewBuilder::new(PREVIEW_LABEL, WebviewUrl::External(parsed));
        main_win
            .add_child(
                builder,
                LogicalPosition::new(bounds.x, bounds.y),
                LogicalSize::new(bounds.width, bounds.height),
            )
            .map_err(|e| format!("Failed to create native child preview webview: {e}"))?;

        if let Ok(mut guard) = self.last_url.lock() {
            *guard = Some(raw_url.to_string());
        }
        Ok(())
    }

    pub fn reload(&self, app: &AppHandle) -> Result<(), String> {
        if let Some(wv) = app.get_webview(PREVIEW_LABEL) {
            wv.eval("window.location.reload()")
                .map_err(|e| format!("Failed to reload preview webview: {e}"))?;
        }
        Ok(())
    }

    pub fn hide(&self, app: &AppHandle, gen_id: u64) {
        self.generation.fetch_max(gen_id, Ordering::SeqCst);
        self.hide_inner(app);
    }

    fn hide_inner(&self, app: &AppHandle) {
        if let Some(wv) = app.get_webview(PREVIEW_LABEL) {
            let _ = wv.hide();
        }
    }

    pub fn destroy(&self, app: &AppHandle, gen_id: u64) {
        self.generation.fetch_max(gen_id, Ordering::SeqCst);
        if let Some(wv) = app.get_webview(PREVIEW_LABEL) {
            let _ = wv.close();
        }
        if let Ok(mut guard) = self.last_url.lock() {
            *guard = None;
        }
    }
}
