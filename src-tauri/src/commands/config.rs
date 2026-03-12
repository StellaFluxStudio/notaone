use tauri::State;
use crate::state::AppState;
use crate::database::AppConfig;

#[tauri::command]
pub async fn save_config(
    state: State<'_, AppState>,
    base_url: String,
    model: String,
    api_key: String,
) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.save_config(&base_url, &model, &api_key)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_config(state: State<'_, AppState>) -> Result<Option<AppConfig>, String> {
    let db = state.db.lock().unwrap();
    db.get_config().map_err(|e| e.to_string())
}
