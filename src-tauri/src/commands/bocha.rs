use tauri::State;
use crate::state::AppState;

#[tauri::command]
pub async fn update_bocha_config(
    state: State<'_, AppState>,
    bocha_api_key: Option<String>,
) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.update_bocha_config(bocha_api_key.as_deref())
        .map_err(|e| e.to_string())
}
