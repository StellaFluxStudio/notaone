use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

use crate::database::{FocusSession, FocusStats};
use crate::state::AppState;

#[tauri::command]
pub fn record_focus_session(
    app: AppHandle,
    state: State<'_, AppState>,
    planned_minutes: i64,
    duration_seconds: i64,
    started_at: String,
    completed_at: String,
) -> Result<FocusSession, String> {
    if planned_minutes <= 0 {
        return Err("planned_minutes must be positive".to_string());
    }
    if duration_seconds <= 0 {
        return Err("duration_seconds must be positive".to_string());
    }

    let db = state.db.lock().unwrap();
    let id = Uuid::new_v4().to_string();
    let session = db
        .create_focus_session(
            &id,
            planned_minutes,
            duration_seconds,
            &started_at,
            &completed_at,
        )
        .map_err(|e| e.to_string())?;
    let _ = app.emit(
        "focus-session-recorded",
        serde_json::json!({ "id": session.id }),
    );
    Ok(session)
}

#[tauri::command]
pub fn list_focus_sessions(
    state: State<'_, AppState>,
    limit: Option<i64>,
) -> Result<Vec<FocusSession>, String> {
    let db = state.db.lock().unwrap();
    db.list_focus_sessions(limit).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_focus_stats(state: State<'_, AppState>) -> Result<FocusStats, String> {
    let db = state.db.lock().unwrap();
    db.get_focus_stats().map_err(|e| e.to_string())
}
