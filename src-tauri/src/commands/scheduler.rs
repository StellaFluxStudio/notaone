use tauri::State;
use uuid::Uuid;
use crate::state::AppState;
use crate::database::{ScheduledTask, TaskExecutionLog};

#[tauri::command]
pub async fn list_scheduled_tasks(state: State<'_, AppState>) -> Result<Vec<ScheduledTask>, String> {
    let db = state.db.lock().unwrap();
    db.list_scheduled_tasks().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_scheduled_task(
    state: State<'_, AppState>,
    name: String,
    description: Option<String>,
    task_type: String,
    cron_expression: String,
    enabled: bool,
    config: Option<String>,
) -> Result<ScheduledTask, String> {
    let id = Uuid::new_v4().to_string();
    let db = state.db.lock().unwrap();
    db.create_scheduled_task(
        &id,
        &name,
        description.as_deref(),
        &task_type,
        &cron_expression,
        enabled,
        config.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_scheduled_task(
    state: State<'_, AppState>,
    id: String,
    name: Option<String>,
    description: Option<String>,
    cron_expression: Option<String>,
    enabled: Option<bool>,
    config: Option<String>,
) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.update_scheduled_task(
        &id,
        name.as_deref(),
        description.as_deref(),
        cron_expression.as_deref(),
        enabled,
        config.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_scheduled_task(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.delete_scheduled_task(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_task_execution_logs(
    state: State<'_, AppState>,
    task_id: String,
    limit: Option<usize>,
) -> Result<Vec<TaskExecutionLog>, String> {
    let db = state.db.lock().unwrap();
    db.get_task_execution_logs(&task_id, limit.unwrap_or(50))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn trigger_task_now(
    state: State<'_, AppState>,
    task_id: String,
) -> Result<String, String> {
    // Get task details
    let task = {
        let db = state.db.lock().unwrap();
        db.get_scheduled_task(&task_id)
            .map_err(|e| e.to_string())?
            .ok_or("Task not found")?
    };

    // Execute task immediately - use async versions directly (NOT block_in_place)
    let start_time = std::time::Instant::now();
    let result = match task.task_type.as_str() {
        "auto_title_sessions" => {
            crate::scheduler::execute_auto_title_sessions(state.inner()).await
        }
        "cache_refresh" => {
            crate::scheduler::execute_cache_refresh(state.inner()).await
        }
        _ => Err(format!("Unknown task type: {}", task.task_type)),
    };

    let duration_ms = start_time.elapsed().as_millis() as i64;

    // Always write execution log, regardless of success or failure
    {
        let db = state.db.lock().unwrap();
        let (status, output, error) = match &result {
            Ok(msg) => ("success", Some(msg.as_str()), None),
            Err(err) => ("failed", None, Some(err.as_str())),
        };
        let _ = db.log_task_execution(&task_id, status, output, error, Some(duration_ms));
        let now = chrono::Utc::now().to_rfc3339();
        let _ = db.update_task_run_time(&task_id, &now, None);
    }

    result
}

#[tauri::command]
pub async fn update_session_title(
    state: State<'_, AppState>,
    id: String,
    title: String,
) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.update_session_title(&id, &title).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_session(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.delete_session(&id).map_err(|e| e.to_string())
}
