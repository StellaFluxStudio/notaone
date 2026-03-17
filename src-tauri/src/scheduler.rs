use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_cron_scheduler::{Job, JobScheduler};
use uuid::Uuid;
use tauri::State;

pub struct SchedulerManager {
    scheduler: Arc<Mutex<JobScheduler>>,
}

impl SchedulerManager {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let scheduler = JobScheduler::new().await?;
        Ok(Self {
            scheduler: Arc::new(Mutex::new(scheduler)),
        })
    }

    pub async fn start(&self) -> Result<(), Box<dyn std::error::Error>> {
        let scheduler = self.scheduler.lock().await;
        scheduler.start().await?;
        Ok(())
    }

    pub async fn shutdown(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut scheduler = self.scheduler.lock().await;
        scheduler.shutdown().await?;
        Ok(())
    }

    /// Register a task from database
    pub async fn register_task(
        &self,
        task_id: String,
        cron_expression: String,
        app_state: State<'_, crate::state::AppState>,
    ) -> Result<Uuid, Box<dyn std::error::Error>> {
        let scheduler = self.scheduler.lock().await;
        
        // Get task details from database
        let task = {
            let db = app_state.db.lock().unwrap();
            db.get_scheduled_task(&task_id)?
                .ok_or("Task not found")?
        };

        let task_type = task.task_type.clone();
        let task_id_clone = task_id.clone();

        let job = Job::new_async(cron_expression.as_str(), move |_uuid, _l| {
            let task_id = task_id_clone.clone();
            let task_type = task_type.clone();
            
            Box::pin(async move {
                // Note: In real implementation, we'd need to pass app_state here
                // For now, this is a placeholder
                eprintln!("Task {} of type {} would execute here", task_id, task_type);
            })
        })?;

        let job_id = scheduler.add(job).await?;
        Ok(job_id)
    }

    /// Remove a task by UUID
    pub async fn remove_task(&self, job_id: Uuid) -> Result<(), Box<dyn std::error::Error>> {
        let scheduler = self.scheduler.lock().await;
        scheduler.remove(&job_id).await?;
        Ok(())
    }
}

/// Execute auto_title_sessions task
pub async fn execute_auto_title_sessions(app_state: &crate::state::AppState) -> Result<String, String> {
    // Get all sessions
    let sessions = {
        let db = app_state.db.lock().unwrap();
        db.list_sessions().map_err(|e| e.to_string())?
    };

    let mut titled_count = 0;
    let mut skipped_count = 0;
    let mut failed_count = 0;
    let total_sessions = sessions.len();

    eprintln!("[AutoTitle] Found {} total sessions", total_sessions);

    for session in sessions {
        eprintln!("[AutoTitle] Checking session '{}' (id: {})", session.title, session.id);
        
        // Skip if already has a meaningful title (not "New Chat" or similar)
        if !session.title.starts_with("New Chat") && !session.title.starts_with("Session") {
            eprintln!("[AutoTitle] ✓ Skipping '{}' - already has meaningful title", session.title);
            skipped_count += 1;
            continue;
        }

        // Get messages for this session
        let messages = {
            let db = app_state.db.lock().unwrap();
            db.get_messages(&session.id).map_err(|e| e.to_string())?
        };

        if messages.is_empty() {
            eprintln!("[AutoTitle] ✗ Skipping '{}' - no messages", session.title);
            skipped_count += 1;
            continue;
        }

        eprintln!("[AutoTitle] → Generating title for '{}' ({} messages)...", session.title, messages.len());

        // Generate title using INDEPENDENT AI agent (not the main chat agent)
        match generate_session_title_with_independent_agent(&app_state, &messages).await {
            Ok(new_title) => {
                let db = app_state.db.lock().unwrap();
                if let Err(e) = db.update_session_title(&session.id, &new_title) {
                    eprintln!("[AutoTitle] ✗ Failed to update session title: {}", e);
                    failed_count += 1;
                } else {
                    eprintln!("[AutoTitle] ✓ Successfully renamed '{}' → '{}'", session.title, new_title);
                    titled_count += 1;
                }
            }
            Err(e) => {
                eprintln!("[AutoTitle] ✗ Failed to generate title for session {}: {}", session.id, e);
                failed_count += 1;
            }
        }
    }

    let summary = format!(
        "Processed {} sessions: {} titled, {} skipped, {} failed",
        total_sessions, titled_count, skipped_count, failed_count
    );
    eprintln!("[AutoTitle] {}", summary);
    Ok(summary)
}

