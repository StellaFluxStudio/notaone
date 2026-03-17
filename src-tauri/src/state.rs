use crate::database::Database;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::async_runtime::JoinHandle;

pub struct AppState {
    pub db: Arc<Mutex<Database>>,
    pub app_data_dir: PathBuf,
    pub workspace_dir: Arc<Mutex<PathBuf>>,
    pub active_view: Arc<Mutex<String>>,
    pub active_note_id: Arc<Mutex<Option<String>>>,
    pub page_data: Arc<Mutex<serde_json::Value>>,
    pub alarm_tasks: Arc<Mutex<HashMap<String, JoinHandle<()>>>>,
}
