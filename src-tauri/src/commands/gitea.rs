use crate::state::AppState;
use crate::gitea;
use tauri::State;

#[tauri::command]
pub async fn update_gitea_config(
    state: State<'_, AppState>,
    gitea_url: Option<String>,
    gitea_token: Option<String>,
) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.update_gitea_config(
        gitea_url.as_deref(),
        gitea_token.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn test_gitea_connection(
    gitea_url: String,
    gitea_token: String,
) -> Result<gitea::GiteaUser, String> {
    gitea::test_connection(&gitea_url, &gitea_token)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_gitea_stats(
    state: State<'_, AppState>,
    force_refresh: Option<bool>,
) -> Result<gitea::GiteaStats, String> {
    let cache_key = "gitea_stats";
    let force = force_refresh.unwrap_or(false);

    // Try to get from cache first (unless force refresh)
    if !force {
        let db = state.db.lock().unwrap();
        if let Ok(Some(cached_data)) = db.get_cache(cache_key) {
            if let Ok(stats) = serde_json::from_str::<gitea::GiteaStats>(&cached_data) {
                return Ok(stats);
            }
        }
    }

    // Fetch fresh data
    let (gitea_url, gitea_token) = {
        let db = state.db.lock().unwrap();
        let config = db.get_config()
            .map_err(|e| e.to_string())?
            .ok_or("No config found")?;
        
        let url = config.gitea_url.ok_or("Gitea URL not configured")?;
        let token = config.gitea_token.ok_or("Gitea token not configured")?;
        (url, token)
    };
    
    let stats = gitea::fetch_stats(&gitea_url, &gitea_token)
        .await
        .map_err(|e| e.to_string())?;

    // Cache the result for 30 minutes
    {
        let db = state.db.lock().unwrap();
        if let Ok(json) = serde_json::to_string(&stats) {
            let _ = db.set_cache(cache_key, &json, 30);
        }
    }

    Ok(stats)
}

#[tauri::command]
pub async fn get_gitea_user(
    state: State<'_, AppState>,
) -> Result<gitea::GiteaUser, String> {
    let (gitea_url, gitea_token) = {
        let db = state.db.lock().unwrap();
        let config = db.get_config()
            .map_err(|e| e.to_string())?
            .ok_or("No config found")?;
        
        let url = config.gitea_url.ok_or("Gitea URL not configured")?;
        let token = config.gitea_token.ok_or("Gitea token not configured")?;
        (url, token)
    };
    
    gitea::fetch_user(&gitea_url, &gitea_token)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_gitea_repositories(
    state: State<'_, AppState>,
    limit: i64,
) -> Result<Vec<gitea::GiteaRepository>, String> {
    let (gitea_url, gitea_token) = {
        let db = state.db.lock().unwrap();
        let config = db.get_config()
            .map_err(|e| e.to_string())?
            .ok_or("No config found")?;
        
        let url = config.gitea_url.ok_or("Gitea URL not configured")?;
        let token = config.gitea_token.ok_or("Gitea token not configured")?;
        (url, token)
    };
    
    gitea::fetch_repositories(&gitea_url, &gitea_token, limit)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_gitea_heatmap(
    state: State<'_, AppState>,
    username: String,
) -> Result<Vec<gitea::GiteaHeatmapPoint>, String> {
    let (gitea_url, gitea_token) = {
        let db = state.db.lock().unwrap();
        let config = db.get_config()
            .map_err(|e| e.to_string())?
            .ok_or("No config found")?;
        
        let url = config.gitea_url.ok_or("Gitea URL not configured")?;
        let token = config.gitea_token.ok_or("Gitea token not configured")?;
        (url, token)
    };
    
    gitea::fetch_heatmap(&gitea_url, &gitea_token, &username)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_gitea_activities(
    state: State<'_, AppState>,
    username: String,
    limit: i64,
) -> Result<Vec<gitea::GiteaActivity>, String> {
    let (gitea_url, gitea_token) = {
        let db = state.db.lock().unwrap();
        let config = db.get_config()
            .map_err(|e| e.to_string())?
            .ok_or("No config found")?;
        
        let url = config.gitea_url.ok_or("Gitea URL not configured")?;
        let token = config.gitea_token.ok_or("Gitea token not configured")?;
        (url, token)
    };
    
    gitea::fetch_activities(&gitea_url, &gitea_token, &username, limit)
        .await
        .map_err(|e| e.to_string())
}
