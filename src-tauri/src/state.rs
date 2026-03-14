use crate::database::Database;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub struct AppState {
    pub db: Arc<Mutex<Database>>,
    pub app_data_dir: PathBuf,
    pub workspace_dir: Arc<Mutex<PathBuf>>,
}
