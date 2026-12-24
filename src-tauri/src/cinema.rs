//! Comandi della pagina di cinema mode.

use tauri::{AppHandle, Emitter};
use tools_cinema_mode::{App, State};

use crate::error::Result;

/// Evento per il frontend: accesa, spenta o schermi cambiati
const CHANGED_EVENT: &str = "cinema-changed";

pub(crate) fn emit_changes(app: &AppHandle) {
    let app = app.clone();
    tools_cinema_mode::on_change(move || {
        let _ = app.emit(CHANGED_EVENT, ());
    });
}

/// Fuori dal thread dei comandi: aspetta il desktop
async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> tools_core::Result<T> + Send + 'static,
) -> Result<T> {
    Ok(tauri::async_runtime::spawn_blocking(f).await??)
}

#[tauri::command]
pub(crate) fn cinema_state() -> State {
    tools_cinema_mode::state()
}

#[tauri::command]
pub(crate) async fn cinema_toggle() -> Result<()> {
    blocking(tools_cinema_mode::toggle).await
}

#[tauri::command]
pub(crate) async fn cinema_set_screen(id: String, dark: bool) -> Result<()> {
    blocking(move || tools_cinema_mode::set_screen(id, dark)).await
}

#[tauri::command]
pub(crate) async fn cinema_apps() -> Result<Vec<App>> {
    blocking(tools_cinema_mode::apps).await
}

#[tauri::command]
pub(crate) async fn cinema_set_app(id: String, allowed: bool) -> Result<()> {
    blocking(move || tools_cinema_mode::set_app(id, allowed)).await
}
