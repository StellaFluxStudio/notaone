use crate::database::ModelConfig;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub fn create_model_config(
    state: State<'_, AppState>,
    name: String,
    api_type: String,
    base_url: String,
    model: String,
    api_key: String,
) -> Result<ModelConfig, String> {
    let db = state.db.lock().unwrap();
    db.create_model_config(&name, &api_type, &base_url, &model, &api_key)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_model_configs(state: State<'_, AppState>) -> Result<Vec<ModelConfig>, String> {
    let db = state.db.lock().unwrap();
    db.list_model_configs().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_model_config(
    state: State<'_, AppState>,
    id: i64,
    name: String,
    api_type: String,
    base_url: String,
    model: String,
    api_key: String,
) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.update_model_config(id, &name, &api_type, &base_url, &model, &api_key)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_model_config(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.delete_model_config(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_active_model_config(state: State<'_, AppState>, config_id: i64) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.set_active_model_config(config_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_active_model_config(state: State<'_, AppState>) -> Result<Option<ModelConfig>, String> {
    let db = state.db.lock().unwrap();
    db.get_active_model_config().map_err(|e| e.to_string())
}
