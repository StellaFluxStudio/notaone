use crate::{gitea, github, gitlab};
use crate::state::AppState;
use tauri::State;

fn code_host_config(state: &State<'_, AppState>) -> Result<(String, Option<String>, Option<String>, Option<String>, Option<String>, Option<String>), String> {
    let db = state.db.lock().unwrap();
    let config = db.get_config().map_err(|e| e.to_string())?.ok_or("No config found")?;
    Ok((
        config.code_host_provider.unwrap_or_else(|| {
            if config.github_token.as_deref().map(|v| !v.is_empty()).unwrap_or(false) {
                "github".to_string()
            } else if config.gitlab_url.as_deref().map(|v| !v.is_empty()).unwrap_or(false) {
                "gitlab".to_string()
            } else {
                "gitea".to_string()
            }
        }),
        config.gitea_url,
        config.gitea_token,
        config.github_token,
        config.gitlab_url,
        config.gitlab_token,
    ))
}

#[tauri::command]
pub async fn update_gitea_config(
    state: State<'_, AppState>,
    gitea_url: Option<String>,
    gitea_token: Option<String>,
) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.update_gitea_config(gitea_url.as_deref(), gitea_token.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_code_host_config(
    state: State<'_, AppState>,
    provider: String,
    gitea_url: Option<String>,
    gitea_token: Option<String>,
    github_token: Option<String>,
    gitlab_url: Option<String>,
    gitlab_token: Option<String>,
) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.update_code_host_config(
        Some(provider.as_str()),
        gitea_url.as_deref(),
        gitea_token.as_deref(),
        github_token.as_deref(),
        gitlab_url.as_deref(),
        gitlab_token.as_deref(),
    )
    .map_err(|e| e.to_string())?;
    
    // Clear all caches when config changes
    let _ = db.delete_cache("gitea_stats");
    let _ = db.delete_cache("github_stats");
    let _ = db.delete_cache("gitlab_stats");
    
    Ok(())
}

