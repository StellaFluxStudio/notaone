use tauri::State;
use uuid::Uuid;
use crate::state::AppState;
use crate::database::TodoItem;

#[tauri::command]
pub fn create_todo(
    state: State<'_, AppState>,
    title: String,
    description: Option<String>,
    priority: String,
    due_date: Option<String>,
) -> Result<TodoItem, String> {
    let db = state.db.lock().unwrap();
    let id = Uuid::new_v4().to_string();
    db.create_todo(&id, &title, description.as_deref(), &priority, due_date.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_todos(
    state: State<'_, AppState>,
    status: Option<String>,
) -> Result<Vec<TodoItem>, String> {
    let db = state.db.lock().unwrap();
    db.list_todos(status.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_todo_status(
    state: State<'_, AppState>,
    id: String,
    status: String,
) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.update_todo_status(&id, &status).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_todo(
    state: State<'_, AppState>,
    id: String,
    title: Option<String>,
    description: Option<String>,
    priority: Option<String>,
    due_date: Option<String>,
) -> Result<TodoItem, String> {
    let db = state.db.lock().unwrap();
    db.update_todo(&id, title.as_deref(), description.as_deref(), priority.as_deref(), due_date.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_todo(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.delete_todo(&id).map_err(|e| e.to_string())
}
