use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

use crate::alarm::{cancel_alarm_task, schedule_alarm};
use crate::database::AlarmItem;
use crate::state::AppState;

fn clear_pending_alarms(state: &State<'_, AppState>) -> Result<(), String> {
    let pending_ids = {
        let db = state.db.lock().unwrap();
        db.list_alarms(Some("pending"))
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|alarm| alarm.id)
            .collect::<Vec<_>>()
    };

    for id in pending_ids {
        {
            let db = state.db.lock().unwrap();
            db.cancel_alarm(&id).map_err(|e| e.to_string())?;
        }
        cancel_alarm_task(state.inner(), &id);
    }

    Ok(())
}

#[tauri::command]
pub fn create_alarm(
    app: AppHandle,
    state: State<'_, AppState>,
    title: String,
    trigger_at: String,
    note: Option<String>,
) -> Result<AlarmItem, String> {
    clear_pending_alarms(&state)?;

    let id = Uuid::new_v4().to_string();
    let alarm = {
        let db = state.db.lock().unwrap();
        db.create_alarm(&id, &title, &trigger_at, note.as_deref())
            .map_err(|e| e.to_string())?
    };
    schedule_alarm(app.clone(), state.inner(), alarm.clone())?;
    let _ = app.emit(
        "alarm-changed",
        serde_json::json!({ "action": "created", "id": alarm.id }),
    );
    Ok(alarm)
}

#[tauri::command]
pub fn list_alarms(
    state: State<'_, AppState>,
    status: Option<String>,
) -> Result<Vec<AlarmItem>, String> {
    let db = state.db.lock().unwrap();
    db.list_alarms(status.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn cancel_alarm(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<(), String> {
    {
        let db = state.db.lock().unwrap();
        db.cancel_alarm(&id).map_err(|e| e.to_string())?;
    }
    cancel_alarm_task(state.inner(), &id);
    let _ = app.emit(
        "alarm-changed",
        serde_json::json!({ "action": "cancelled", "id": id }),
    );
    Ok(())
}
