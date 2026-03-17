use std::sync::Arc;
use std::time::Duration;
use tokio::time::interval;
use crate::state::AppState;
use crate::wakapi;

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
    let config = {
        let db = state.db.lock().unwrap();
        db.get_config()
            .map_err(|e| e.to_string())?
            .ok_or("No config found")?
    };

    let provider = config.code_host_provider.as_deref().unwrap_or("gitea");
    let cache_key = format!("{}_stats", provider);

    let stats = match provider {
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
            let _ = db.set_cache(&cache_key, &json, 30);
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
