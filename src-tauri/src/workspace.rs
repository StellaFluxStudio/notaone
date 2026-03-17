use crate::database::Database;
use crate::skills::ensure_default_skills;
use crate::state::AppState;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::State;

// ── Path helpers ──────────────────────────────────────────────────────────────

pub fn default_workspace_dir() -> PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        let home = PathBuf::from(home);
        let documents = home.join("Documents");
        if documents.exists() {
            return documents.join("NotaOne");
        }
        return home.join("NotaOne");
    }

    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn workspace_config_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("workspace.json")
}

pub fn workspace_data_dir(workspace_dir: &Path) -> PathBuf {
    workspace_dir.join(".smarttodo")
}

pub fn skills_dir(workspace_dir: &Path) -> PathBuf {
    workspace_dir.join(".pi").join("skills")
}

pub fn db_path_for_workspace(workspace_dir: &Path) -> PathBuf {
    workspace_data_dir(workspace_dir).join("smarttodo.db")
}

// ── Persistence ───────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize)]
pub struct WorkspaceConfigFile {
    pub workspace_dir: String,
}

pub fn load_workspace_dir(app_data_dir: &Path) -> PathBuf {
    let path = workspace_config_path(app_data_dir);
    if !path.exists() {
        return default_workspace_dir();
    }
    let content = match fs::read_to_string(path) {
        Ok(v) => v,
        Err(_) => return default_workspace_dir(),
    };
    let parsed: WorkspaceConfigFile = match serde_json::from_str(&content) {
        Ok(v) => v,
        Err(_) => return default_workspace_dir(),
    };
    if parsed.workspace_dir.trim().is_empty() {
        default_workspace_dir()
    } else {
        PathBuf::from(parsed.workspace_dir)
    }
}

pub fn persist_workspace_dir(app_data_dir: &Path, workspace_dir: &Path) -> Result<(), String> {
    let path = workspace_config_path(app_data_dir);
    let payload = WorkspaceConfigFile {
        workspace_dir: workspace_dir.to_string_lossy().to_string(),
    };
    let content = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
    fs::write(path, content).map_err(|e| e.to_string())
}

pub fn normalize_workspace_path(input: &str) -> Result<PathBuf, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("工作目录不能为空".to_string());
    }
    let path = PathBuf::from(trimmed);
    let absolute = if path.is_absolute() {
        path
    } else {
        let cwd = std::env::current_dir().map_err(|e| format!("无法获取当前目录: {}", e))?;
        cwd.join(path)
    };
    Ok(absolute)
}

// ── Tauri IPC response ────────────────────────────────────────────────────────

#[derive(Serialize)]
pub struct WorkspaceConfigResponse {
    pub workspace_dir: String,
    pub default_workspace_dir: String,
    pub data_dir: String,
    pub skills_dir: String,
}

// ── Commands ──────────────────────────────────────────────────────────────────

#[tauri::command]
pub fn get_workspace_config(state: State<'_, AppState>) -> Result<WorkspaceConfigResponse, String> {
    let current = state.workspace_dir.lock().unwrap().clone();
    let default_dir = default_workspace_dir();
    Ok(WorkspaceConfigResponse {
        workspace_dir: current.to_string_lossy().to_string(),
        default_workspace_dir: default_dir.to_string_lossy().to_string(),
        data_dir: workspace_data_dir(&current).to_string_lossy().to_string(),
        skills_dir: skills_dir(&current).to_string_lossy().to_string(),
    })
}

#[tauri::command]
pub fn set_workspace_directory(
    state: State<'_, AppState>,
    workspace_dir: String,
) -> Result<(), String> {
    let workspace_path = normalize_workspace_path(&workspace_dir)?;

    fs::create_dir_all(&workspace_path).map_err(|e| format!("创建工作目录失败: {}", e))?;
    fs::create_dir_all(workspace_data_dir(&workspace_path))
        .map_err(|e| format!("创建数据目录失败: {}", e))?;
    fs::create_dir_all(skills_dir(&workspace_path))
        .map_err(|e| format!("创建 skills 目录失败: {}", e))?;
    ensure_default_skills(&workspace_path);

    let new_db =
        Database::new(db_path_for_workspace(&workspace_path)).map_err(|e| e.to_string())?;

    {
        let mut db_guard = state.db.lock().unwrap();
        *db_guard = new_db;
    }
    {
        let mut workspace_guard = state.workspace_dir.lock().unwrap();
        *workspace_guard = workspace_path.clone();
    }

    persist_workspace_dir(&state.app_data_dir, &workspace_path)?;
    Ok(())
}
