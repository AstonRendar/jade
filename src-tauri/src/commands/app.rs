use tauri::{AppHandle, Manager, Webview};

use crate::errors::ErrorView;
use crate::platform::{capabilities, CapabilitiesView};

#[tauri::command]
pub fn app_capabilities(app: AppHandle) -> Result<CapabilitiesView, ErrorView> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| ErrorView::unexpected(error.to_string()))?;
    Ok(capabilities(cfg!(mobile), &data_dir))
}

#[cfg(desktop)]
#[tauri::command]
pub fn app_print(webview: Webview) -> Result<(), ErrorView> {
    webview
        .print()
        .map_err(|error| ErrorView::unexpected(error.to_string()))
}

#[cfg(mobile)]
#[tauri::command]
pub fn app_print(_webview: Webview) -> Result<(), ErrorView> {
    Err(ErrorView::unexpected(
        "printing is not available".to_string(),
    ))
}
