// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod database;

use database::{Database, AppConfig, ChatSession, ChatMessage};
use std::sync::Mutex;
use tauri::{State, Manager, AppHandle, Emitter};
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use futures::StreamExt;
use database::TodoItem;

fn merge_overlap(existing: &str, incoming: &str) -> String {
    if incoming.is_empty() {
        return existing.to_string();
    }

    let incoming_chars: Vec<char> = incoming.chars().collect();
    let max_overlap = existing.chars().count().min(incoming_chars.len());
    
    for i in (1..=max_overlap).rev() {
        let suffix: String = incoming_chars[..i].iter().collect();
        if existing.ends_with(&suffix) {
            let remainder: String = incoming_chars[i..].iter().collect();
            let mut merged = existing.to_string();
            merged.push_str(&remainder);
            return merged;
        }
    }

    let mut merged = existing.to_string();
    merged.push_str(incoming);
    merged
}

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessageRequest>,
    stream: bool,
}

#[derive(Serialize, Deserialize, Clone)]
struct ChatMessageRequest {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Deserialize)]
struct ChatChoice {
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<ChatMessageRequest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    delta: Option<DeltaContent>,
}

#[derive(Deserialize)]
struct DeltaContent {
    #[serde(default)]
    role: Option<String>,
    #[serde(default)]
    content: Option<String>,
}

#[derive(Clone, Serialize)]
struct StreamChunk {
    content: String,
}

struct AppState {
    db: Mutex<Database>,
}

#[tauri::command]
async fn save_config(
    state: State<'_, AppState>,
    base_url: String,
    model: String,
    api_key: String,
) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.save_config(&base_url, &model, &api_key)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_config(state: State<'_, AppState>) -> Result<Option<AppConfig>, String> {
    let db = state.db.lock().unwrap();
    db.get_config().map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_session(
    state: State<'_, AppState>,
    title: String,
) -> Result<ChatSession, String> {
    let db = state.db.lock().unwrap();
    let id = Uuid::new_v4().to_string();
    db.create_session(&id, &title)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_session(
    state: State<'_, AppState>,
    id: String,
) -> Result<Option<ChatSession>, String> {
    let db = state.db.lock().unwrap();
    db.get_session(&id).map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_sessions(state: State<'_, AppState>) -> Result<Vec<ChatSession>, String> {
    let db = state.db.lock().unwrap();
    db.list_sessions().map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_messages(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<Vec<ChatMessage>, String> {
    let db = state.db.lock().unwrap();
    db.get_messages(&session_id).map_err(|e| e.to_string())
}

#[tauri::command]
async fn send_message(
    app: AppHandle,
    state: State<'_, AppState>,
    session_id: String,
    content: String,
) -> Result<String, String> {
    println!("=== send_message 被调用 ===");
    println!("session_id: {}", session_id);
    println!("content: {}", content);
    
    // Save user message to database
    let user_msg_id = Uuid::new_v4().to_string();
    {
        let db = state.db.lock().unwrap();
        db.save_message(&user_msg_id, &session_id, "user", &content)
            .map_err(|e| e.to_string())?;
    }
    println!("用户消息已保存到数据库");

    // Get config
    let config = {
        let db = state.db.lock().unwrap();
        db.get_config().map_err(|e| e.to_string())?
    };

    let config = config.ok_or_else(|| "请先配置API设置".to_string())?;
    println!("配置已加载: model={}, base_url={}", config.model, config.base_url);

    // Get conversation history
    let messages = {
        let db = state.db.lock().unwrap();
        db.get_messages(&session_id).map_err(|e| e.to_string())?
    };

    // Convert to API format
    let api_messages: Vec<ChatMessageRequest> = messages
        .iter()
        .map(|m| ChatMessageRequest {
            role: m.role.clone(),
            content: m.content.clone(),
        })
        .collect();

    // Call OpenAI-compatible API with streaming
    let client = reqwest::Client::new();
    let request_body = ChatRequest {
        model: config.model.clone(),
        messages: api_messages,
        stream: true,
    };

    println!("发送流式请求到: {}/chat/completions", config.base_url);
    
    let response = client
        .post(format!("{}/chat/completions", config.base_url.trim_end_matches('/')))
        .header("Authorization", format!("Bearer {}", config.api_key))
        .header("Content-Type", "application/json")
        .json(&request_body)
        .send()
        .await
        .map_err(|e| format!("请求失败: {}", e))?;

    let status = response.status();
    if !status.is_success() {
        let error_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
        println!("API 错误 ({}): {}", status, error_text);
        return Err(format!("API 请求失败 ({}): {}", status, error_text));
    }

    // Process streaming response
    use tokio::io::{AsyncBufReadExt, BufReader};
    
    let stream = response.bytes_stream();
    let stream = stream.map(|result| {
        result.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
    });
    let reader = tokio_util::io::StreamReader::new(stream);
    let buf_reader = BufReader::new(reader);
    let mut lines = buf_reader.lines();
    
    let mut full_response = String::new();
    println!("开始处理流式响应...");

    while let Ok(Some(line)) = lines.next_line().await {
        if line.is_empty() {
            continue;
        }
        
        if line.starts_with("data: ") {
            let json_str = line.strip_prefix("data: ").unwrap();
            
            if json_str == "[DONE]" {
                println!("收到 [DONE] 标记");
                break;
            }
            
            // 解析 JSON
            match serde_json::from_str::<ChatResponse>(json_str) {
                Ok(parsed) => {
                    if let Some(choice) = parsed.choices.first() {
                        if let Some(delta) = &choice.delta {
                            if let Some(content) = &delta.content {
                                if !content.is_empty() {
                                    println!("收到内容: {}", content);
                                    full_response = merge_overlap(&full_response, content);
                                     
                                    // Emit full snapshot to frontend
                                    let _ = app.emit("stream-chunk", StreamChunk {
                                        content: full_response.clone(),
                                    });
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    println!("JSON 解析失败: {} - 原文: {}", e, json_str);
                }
            }
        }
    }

    println!("收到完整响应: {}", full_response);

    // Save assistant message to database
    let assistant_msg_id = Uuid::new_v4().to_string();
    {
        let db = state.db.lock().unwrap();
        db.save_message(&assistant_msg_id, &session_id, "assistant", &full_response)
            .map_err(|e| e.to_string())?;
    }
    
    println!("助手消息已保存，返回响应");
    Ok(full_response)
}

#[tauri::command]
fn create_todo(state: State<AppState>, title: String, description: Option<String>, priority: String, due_date: Option<String>) -> Result<TodoItem, String> {
    let db = state.db.lock().unwrap();
    let id = Uuid::new_v4().to_string();
    db.create_todo(&id, &title, description.as_deref(), &priority, due_date.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_todos(state: State<AppState>, status: Option<String>) -> Result<Vec<TodoItem>, String> {
    let db = state.db.lock().unwrap();
    db.list_todos(status.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn update_todo_status(state: State<AppState>, id: String, status: String) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.update_todo_status(&id, &status)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_todo(state: State<AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    db.delete_todo(&id)
        .map_err(|e| e.to_string())
}


fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let app_dir = app.path().app_data_dir()
                .expect("Failed to get app data dir");
            
            std::fs::create_dir_all(&app_dir).expect("Failed to create app data dir");
            
            let db_path = app_dir.join("smarttodo.db");
            let db = Database::new(db_path).expect("Failed to initialize database");

            app.manage(AppState {
                db: Mutex::new(db),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            save_config,
            get_config,
            create_session,
            get_session,
            list_sessions,
            get_messages,
            send_message,
            create_todo,
            list_todos,
            update_todo_status,
            delete_todo,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
