use crate::database::{Folder, Note};
use crate::state::AppState;
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

#[tauri::command]
pub fn create_folder(
    state: State<'_, AppState>,
    name: String,
    parent_id: Option<String>,
) -> Result<Folder, String> {
    let id = Uuid::new_v4().to_string();
    let db = state.db.lock().unwrap();
    db.create_folder(&id, &name, parent_id.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_folders(state: State<'_, AppState>) -> Result<Vec<Folder>, String> {
    let db = state.db.lock().unwrap();
    db.list_folders().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_note(
    app: AppHandle,
    state: State<'_, AppState>,
    title: String,
    content: String,
    folder_id: Option<String>,
    tags: Option<Vec<String>>,
) -> Result<Note, String> {
    let id = Uuid::new_v4().to_string();
    let file_name = format!("{}.md", id);
    let file_path = format!("notes/{}", file_name);

    // Write content to file
    let workspace = state.workspace_dir.lock().unwrap().clone();
    let full_path = workspace.join(".pi").join(&file_path);

    if let Some(parent) = full_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    std::fs::write(&full_path, content).map_err(|e| e.to_string())?;

    // Create database record
    let db = state.db.lock().unwrap();
    let note = db
        .create_note(&id, &title, &file_path, folder_id.as_deref(), tags)
        .map_err(|e| e.to_string())?;

    let _ = app.emit(
        "note-changed",
        serde_json::json!({ "action": "created", "id": &id }),
    );
    Ok(note)
}

#[tauri::command]
pub fn list_notes(
    state: State<'_, AppState>,
    folder_id: Option<String>,
) -> Result<Vec<Note>, String> {
    let db = state.db.lock().unwrap();
    db.list_notes(folder_id.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_note(state: State<'_, AppState>, id: String) -> Result<Option<(Note, String)>, String> {
    let db = state.db.lock().unwrap();
    let note = db.get_note(&id).map_err(|e| e.to_string())?;

    if let Some(n) = note {
        let workspace = state.workspace_dir.lock().unwrap().clone();
        let full_path = workspace.join(".pi").join(&n.file_path);
        let content =
            std::fs::read_to_string(&full_path).map_err(|e| format!("读取文件失败: {}", e))?;
        Ok(Some((n, content)))
    } else {
        Ok(None)
    }
}

#[tauri::command]
pub fn update_note(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    title: Option<String>,
    content: Option<String>,
    folder_id: Option<String>,
    tags: Option<Vec<String>>,
) -> Result<(), String> {
    // Update file content if provided
    if let Some(c) = content {
        let db = state.db.lock().unwrap();
        let note = db
            .get_note(&id)
            .map_err(|e| e.to_string())?
            .ok_or("笔记不存在")?;

        let workspace = state.workspace_dir.lock().unwrap().clone();
        let full_path = workspace.join(".pi").join(&note.file_path);
        std::fs::write(&full_path, c).map_err(|e| e.to_string())?;
    }

    // Update database metadata
    let db = state.db.lock().unwrap();
    db.update_note(&id, title.as_deref(), folder_id.as_deref(), tags)
        .map_err(|e| e.to_string())?;

    let _ = app.emit(
        "note-changed",
        serde_json::json!({ "action": "updated", "id": &id }),
    );
    Ok(())
}

#[tauri::command]
pub fn delete_note(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    let note = db
        .get_note(&id)
        .map_err(|e| e.to_string())?
        .ok_or("笔记不存在")?;

    // Delete file
    let workspace = state.workspace_dir.lock().unwrap().clone();
    let full_path = workspace.join(".pi").join(&note.file_path);
    if full_path.exists() {
        std::fs::remove_file(&full_path).map_err(|e| e.to_string())?;
    }

    // Delete database record
    db.delete_note(&id).map_err(|e| e.to_string())?;

    let _ = app.emit(
        "note-changed",
        serde_json::json!({ "action": "deleted", "id": &id }),
    );
    Ok(())
}
