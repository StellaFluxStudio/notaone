use chrono::{DateTime, Utc};
use tauri::{AppHandle, Emitter};
use tokio::time::sleep;

use crate::database::AlarmItem;
use crate::state::AppState;

pub fn cancel_alarm_task(state: &AppState, alarm_id: &str) {
    let mut tasks = state.alarm_tasks.lock().unwrap();
    if let Some(handle) = tasks.remove(alarm_id) {
        handle.abort();
    }
}

pub fn schedule_alarm(app: AppHandle, state: &AppState, alarm: AlarmItem) -> Result<(), String> {
    cancel_alarm_task(state, &alarm.id);

    let trigger_at = DateTime::parse_from_rfc3339(&alarm.trigger_at)
        .map_err(|e| format!("invalid trigger_at: {}", e))?
        .with_timezone(&Utc);
    let now = Utc::now();
    let wait = if trigger_at > now {
        (trigger_at - now).to_std().map_err(|e| e.to_string())?
    } else {
        std::time::Duration::from_secs(0)
    };

    let db = state.db.clone();
    let alarm_id = alarm.id.clone();
    let payload = serde_json::json!({
        "id": alarm.id,
        "title": alarm.title,
        "note": alarm.note,
        "trigger_at": alarm.trigger_at,
    });
    let tasks_map = state.alarm_tasks.clone();
    let app_for_task = app.clone();

    let handle = tauri::async_runtime::spawn(async move {
        sleep(wait).await;
        if let Ok(db) = db.lock() {
            let _ = db.mark_alarm_triggered(&alarm_id);
        }
        let _ = app_for_task.emit("alarm-triggered", payload);
        let mut tasks = tasks_map.lock().unwrap();
        tasks.remove(&alarm_id);
    });

    let mut tasks = state.alarm_tasks.lock().unwrap();
    tasks.insert(alarm.id.clone(), handle);
    Ok(())
}

pub fn restore_pending_alarms(app: &AppHandle, state: &AppState) {
    let mut alarms = {
        let db = state.db.lock().unwrap();
        db.list_alarms(Some("pending")).unwrap_or_default()
    };

    alarms.sort_by(|a, b| a.trigger_at.cmp(&b.trigger_at));

    let mut iter = alarms.into_iter();
    let Some(active_alarm) = iter.next() else {
        return;
    };

    for alarm in iter {
        if let Ok(db) = state.db.lock() {
            let _ = db.cancel_alarm(&alarm.id);
        }
    }

    let _ = schedule_alarm(app.clone(), state, active_alarm);
}