#[tauri::command]
pub async fn test_gitea_connection(gitea_url: String, gitea_token: String) -> Result<gitea::GiteaUser, String> {
    gitea::test_connection(&gitea_url, &gitea_token).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn test_gitlab_connection(gitlab_url: String, gitlab_token: String) -> Result<gitea::GiteaUser, String> {
    gitlab::fetch_user(&gitlab_url, &gitlab_token).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_gitea_stats(state: State<'_, AppState>, force_refresh: Option<bool>) -> Result<gitea::GiteaStats, String> {
    let (provider, gitea_url, gitea_token, github_token, gitlab_url, gitlab_token) = code_host_config(&state)?;
    let cache_key = format!("{}_stats", provider);
    let force = force_refresh.unwrap_or(false);

    if !force {
        let db = state.db.lock().unwrap();
        if let Ok(Some(cached_data)) = db.get_cache(&cache_key) {
            if let Ok(stats) = serde_json::from_str::<gitea::GiteaStats>(&cached_data) {
                return Ok(stats);
            }
        }
    }

    let stats = match provider.as_str() {
        "github" => {
            let token = github_token.ok_or("GitHub token not configured")?;
            github::fetch_stats(&token).await.map_err(|e| e.to_string())?
        }
        "gitlab" => {
            let url = gitlab_url.ok_or("GitLab URL not configured")?;
            let token = gitlab_token.ok_or("GitLab token not configured")?;
            gitlab::fetch_stats(&url, &token).await.map_err(|e| e.to_string())?
        }
        _ => {
            let url = gitea_url.ok_or("Gitea URL not configured")?;
            let token = gitea_token.ok_or("Gitea token not configured")?;
            gitea::fetch_stats(&url, &token).await.map_err(|e| e.to_string())?
        }
    };

    let db = state.db.lock().unwrap();
    if let Ok(json) = serde_json::to_string(&stats) {
        let _ = db.set_cache(&cache_key, &json, 30);
    }

    Ok(stats)
}

#[tauri::command]
pub async fn get_gitea_user(state: State<'_, AppState>) -> Result<gitea::GiteaUser, String> {
    let (provider, gitea_url, gitea_token, github_token, gitlab_url, gitlab_token) = code_host_config(&state)?;
    match provider.as_str() {
        "github" => {
            let token = github_token.ok_or("GitHub token not configured")?;
            github::fetch_user(&token).await.map_err(|e| e.to_string())
        }
        "gitlab" => {
            let url = gitlab_url.ok_or("GitLab URL not configured")?;
            let token = gitlab_token.ok_or("GitLab token not configured")?;
            gitlab::fetch_user(&url, &token).await.map_err(|e| e.to_string())
        }
        _ => {
            let url = gitea_url.ok_or("Gitea URL not configured")?;
            let token = gitea_token.ok_or("Gitea token not configured")?;
            gitea::fetch_user(&url, &token).await.map_err(|e| e.to_string())
        }
    }
}

#[tauri::command]
pub async fn get_gitea_repositories(state: State<'_, AppState>, limit: i64) -> Result<Vec<gitea::GiteaRepository>, String> {
    let (provider, gitea_url, gitea_token, github_token, gitlab_url, gitlab_token) = code_host_config(&state)?;
    match provider.as_str() {
        "github" => {
            let token = github_token.ok_or("GitHub token not configured")?;
            github::fetch_repositories(&token, limit).await.map_err(|e| e.to_string())
        }
        "gitlab" => {
            let url = gitlab_url.ok_or("GitLab URL not configured")?;
            let token = gitlab_token.ok_or("GitLab token not configured")?;
            gitlab::fetch_repositories(&url, &token).await.map_err(|e| e.to_string())
        }
        _ => {
            let url = gitea_url.ok_or("Gitea URL not configured")?;
            let token = gitea_token.ok_or("Gitea token not configured")?;
            gitea::fetch_repositories(&url, &token, limit).await.map_err(|e| e.to_string())
        }
    }
}

#[tauri::command]
pub async fn get_gitea_heatmap(state: State<'_, AppState>, username: String) -> Result<Vec<gitea::GiteaHeatmapPoint>, String> {
    let (provider, gitea_url, gitea_token, github_token, gitlab_url, gitlab_token) = code_host_config(&state)?;
    match provider.as_str() {
        "github" => {
            let token = github_token.ok_or("GitHub token not configured")?;
            let stats = github::fetch_stats(&token).await.map_err(|e| e.to_string())?;
            Ok(stats.heatmap)
        }
        "gitlab" => {
            let url = gitlab_url.ok_or("GitLab URL not configured")?;
            let token = gitlab_token.ok_or("GitLab token not configured")?;
            let stats = gitlab::fetch_stats(&url, &token).await.map_err(|e| e.to_string())?;
            Ok(stats.heatmap)
        }
        _ => {
            let url = gitea_url.ok_or("Gitea URL not configured")?;
            let token = gitea_token.ok_or("Gitea token not configured")?;
            gitea::fetch_heatmap(&url, &token, &username).await.map_err(|e| e.to_string())
        }
    }
}

#[tauri::command]
pub async fn get_gitea_activities(state: State<'_, AppState>, username: String, limit: i64) -> Result<Vec<gitea::GiteaActivity>, String> {
    let (provider, gitea_url, gitea_token, github_token, gitlab_url, gitlab_token) = code_host_config(&state)?;
    match provider.as_str() {
        "github" => {
            let token = github_token.ok_or("GitHub token not configured")?;
            github::fetch_activities(&token, &username, limit).await.map_err(|e| e.to_string())
        }
        "gitlab" => {
            let url = gitlab_url.ok_or("GitLab URL not configured")?;
            let token = gitlab_token.ok_or("GitLab token not configured")?;
            gitlab::fetch_activities(&url, &token, &username).await.map_err(|e| e.to_string())
        }
        _ => {
            let url = gitea_url.ok_or("Gitea URL not configured")?;
            let token = gitea_token.ok_or("Gitea token not configured")?;
            gitea::fetch_activities(&url, &token, &username, limit).await.map_err(|e| e.to_string())
        }
    }
}