/// Generate a session title using a COMPLETELY INDEPENDENT AI agent
/// This creates a fresh, isolated API call that doesn't interfere with the main chat
async fn generate_session_title_with_independent_agent(
    app_state: &crate::state::AppState,
    messages: &[crate::database::ChatMessage],
) -> Result<String, String> {
    // Get active model config (prefer active model config, fall back to legacy config)
    let (base_url, model, api_key) = {
        let db = app_state.db.lock().unwrap();
        if let Ok(Some(mc)) = db.get_active_model_config() {
            (mc.base_url, mc.model, mc.api_key)
        } else if let Ok(Some(cfg)) = db.get_config() {
            if !cfg.base_url.is_empty() && !cfg.model.is_empty() {
                (cfg.base_url, cfg.model, cfg.api_key)
            } else {
                return Err("No model configured. Please set an active model in Settings.".to_string());
            }
        } else {
            return Err("No model config found. Please configure a model in Settings.".to_string());
        }
    };

    // Build a summary of the conversation (first 10 messages)
    let mut conversation_summary = String::new();
    for msg in messages.iter().take(10) {
        if msg.role == "user" || msg.role == "assistant" {
            // Safe truncation: use chars() not byte slices to avoid UTF-8 boundary panic
            let content: String = msg.content.chars().take(150).collect();
            let content = if msg.content.chars().count() > 150 {
                format!("{}...", content)
            } else {
                content
            };
            conversation_summary.push_str(&format!("{}: {}\n", msg.role, content));
        }
    }

    // Create a COMPLETELY INDEPENDENT API call
    // This is a fresh HTTP request with its own context, not using any existing session
    let client = reqwest::Client::new();
    let request_body = serde_json::json!({
        "model": model,
        "messages": [
            {
                "role": "system",
                "content": "You are a helpful assistant that generates concise, descriptive titles for chat conversations. \
                           Generate a title in 3-6 words that captures the main topic. \
                           Respond with ONLY the title text, no quotes, no extra formatting, no explanation."
            },
            {
                "role": "user",
                "content": format!("Based on this conversation, generate a short title (3-6 words):\n\n{}", conversation_summary)
            }
        ],
        "stream": false,
        "max_tokens": 20,
        "temperature": 0.7
    });

    let response = client
        .post(format!("{}/chat/completions", base_url.trim_end_matches('/')))
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&request_body)
        .send()
        .await
        .map_err(|e| format!("Network error: {}", e))?;

    if !response.status().is_success() {
        let status = response.status();
        let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
        return Err(format!("API error ({}): {}", status, error_text));
    }

    let response_json: serde_json::Value = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    let title = response_json["choices"][0]["message"]["content"]
        .as_str()
        .ok_or("No content in response")?
        .trim()
        .trim_matches('"')
        .trim_matches('\'')
        .to_string();

    // Validate title length
    if title.is_empty() {
        return Err("Generated title is empty".to_string());
    }

    // Truncate if too long
    let final_title = if title.len() > 60 {
        format!("{}...", &title[..57])
    } else {
        title
    };

    Ok(final_title)
}

/// Synchronous version for manual trigger
pub fn execute_auto_title_sessions_sync(app_state: &crate::state::AppState) -> Result<String, String> {
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(execute_auto_title_sessions(app_state))
    })
}

/// Execute cache refresh task
pub async fn execute_cache_refresh(app_state: &crate::state::AppState) -> Result<String, String> {
    eprintln!("[CacheRefresh] Starting cache refresh task...");
    
    let mut refreshed = Vec::new();
    let mut failed = Vec::new();

    // Refresh Gitea cache
    match refresh_gitea_cache(app_state).await {
        Ok(_) => {
            eprintln!("[CacheRefresh] ✓ Gitea cache refreshed");
            refreshed.push("Gitea");
        }
        Err(e) => {
            eprintln!("[CacheRefresh] ✗ Gitea refresh failed: {}", e);
            failed.push(format!("Gitea: {}", e));
        }
    }

    // Refresh Wakapi cache
    match refresh_wakapi_cache(app_state).await {
        Ok(_) => {
            eprintln!("[CacheRefresh] ✓ Wakapi cache refreshed");
            refreshed.push("Wakapi");
        }
        Err(e) => {
            eprintln!("[CacheRefresh] ✗ Wakapi refresh failed: {}", e);
            failed.push(format!("Wakapi: {}", e));
        }
    }

    // Clean up expired cache
    {
        let db = app_state.db.lock().unwrap();
        if let Err(e) = db.clear_expired_cache() {
            eprintln!("[CacheRefresh] ✗ Failed to clear expired cache: {}", e);
        } else {
            eprintln!("[CacheRefresh] ✓ Expired cache cleared");
        }
    }

    let summary = if failed.is_empty() {
        format!("Successfully refreshed: {}", refreshed.join(", "))
    } else {
        format!("Refreshed: {}. Failed: {}", refreshed.join(", "), failed.join("; "))
    };

    eprintln!("[CacheRefresh] Task completed: {}", summary);
    Ok(summary)
}

async fn refresh_gitea_cache(app_state: &crate::state::AppState) -> Result<(), String> {
    let config = {
        let db = app_state.db.lock().unwrap();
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
        let db = app_state.db.lock().unwrap();
        if let Ok(json) = serde_json::to_string(&stats) {
            let provider = match config.code_host_provider.as_deref().unwrap_or("gitea") {
                "github" => "github",
                _ => "gitea",
            };
            let _ = db.set_cache(&format!("{}_stats", provider), &json, 30);
        }
    }

    Ok(())
}

async fn refresh_wakapi_cache(app_state: &crate::state::AppState) -> Result<(), String> {
    let (wakapi_url, wakapi_api_key) = {
        let db = app_state.db.lock().unwrap();
        let config = db.get_config()
            .map_err(|e| e.to_string())?
            .ok_or("No config found")?;
        
        match (config.wakapi_url, config.wakapi_api_key) {
            (Some(url), Some(key)) => (url, key),
            _ => return Ok(()), // Skip if not configured
        }
    };

    // Fetch and cache today's stats
    if let Ok(stats) = crate::wakapi::fetch_stats(&wakapi_url, &wakapi_api_key, "today").await {
        let db = app_state.db.lock().unwrap();
        if let Ok(json) = serde_json::to_string(&stats) {
            let _ = db.set_cache("wakapi_stats_today", &json, 30);
        }
    }

    // Fetch and cache all-time stats
    if let Ok(all_time) = crate::wakapi::fetch_all_time(&wakapi_url, &wakapi_api_key).await {
        let db = app_state.db.lock().unwrap();
        if let Ok(json) = serde_json::to_string(&all_time) {
            let _ = db.set_cache("wakapi_all_time", &json, 30);
        }
    }

    Ok(())
}

/// Synchronous version for manual trigger
pub fn execute_cache_refresh_sync(app_state: &crate::state::AppState) -> Result<String, String> {
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(execute_cache_refresh(app_state))
    })
}
