// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod database;
mod alarm;
mod state;
mod workspace;
mod skills;
mod commands;
mod scheduler;
mod wakapi;
mod gitea;
mod github;
mod gitlab;
mod api_adapter;
mod cache_refresher;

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
    alarm::{create_alarm, list_alarms, cancel_alarm},
    bocha::{update_bocha_config},
    config::{save_config, get_config},
    todos::{create_todo, list_todos, update_todo_status, update_todo, delete_todo},
    chat::{create_assistant_session, create_session, get_session, list_assistant_sessions, list_sessions, get_messages, send_message},
    files::{read_workspace_file, write_workspace_file, append_workspace_file, delete_workspace_file, list_workspace_files},
    pomodoro::{record_focus_session, list_focus_sessions, get_focus_stats},
    scheduler::{
        list_scheduled_tasks, create_scheduled_task, update_scheduled_task, delete_scheduled_task,
        get_task_execution_logs, trigger_task_now, update_session_title, delete_session,
    },
    wakapi::{update_wakapi_config, test_wakapi_connection, get_wakapi_stats, get_wakapi_all_time},
    gitea::{update_gitea_config, update_code_host_config, test_gitea_connection, test_gitlab_connection, get_gitea_stats, get_gitea_user, get_gitea_repositories, get_gitea_heatmap, get_gitea_activities},
    notes::{create_folder, list_folders, create_note, list_notes, get_note, update_note, delete_note, search_notes, index_note, reindex_all_notes, debug_search, test_search},
    model_config::{create_model_config, list_model_configs, update_model_config, delete_model_config, set_active_model_config, get_active_model_config},
    cache::{refresh_cache_on_page_switch},
    page_context::{set_active_view, set_active_note, get_current_page_context},
};
use database::Database;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let app_dir = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("Failed to get app data dir: {}", e))?;
            std::fs::create_dir_all(&app_dir)
                .map_err(|e| format!("Failed to create app data dir: {}", e))?;

            let mut workspace_dir = load_workspace_dir(&app_dir);
            let workspace_ready = std::fs::create_dir_all(&workspace_dir)
                .and_then(|_| std::fs::create_dir_all(workspace_data_dir(&workspace_dir)))
                .and_then(|_| std::fs::create_dir_all(skills_dir(&workspace_dir)));

            if let Err(e) = workspace_ready {
                eprintln!(
                    "Warning: failed to initialize workspace at {}: {}. Falling back to default workspace.",
                    workspace_dir.display(),
                    e
                );
                workspace_dir = workspace::default_workspace_dir();
                std::fs::create_dir_all(&workspace_dir)
                    .map_err(|err| format!("Failed to create fallback workspace dir: {}", err))?;
                std::fs::create_dir_all(workspace_data_dir(&workspace_dir))
                    .map_err(|err| format!("Failed to create fallback .smarttodo dir: {}", err))?;
                std::fs::create_dir_all(skills_dir(&workspace_dir))
                    .map_err(|err| format!("Failed to create fallback .pi/skills dir: {}", err))?;
                workspace::persist_workspace_dir(&app_dir, &workspace_dir)?;
            }

            ensure_default_skills(&workspace_dir);

            let db = Database::new(db_path_for_workspace(&workspace_dir))
                .map_err(|e| format!("Failed to initialize database: {}", e))?;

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

            let app_state = AppState {
                db: std::sync::Arc::new(Mutex::new(db)),
                app_data_dir: app_dir,
                workspace_dir: std::sync::Arc::new(Mutex::new(workspace_dir.clone())),
                active_view: std::sync::Arc::new(Mutex::new("home".to_string())),
                active_note_id: std::sync::Arc::new(Mutex::new(None)),
                page_data: std::sync::Arc::new(Mutex::new(serde_json::Value::Null)),
                alarm_tasks: std::sync::Arc::new(Mutex::new(std::collections::HashMap::new())),
            };

            app.manage(app_state);

            let state = app.state::<AppState>();
            setup_assistant(&app.handle(), &state)?;
            alarm::restore_pending_alarms(&app.handle(), state.inner());

            // Create cache refresh scheduled task if not exists
            {
                let db = state.db.lock().unwrap();
                let tasks = db.list_scheduled_tasks().unwrap_or_default();
                let has_cache_refresh = tasks.iter().any(|t| t.task_type == "cache_refresh");
                
                if !has_cache_refresh {
                    let task_id = uuid::Uuid::new_v4().to_string();
                    if let Err(e) = db.create_scheduled_task(
                        &task_id,
                        "Cache Refresh",
                        Some("Automatically refresh Gitea and Wakapi cache every 30 minutes"),
                        "cache_refresh",
                        "0 */30 * * * *", // Every 30 minutes
                        true,
                        None,
                    ) {
                        eprintln!("Failed to create cache refresh task: {}", e);
                    } else {
                        eprintln!("✓ Created cache refresh scheduled task");
                    }
                }
            }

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
            // Alarms
            create_alarm,
            list_alarms,
            cancel_alarm,
            // Pomodoro
            record_focus_session,
            list_focus_sessions,
            get_focus_stats,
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
            update_code_host_config,
            test_gitea_connection,
            test_gitlab_connection,
            get_gitea_stats,
            get_gitea_user,
            get_gitea_repositories,
            get_gitea_heatmap,
            get_gitea_activities,
            // Bocha
            update_bocha_config,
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
            // Cache
            refresh_cache_on_page_switch,
            // Page context
            set_active_view,
            set_active_note,
            get_current_page_context,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
