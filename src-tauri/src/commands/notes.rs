use crate::database::{Folder, Note, NoteSearchResult};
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

    std::fs::write(&full_path, &content).map_err(|e| e.to_string())?;

    // Create database record
    let db = state.db.lock().unwrap();
    let note = db
        .create_note(&id, &title, &file_path, folder_id.as_deref(), tags.clone())
        .map_err(|e| e.to_string())?;

    // Index content for full-text search
    db.index_note_content(&id, &title, &content, tags.as_ref())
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
    tags: Option<Vec<String>>,
) -> Result<Vec<Note>, String> {
    let db = state.db.lock().unwrap();
    db.list_notes(folder_id.as_deref(), tags)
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
    let db = state.db.lock().unwrap();

    // Get current note info
    let note = db
        .get_note(&id)
        .map_err(|e| e.to_string())?
        .ok_or("笔记不存在")?;

    let workspace = state.workspace_dir.lock().unwrap().clone();
    let full_path = workspace.join(".pi").join(&note.file_path);

    // Update file content if provided
    let final_content = if let Some(c) = &content {
        std::fs::write(&full_path, c).map_err(|e| e.to_string())?;
        c.clone()
    } else {
        // Read existing content for re-indexing
        std::fs::read_to_string(&full_path).map_err(|e| e.to_string())?
    };

    // Update database metadata
    db.update_note(&id, title.as_deref(), folder_id.as_deref(), tags.clone())
        .map_err(|e| e.to_string())?;

    // Get final tags (either new tags or existing tags)
    let final_tags = if tags.is_some() {
        tags.as_ref()
    } else {
        note.tags.as_ref()
    };

    // Re-index with updated title or content
    let final_title = title.as_deref().unwrap_or(&note.title);
    db.index_note_content(&id, final_title, &final_content, final_tags)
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

#[tauri::command]
pub fn search_notes(
    state: State<'_, AppState>,
    query: String,
    limit: Option<usize>,
) -> Result<Vec<NoteSearchResult>, String> {
    let db = state.db.lock().unwrap();
    let limit = limit.unwrap_or(20);
    db.search_notes(&query, limit).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn index_note(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    let note = db
        .get_note(&id)
        .map_err(|e| e.to_string())?
        .ok_or("笔记不存在")?;

    let workspace = state.workspace_dir.lock().unwrap().clone();
    let full_path = workspace.join(".pi").join(&note.file_path);
    let content = std::fs::read_to_string(&full_path).map_err(|e| e.to_string())?;

    db.index_note_content(&id, &note.title, &content, note.tags.as_ref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reindex_all_notes(state: State<'_, AppState>) -> Result<usize, String> {
    let db = state.db.lock().unwrap();
    let notes = db.list_notes(None, None).map_err(|e| e.to_string())?;

    let workspace = state.workspace_dir.lock().unwrap().clone();
    let mut indexed_count = 0;

    for note in notes {
        let full_path = workspace.join(".pi").join(&note.file_path);
        if let Ok(content) = std::fs::read_to_string(&full_path) {
            if db
                .index_note_content(&note.id, &note.title, &content, note.tags.as_ref())
                .is_ok()
            {
                indexed_count += 1;
            }
        }
    }

    Ok(indexed_count)
}

#[tauri::command]
pub fn debug_search(state: State<'_, AppState>) -> Result<String, String> {
    let db = state.db.lock().unwrap();

    // Check FTS index count
    let fts_count = db.get_fts_index_count().map_err(|e| e.to_string())?;

    // Check notes count
    let notes = db.list_notes(None, None).map_err(|e| e.to_string())?;

    Ok(format!(
        "笔记总数: {}, FTS 索引数: {}",
        notes.len(),
        fts_count
    ))
}

#[tauri::command]
pub fn test_search(state: State<'_, AppState>, query: String) -> Result<String, String> {
    let db = state.db.lock().unwrap();

    // Try to search
    match db.search_notes(&query, 10) {
        Ok(results) => Ok(format!("找到 {} 条结果", results.len())),
        Err(e) => Err(format!("搜索失败: {}", e)),
    }
}
