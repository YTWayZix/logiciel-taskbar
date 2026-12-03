//! Fenêtre popup : une seule, créée cachée au démarrage, repositionnée à chaque ouverture.
//!
//! Déroulé d'une ouverture : `open` mémorise le groupe, dimensionne et place la fenêtre,
//! émet `popup:show` ; l'interface affiche le groupe puis appelle `popup_ready`, qui rend
//! la fenêtre visible. Montrer la fenêtre avant ce signal ferait voir l'ancien groupe.

use std::time::{Duration, Instant};

use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

use crate::layout::{self, Point, Rect, Size};
use crate::state::AppState;

pub const LABEL: &str = "popup";
pub const SHOW_EVENT: &str = "popup:show";
/// Un second clic sur le bouton épinglé arrive juste après la perte de focus qu'il cause.
const TOGGLE_WINDOW: Duration = Duration::from_millis(350);

pub fn create(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    if let Some(w) = app.get_webview_window(LABEL) {
        return Ok(w);
    }
    let window =
        WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html?view=popup".into()))
            .title("Tiroir")
            .inner_size(layout::EMPTY_W, layout::EMPTY_H)
            .decorations(false)
            .transparent(true)
            .shadow(true)
            .resizable(false)
            .maximizable(false)
            .minimizable(false)
            .skip_taskbar(true)
            .always_on_top(true)
            .visible(false)
            .focused(false)
            .build()?;
    let applied = apply_vibrancy(&window);
    *app.state::<AppState>().vibrancy.lock().unwrap() = applied;
    Ok(window)
}

#[cfg(windows)]
fn apply_vibrancy(window: &WebviewWindow) -> bool {
    window_vibrancy::apply_mica(window, None).is_ok()
        || window_vibrancy::apply_acrylic(window, Some((32, 32, 32, 160))).is_ok()
}

#[cfg(not(windows))]
fn apply_vibrancy(_window: &WebviewWindow) -> bool {
    false
}

pub fn open(app: &AppHandle, group_id: &str) -> Result<(), String> {
    let state = app.state::<AppState>();
    let group = state
        .snapshot()
        .group(group_id)
        .cloned()
        .ok_or("Ce groupe n'existe plus.")?;
    let window = create(app).map_err(|e| e.to_string())?;

    {
        let mut popup = state.popup.lock().unwrap();
        if let Some((id, at)) = &popup.hidden_at
            && id == group_id
            && at.elapsed() < TOGGLE_WINDOW
        {
            popup.hidden_at = None;
            return Ok(());
        }
        popup.group_id = Some(group_id.to_string());
    }

    let size = layout::popup_size(&group);
    let cursor = app.cursor_position().map_err(|e| e.to_string())?;
    let monitor = app
        .monitor_from_point(cursor.x, cursor.y)
        .ok()
        .flatten()
        .or_else(|| app.primary_monitor().ok().flatten());
    if let Some(m) = monitor {
        let scale = m.scale_factor();
        let mon = Rect {
            x: m.position().x as f64,
            y: m.position().y as f64,
            w: m.size().width as f64,
            h: m.size().height as f64,
        };
        let wa = m.work_area();
        let work = Rect {
            x: wa.position.x as f64,
            y: wa.position.y as f64,
            w: wa.size.width as f64,
            h: wa.size.height as f64,
        };
        let physical = Size {
            w: size.w * scale,
            h: size.h * scale,
        };
        let pos = layout::popup_position(
            mon,
            work,
            Point {
                x: cursor.x,
                y: cursor.y,
            },
            physical,
            scale,
        );
        let _ = window.set_size(LogicalSize::new(size.w, size.h));
        let _ = window.set_position(PhysicalPosition::new(
            pos.x.round() as i32,
            pos.y.round() as i32,
        ));
    } else {
        let _ = window.set_size(LogicalSize::new(size.w, size.h));
        let _ = window.center();
    }
    window.emit(SHOW_EVENT, group_id).map_err(|e| e.to_string())
}

/// L'interface a dessiné le groupe : on montre la fenêtre.
pub fn ready(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

pub fn hide(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.hide();
    }
}

/// Perte de focus : on masque, et on retient l'instant pour reconnaître un second clic.
pub fn on_blur(app: &AppHandle) {
    let Some(w) = app.get_webview_window(LABEL) else {
        return;
    };
    if !w.is_visible().unwrap_or(false) {
        return;
    }
    let _ = w.hide();
    let state = app.state::<AppState>();
    let mut popup = state.popup.lock().unwrap();
    popup.hidden_at = popup.group_id.clone().map(|id| (id, Instant::now()));
}
