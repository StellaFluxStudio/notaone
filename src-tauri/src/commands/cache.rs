use tauri::State;
use crate::state::AppState;

#[tauri::command]
pub async fn refresh_cache_on_page_switch(
    state: State<'_, AppState>,
    cache_type: String, // "gitea" or "wakapi"
) -> Result<(), String> {
    // Directly refresh cache without checking
    if cache_type == "gitea" {
        refresh_gitea_cache(&state).await?;
    } else if cache_type == "wakapi" {
        refresh_wakapi_cache(&state).await?;
    } else {
        return Err("Invalid cache type".to_string());
    }

    Ok(())
}

async fn refresh_gitea_cache(state: &AppState) -> Result<(), String> {
    let config = {
        let db = state.db.lock().unwrap();
        db.get_config()
            .map_err(|e| e.to_string())?
            .ok_or("No config found")?
    };

    let stats = match config.code_host_provider.as_deref().unwrap_or("gitea") {
        "github" => {
            let Some(token) = config.github_token else { return Ok(()); };
            crate::github::fetch_stats(&token).await.ok()
        }
        _ => match (config.gitea_url, config.gitea_token) {
            (Some(url), Some(token)) => crate::gitea::fetch_stats(&url, &token).await.ok(),
            _ => None,
        },
    };

    if let Some(stats) = stats {
        let db = state.db.lock().unwrap();
        if let Ok(json) = serde_json::to_string(&stats) {
            let _ = db.set_cache("gitea_stats", &json, 30);
        }
    }

    Ok(())
}

async fn refresh_wakapi_cache(state: &AppState) -> Result<(), String> {
    let (wakapi_url, wakapi_api_key) = {
        let db = state.db.lock().unwrap();
        let config = db.get_config()
            .map_err(|e| e.to_string())?
            .ok_or("No config found")?;
        
        match (config.wakapi_url, config.wakapi_api_key) {
            (Some(url), Some(key)) => (url, key),
            _ => return Ok(()), // Skip if not configured
        }
    };

    // Refresh today's stats
    if let Ok(stats) = crate::wakapi::fetch_stats(&wakapi_url, &wakapi_api_key, "today").await {
        let db = state.db.lock().unwrap();
        if let Ok(json) = serde_json::to_string(&stats) {
            let _ = db.set_cache("wakapi_stats_today", &json, 30);
        }
    }

    // Refresh all-time stats
    if let Ok(all_time) = crate::wakapi::fetch_all_time(&wakapi_url, &wakapi_api_key).await {
        let db = state.db.lock().unwrap();
        if let Ok(json) = serde_json::to_string(&all_time) {
            let _ = db.set_cache("wakapi_all_time", &json, 30);
        }
    }

    Ok(())
}
