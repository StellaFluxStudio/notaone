use std::fs;
use tauri::State;
use serde::Serialize;
use crate::state::AppState;

#[derive(Serialize)]
pub struct FileContent {
    pub path: String,
    pub content: String,
    pub exists: bool,
}

/// Read a file from the workspace .pi directory
#[tauri::command]
pub fn read_workspace_file(
    state: State<'_, AppState>,
    relative_path: String,
) -> Result<FileContent, String> {
    let workspace = state.workspace_dir.lock().unwrap().clone();
    let file_path = workspace.join(".pi").join(&relative_path);
    
    if !file_path.exists() {
        return Ok(FileContent {
            path: file_path.to_string_lossy().to_string(),
            content: String::new(),
            exists: false,
        });
    }
    
    let content = fs::read_to_string(&file_path)
        .map_err(|e| format!("读取文件失败: {}", e))?;
    
    Ok(FileContent {
        path: file_path.to_string_lossy().to_string(),
        content,
        exists: true,
    })
}

/// Write content to a file in the workspace .pi directory
#[tauri::command]
pub fn write_workspace_file(
    state: State<'_, AppState>,
    relative_path: String,
    content: String,
) -> Result<(), String> {
    let workspace = state.workspace_dir.lock().unwrap().clone();
    let file_path = workspace.join(".pi").join(&relative_path);
    
    // Ensure parent directory exists
    if let Some(parent) = file_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("创建目录失败: {}", e))?;
    }
    
    fs::write(&file_path, content)
        .map_err(|e| format!("写入文件失败: {}", e))?;
    
    Ok(())
}

/// Append content to a file in the workspace .pi directory
#[tauri::command]
pub fn append_workspace_file(
    state: State<'_, AppState>,
    relative_path: String,
    content: String,
) -> Result<(), String> {
    let workspace = state.workspace_dir.lock().unwrap().clone();
    let file_path = workspace.join(".pi").join(&relative_path);
    
    // Ensure parent directory exists
    if let Some(parent) = file_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("创建目录失败: {}", e))?;
    }
    
    // Read existing content if file exists
    let mut existing = if file_path.exists() {
        fs::read_to_string(&file_path)
            .map_err(|e| format!("读取文件失败: {}", e))?
    } else {
        String::new()
    };
    
    // Append new content
    if !existing.is_empty() && !existing.ends_with('\n') {
        existing.push('\n');
    }
    existing.push_str(&content);
    
    fs::write(&file_path, existing)
        .map_err(|e| format!("写入文件失败: {}", e))?;
    
    Ok(())
}

/// Delete a file from the workspace .pi directory
#[tauri::command]
pub fn delete_workspace_file(
    state: State<'_, AppState>,
    relative_path: String,
) -> Result<(), String> {
    let workspace = state.workspace_dir.lock().unwrap().clone();
    let file_path = workspace.join(".pi").join(&relative_path);
    
    if !file_path.exists() {
        return Err("文件不存在".to_string());
    }
    
    fs::remove_file(&file_path)
        .map_err(|e| format!("删除文件失败: {}", e))?;
    
    Ok(())
}

/// List files in a directory within the workspace .pi directory
#[tauri::command]
pub fn list_workspace_files(
    state: State<'_, AppState>,
    relative_path: String,
) -> Result<Vec<String>, String> {
    let workspace = state.workspace_dir.lock().unwrap().clone();
    let dir_path = workspace.join(".pi").join(&relative_path);
    
    if !dir_path.exists() {
        return Ok(Vec::new());
    }
    
    let entries = fs::read_dir(&dir_path)
        .map_err(|e| format!("读取目录失败: {}", e))?;
    
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().to_string();
        files.push(name);
    }
    
    files.sort();
    Ok(files)
}
