use tauri::{State, AppHandle, Emitter};
use uuid::Uuid;
use crate::state::AppState;
use crate::database::TodoItem;

fn validate_priority(value: &str) -> Result<(), String> {
    match value {
        "low" | "medium" | "high" => Ok(()),
        _ => Err(format!("非法 priority: {}", value)),
    }
}

fn validate_scope(value: &str) -> Result<(), String> {
    match value {
        "short_term" | "long_term" => Ok(()),
        _ => Err(format!("非法 scope: {}", value)),
    }
}

fn validate_status(value: &str) -> Result<(), String> {
    match value {
        "pending" | "in_progress" | "completed" | "cancelled" => Ok(()),
        _ => Err(format!("非法 status: {}", value)),
    }
}

#[tauri::command]
pub fn create_todo(
    app: AppHandle,
    state: State<'_, AppState>,
    title: String,
    description: Option<String>,
    priority: String,
    scope: Option<String>,
    due_date: Option<String>,
    parent_id: Option<String>,
    weight: Option<i64>,
    tags: Option<Vec<String>>,
) -> Result<TodoItem, String> {
    let db = state.db.lock().unwrap();
    let id = Uuid::new_v4().to_string();
    let scope = scope.as_deref().unwrap_or("short_term");
    let weight = weight.unwrap_or(1);
    validate_priority(&priority)?;
    validate_scope(scope)?;
    let result = db.create_todo(&id, &title, description.as_deref(), &priority, scope, due_date.as_deref(), parent_id.as_deref(), weight, tags)
        .map_err(|e| e.to_string())?;
    let _ = app.emit("todo-changed", serde_json::json!({ "action": "created", "id": &id }));
    Ok(result)
}

#[tauri::command]
pub fn list_todos(
    state: State<'_, AppState>,
    status: Option<String>,
    scope: Option<String>,
) -> Result<Vec<TodoItem>, String> {
    if let Some(s) = status.as_deref() {
        validate_status(s)?;
    }
    if let Some(s) = scope.as_deref() {
        validate_scope(s)?;
    }
    let db = state.db.lock().unwrap();
    db.list_todos(status.as_deref(), scope.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_todo_status(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    status: String,
) -> Result<(), String> {
    validate_status(&status)?;
    let db = state.db.lock().unwrap();
    db.update_todo_status(&id, &status).map_err(|e| e.to_string())?;
    let _ = app.emit("todo-changed", serde_json::json!({ "action": "status_updated", "id": &id }));
    Ok(())
}

#[tauri::command]
pub fn update_todo(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    title: Option<String>,
    description: Option<String>,
    priority: Option<String>,
    scope: Option<String>,
    due_date: Option<String>,
    tags: Option<Vec<String>>,
) -> Result<TodoItem, String> {
    if let Some(p) = priority.as_deref() {
        validate_priority(p)?;
    }
    if let Some(s) = scope.as_deref() {
        validate_scope(s)?;
    }
    let db = state.db.lock().unwrap();
    let result = db.update_todo(
        &id,
        title.as_deref(),
        description.as_deref(),
        priority.as_deref(),
        scope.as_deref(),
        due_date.as_deref(),
        tags,
    )
    .map_err(|e| e.to_string())?;
    let _ = app.emit("todo-changed", serde_json::json!({ "action": "updated", "id": &id }));
    Ok(result)
}

#[tauri::command]
pub fn delete_todo(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.delete_todo(&id).map_err(|e| e.to_string())?;
    let _ = app.emit("todo-changed", serde_json::json!({ "action": "deleted", "id": &id }));
    Ok(())
}
