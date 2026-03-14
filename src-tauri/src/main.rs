// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod database;
mod state;
mod workspace;
mod skills;
mod commands;
mod scheduler;
mod wakapi;
mod gitea;
mod api_adapter;

use std::sync::Mutex;
use tauri::Manager;

use state::AppState;
use workspace::{
    load_workspace_dir, workspace_data_dir, skills_dir, db_path_for_workspace,
    get_workspace_config, set_workspace_directory,
};
use skills::{ensure_default_skills, list_skills, save_skill, delete_skill};
use commands::{
    assistant::{get_assistant_settings, hide_assistant_window, setup_assistant, toggle_assistant_window, update_assistant_shortcut},
    config::{save_config, get_config},
    todos::{create_todo, list_todos, update_todo_status, update_todo, delete_todo},
    chat::{create_assistant_session, create_session, get_session, list_assistant_sessions, list_sessions, get_messages, send_message},
    files::{read_workspace_file, write_workspace_file, append_workspace_file, delete_workspace_file, list_workspace_files},
    scheduler::{
        list_scheduled_tasks, create_scheduled_task, update_scheduled_task, delete_scheduled_task,
        get_task_execution_logs, trigger_task_now, update_session_title, delete_session,
    },
    wakapi::{update_wakapi_config, test_wakapi_connection, get_wakapi_stats, get_wakapi_all_time},
    gitea::{update_gitea_config, test_gitea_connection, get_gitea_stats, get_gitea_user, get_gitea_repositories, get_gitea_heatmap, get_gitea_activities},
    notes::{create_folder, list_folders, create_note, list_notes, get_note, update_note, delete_note, search_notes, index_note, reindex_all_notes, debug_search, test_search},
    model_config::{create_model_config, list_model_configs, update_model_config, delete_model_config, set_active_model_config, get_active_model_config},
};
use database::Database;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_dir = app.path().app_data_dir()
                .expect("Failed to get app data dir");
            std::fs::create_dir_all(&app_dir).expect("Failed to create app data dir");

            let workspace_dir = load_workspace_dir(&app_dir);
            std::fs::create_dir_all(&workspace_dir).expect("Failed to create workspace dir");
            std::fs::create_dir_all(workspace_data_dir(&workspace_dir)).expect("Failed to create .smarttodo dir");
            std::fs::create_dir_all(skills_dir(&workspace_dir)).expect("Failed to create .pi/skills dir");
            ensure_default_skills(&workspace_dir);

            let db = Database::new(db_path_for_workspace(&workspace_dir))
                .expect("Failed to initialize database");

            // Check if FTS5 index needs rebuilding after migration
            let fts_count = db.get_fts_index_count().unwrap_or(0);
            let notes = db.list_notes(None, None).unwrap_or_default();
            
            if fts_count == 0 && !notes.is_empty() {
                eprintln!("检测到 FTS5 索引为空，自动重建 {} 条笔记的索引...", notes.len());
                let mut indexed = 0;
                for note in &notes {
                    let full_path = workspace_dir.join(".pi").join(&note.file_path);
                    if let Ok(content) = std::fs::read_to_string(&full_path) {
                        if db.index_note_content(&note.id, &note.title, &content, note.tags.as_ref()).is_ok() {
                            indexed += 1;
                        }
                    }
                }
                eprintln!("索引重建完成：{} 条", indexed);
            }

            app.manage(AppState {
                db: Mutex::new(db),
                app_data_dir: app_dir,
                workspace_dir: Mutex::new(workspace_dir.clone()),
            });

            let state = app.state::<AppState>();
            setup_assistant(&app.handle(), &state)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_assistant_settings,
            update_assistant_shortcut,
            toggle_assistant_window,
            hide_assistant_window,
            // Workspace
            get_workspace_config,
            set_workspace_directory,
            // Config
            save_config,
            get_config,
            // Skills
            list_skills,
            save_skill,
            delete_skill,
            // Chat sessions
            create_assistant_session,
            create_session,
            get_session,
            list_assistant_sessions,
            list_sessions,
            get_messages,
            send_message,
            // Todos
            create_todo,
            list_todos,
            update_todo_status,
            update_todo,
            delete_todo,
            // Files
            read_workspace_file,
            write_workspace_file,
            append_workspace_file,
            delete_workspace_file,
            list_workspace_files,
            // Scheduler
            list_scheduled_tasks,
            create_scheduled_task,
            update_scheduled_task,
            delete_scheduled_task,
            get_task_execution_logs,
            trigger_task_now,
            update_session_title,
            delete_session,
            // Wakapi
            update_wakapi_config,
            test_wakapi_connection,
            get_wakapi_stats,
            get_wakapi_all_time,
            // Gitea
            update_gitea_config,
            test_gitea_connection,
            get_gitea_stats,
            get_gitea_user,
            get_gitea_repositories,
            get_gitea_heatmap,
            get_gitea_activities,
            // Notes
            create_folder,
            list_folders,
            create_note,
            list_notes,
            get_note,
            update_note,
            delete_note,
            search_notes,
            index_note,
            reindex_all_notes,
            debug_search,
            test_search,
            // Model Config
            create_model_config,
            list_model_configs,
            update_model_config,
            delete_model_config,
            set_active_model_config,
            get_active_model_config,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
