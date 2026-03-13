use tauri::State;
use crate::state::AppState;
use crate::wakapi::{WakapiStats, WakapiAllTime};

#[tauri::command]
pub async fn update_wakapi_config(
    state: State<'_, AppState>,
    wakapi_url: Option<String>,
    wakapi_api_key: Option<String>,
) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.update_wakapi_config(
        wakapi_url.as_deref(),
        wakapi_api_key.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn test_wakapi_connection(
    wakapi_url: String,
    wakapi_api_key: String,
) -> Result<String, String> {
    crate::wakapi::test_connection(&wakapi_url, &wakapi_api_key).await
}

#[tauri::command]
pub async fn get_wakapi_stats(
    state: State<'_, AppState>,
    range: String,
) -> Result<WakapiStats, String> {
    let config = {
        let db = state.db.lock().unwrap();
        db.get_config().map_err(|e| e.to_string())?
            .ok_or("Config not found")?
    };

    let wakapi_url = config.wakapi_url.ok_or("Wakapi URL not configured")?;
    let wakapi_api_key = config.wakapi_api_key.ok_or("Wakapi API key not configured")?;

    crate::wakapi::fetch_stats(&wakapi_url, &wakapi_api_key, &range).await
}

#[tauri::command]
pub async fn get_wakapi_all_time(state: State<'_, AppState>) -> Result<WakapiAllTime, String> {
    let config = {
        let db = state.db.lock().unwrap();
        db.get_config().map_err(|e| e.to_string())?
            .ok_or("Config not found")?
    };

    let wakapi_url = config.wakapi_url.ok_or("Wakapi URL not configured")?;
    let wakapi_api_key = config.wakapi_api_key.ok_or("Wakapi API key not configured")?;

    crate::wakapi::fetch_all_time(&wakapi_url, &wakapi_api_key).await
}
