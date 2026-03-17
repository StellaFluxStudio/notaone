use crate::state::AppState;
use tauri::State;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct PageContext {
    pub view: String,
    pub label: String,
    pub data: serde_json::Value,
}

#[tauri::command]
pub async fn set_active_view(
    state: State<'_, AppState>,
    view: String,
    data: Option<serde_json::Value>,
) -> Result<(), String> {
    *state.active_view.lock().unwrap() = view;
    *state.page_data.lock().unwrap() = data.unwrap_or(serde_json::Value::Null);
    Ok(())
}

#[tauri::command]
pub async fn set_active_note(state: State<'_, AppState>, note_id: Option<String>) -> Result<(), String> {
    *state.active_note_id.lock().unwrap() = note_id;
    Ok(())
}

#[tauri::command]
pub async fn get_current_page_context(state: State<'_, AppState>) -> Result<PageContext, String> {
    build_page_context(state.inner()).await
}

pub async fn build_page_context(app_state: &AppState) -> Result<PageContext, String> {
    let view = app_state.active_view.lock().unwrap().clone();
    let data = app_state.page_data.lock().unwrap().clone();

    let label = match view.as_str() {
        "home"     => "主页",
        "todos"    => "待办事项",
        "notes"    => "笔记",
        "gitea"    => "代码仓库",
        "pomodoro" => "番茄钟",
        "alarm"    => "闹钟",
        "sessions" => "会话列表",
        "cron"     => "定时任务",
        "settings" => "设置",
        "skills"   => "Skills 管理",
        "profile"  => "个人档案",
        _          => "主页",
    };

    Ok(PageContext {
        view,
        label: label.to_string(),
        data,
    })
}
