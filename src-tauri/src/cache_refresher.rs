use std::sync::Arc;
use std::time::Duration;
use tokio::time::interval;
use crate::state::AppState;
use crate::{gitea, wakapi};

pub async fn start_cache_refresher(state: Arc<AppState>) {
    tokio::spawn(async move {
        let mut ticker = interval(Duration::from_secs(30 * 60)); // 30 minutes

        loop {
            ticker.tick().await;
            eprintln!("[CacheRefresher] Starting background refresh...");

            // Refresh Gitea stats
            if let Err(e) = refresh_gitea_cache(&state).await {
                eprintln!("[CacheRefresher] Failed to refresh Gitea cache: {}", e);
            }

            // Refresh Wakapi stats
            if let Err(e) = refresh_wakapi_cache(&state).await {
                eprintln!("[CacheRefresher] Failed to refresh Wakapi cache: {}", e);
            }

            // Clean up expired cache
            {
                let db = state.db.lock().unwrap();
                if let Err(e) = db.clear_expired_cache() {
                    eprintln!("[CacheRefresher] Failed to clear expired cache: {}", e);
                }
            }

            eprintln!("[CacheRefresher] Background refresh completed");
        }
    });
}

async fn refresh_gitea_cache(state: &AppState) -> Result<(), String> {
    let (gitea_url, gitea_token) = {
        let db = state.db.lock().unwrap();
        let config = db.get_config()
            .map_err(|e| e.to_string())?
            .ok_or("No config found")?;
        
        match (config.gitea_url, config.gitea_token) {
            (Some(url), Some(token)) => (url, token),
            _ => return Ok(()), // Skip if not configured
        }
    };

    // Fetch and cache stats
    if let Ok(stats) = gitea::fetch_stats(&gitea_url, &gitea_token).await {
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

    // Fetch and cache today's stats
    if let Ok(stats) = wakapi::fetch_stats(&wakapi_url, &wakapi_api_key, "today").await {
        let db = state.db.lock().unwrap();
        if let Ok(json) = serde_json::to_string(&stats) {
            let _ = db.set_cache("wakapi_stats_today", &json, 30);
        }
    }

    // Fetch and cache all-time stats
    if let Ok(all_time) = wakapi::fetch_all_time(&wakapi_url, &wakapi_api_key).await {
        let db = state.db.lock().unwrap();
        if let Ok(json) = serde_json::to_string(&all_time) {
            let _ = db.set_cache("wakapi_all_time", &json, 30);
        }
    }

    Ok(())
}
