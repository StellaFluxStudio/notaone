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
    force_refresh: Option<bool>,
) -> Result<WakapiStats, String> {
    let cache_key = format!("wakapi_stats_{}", range);
    let force = force_refresh.unwrap_or(false);

    // Try to get from cache first (unless force refresh)
    if !force {
        let db = state.db.lock().unwrap();
        if let Ok(Some(cached_data)) = db.get_cache(&cache_key) {
            if let Ok(stats) = serde_json::from_str::<WakapiStats>(&cached_data) {
                return Ok(stats);
            }
        }
    }

    // Fetch fresh data
    let config = {
        let db = state.db.lock().unwrap();
        db.get_config().map_err(|e| e.to_string())?
            .ok_or("Config not found")?
    };

    let wakapi_url = config.wakapi_url.ok_or("Wakapi URL not configured")?;
    let wakapi_api_key = config.wakapi_api_key.ok_or("Wakapi API key not configured")?;

    let stats = crate::wakapi::fetch_stats(&wakapi_url, &wakapi_api_key, &range).await?;

    // Cache the result for 30 minutes
    {
        let db = state.db.lock().unwrap();
        if let Ok(json) = serde_json::to_string(&stats) {
            let _ = db.set_cache(&cache_key, &json, 30);
        }
    }

    Ok(stats)
}

#[tauri::command]
pub async fn get_wakapi_all_time(
    state: State<'_, AppState>,
    force_refresh: Option<bool>,
) -> Result<WakapiAllTime, String> {
    let cache_key = "wakapi_all_time";
    let force = force_refresh.unwrap_or(false);

    // Try to get from cache first (unless force refresh)
    if !force {
        let db = state.db.lock().unwrap();
        if let Ok(Some(cached_data)) = db.get_cache(cache_key) {
            if let Ok(all_time) = serde_json::from_str::<WakapiAllTime>(&cached_data) {
                return Ok(all_time);
            }
        }
    }

    // Fetch fresh data
    let config = {
        let db = state.db.lock().unwrap();
        db.get_config().map_err(|e| e.to_string())?
            .ok_or("Config not found")?
    };

    let wakapi_url = config.wakapi_url.ok_or("Wakapi URL not configured")?;
    let wakapi_api_key = config.wakapi_api_key.ok_or("Wakapi API key not configured")?;

    let all_time = crate::wakapi::fetch_all_time(&wakapi_url, &wakapi_api_key).await?;

    // Cache the result for 30 minutes
    {
        let db = state.db.lock().unwrap();
        if let Ok(json) = serde_json::to_string(&all_time) {
            let _ = db.set_cache(cache_key, &json, 30);
        }
    }

    Ok(all_time)
}
