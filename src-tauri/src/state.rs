use crate::database::Database;
use std::path::PathBuf;
use std::sync::Mutex;

pub struct AppState {
    pub db: Mutex<Database>,
    pub app_data_dir: PathBuf,
    pub workspace_dir: Mutex<PathBuf>,
}
