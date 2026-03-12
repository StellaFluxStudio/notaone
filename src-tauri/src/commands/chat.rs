use futures::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashSet;
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

use crate::database::{ChatMessage, ChatSession};
use crate::skills::{parse_skill_markdown, skill_body};
use crate::state::AppState;
use crate::workspace::skills_dir;

const MAX_TOOL_ITERATIONS: usize = 12;

#[derive(Serialize, Clone)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ApiMessage>,
    pub stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<ToolDefinition>>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ApiMessage {
    pub role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub function: ToolFunctionCall,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ToolFunctionCall {
    pub name: String,
    pub arguments: String,
}

#[derive(Serialize, Clone)]
pub struct ToolDefinition {
    #[serde(rename = "type")]
    pub kind: String,
    pub function: ToolFunctionDefinition,
}

#[derive(Serialize, Clone)]
pub struct ToolFunctionDefinition {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

#[derive(Deserialize)]
pub struct ChatResponse {
    pub choices: Vec<ChatChoice>,
}

#[derive(Deserialize)]
pub struct ChatChoice {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<ApiMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delta: Option<DeltaContent>,
}

#[derive(Deserialize)]
pub struct DeltaContent {
    #[serde(default)]
    pub content: Option<String>,
}

#[derive(Clone, Serialize)]
pub struct StreamChunk {
    pub content: String,
}

fn merge_overlap(existing: &str, incoming: &str) -> String {
    if incoming.is_empty() {
        return existing.to_string();
    }
    let incoming_chars: Vec<char> = incoming.chars().collect();
    let max_overlap = existing.chars().count().min(incoming_chars.len());
    for i in (1..=max_overlap).rev() {
        let suffix: String = incoming_chars[..i].iter().collect();
        if existing.ends_with(&suffix) {
            let mut merged = existing.to_string();
            merged.push_str(&incoming_chars[i..].iter().collect::<String>());
            return merged;
        }
    }
    let mut merged = existing.to_string();
    merged.push_str(incoming);
    merged
}

fn build_skill_context(workspace: &std::path::Path) -> (String, HashSet<String>) {
    let base_dir = skills_dir(workspace);
    if !base_dir.exists() {
        return (String::new(), HashSet::new());
    }

    let mut prompt_parts: Vec<String> = Vec::new();
    let mut enabled_tools: HashSet<String> = HashSet::new();

    if let Ok(entries) = std::fs::read_dir(&base_dir) {
        let mut paths: Vec<_> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
        paths.sort();

        for path in paths {
            let skill_file = if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("md") {
                path
            } else {
                let nested = path.join("SKILL.md");
                if nested.exists() { nested } else { continue }
            };

            let Ok(content) = std::fs::read_to_string(&skill_file) else { continue };
            let item = parse_skill_markdown(&content, "unknown");
            if item.disable_model_invocation {
                continue;
            }

            for tool in item.tools {
                enabled_tools.insert(tool);
            }

            let body = skill_body(&content).trim();
            if !body.is_empty() {
                prompt_parts.push(format!("## Skill: {}\n{}", item.name, body));
            }
        }
    }

    (prompt_parts.join("\n\n---\n\n"), enabled_tools)
}

fn tool_definitions(enabled: &HashSet<String>) -> Vec<ToolDefinition> {
    let mut defs = Vec::new();

    if enabled.contains("todo_create") {
        defs.push(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "todo_create".to_string(),
                description: "创建一个 TODO 任务".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "title": { "type": "string" },
                        "description": { "type": "string" },
                        "priority": { "type": "string", "enum": ["low", "medium", "high"] },
                        "scope": { "type": "string", "enum": ["short_term", "long_term"] },
                        "due_date": { "type": "string" }
                    },
                    "required": ["title"],
                    "additionalProperties": false
                }),
            },
        });
    }

    if enabled.contains("todo_list") {
        defs.push(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "todo_list".to_string(),
                description: "列出 TODO 任务，可按状态和周期过滤".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "status": { "type": "string", "enum": ["pending", "in_progress", "completed", "cancelled"] },
                        "scope": { "type": "string", "enum": ["short_term", "long_term"] }
                    },
                    "additionalProperties": false
                }),
            },
        });
    }

    if enabled.contains("todo_update_status") {
        defs.push(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "todo_update_status".to_string(),
                description: "更新 TODO 状态".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "id": { "type": "string" },
                        "status": { "type": "string", "enum": ["pending", "in_progress", "completed", "cancelled"] }
                    },
                    "required": ["id", "status"],
                    "additionalProperties": false
                }),
            },
        });
    }

    if enabled.contains("todo_update") {
        defs.push(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "todo_update".to_string(),
                description: "更新 TODO 内容字段".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "id": { "type": "string" },
                        "title": { "type": "string" },
                        "description": { "type": "string" },
                        "priority": { "type": "string", "enum": ["low", "medium", "high"] },
                        "scope": { "type": "string", "enum": ["short_term", "long_term"] },
                        "due_date": { "type": "string" }
                    },
                    "required": ["id"],
                    "additionalProperties": false
                }),
            },
        });
    }

    if enabled.contains("todo_delete") {
        defs.push(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "todo_delete".to_string(),
                description: "删除 TODO 任务".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "id": { "type": "string" }
                    },
                    "required": ["id"],
                    "additionalProperties": false
                }),
            },
        });
    }

    defs
}

async fn call_chat_non_stream(
    client: &reqwest::Client,
    base_url: &str,
    api_key: &str,
    model: &str,
    messages: &[ApiMessage],
    tools: &[ToolDefinition],
) -> Result<ApiMessage, String> {
    let request_body = ChatRequest {
        model: model.to_string(),
        messages: messages.to_vec(),
        stream: false,
        tools: if tools.is_empty() { None } else { Some(tools.to_vec()) },
    };

    let response = client
        .post(format!("{}/chat/completions", base_url.trim_end_matches('/')))
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&request_body)
        .send()
        .await
        .map_err(|e| format!("网络请求失败: {}", e))?;

    let status = response.status();
    if !status.is_success() {
        let err = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
        return Err(format!("API 错误 ({}): {}", status, err));
    }

    let body: ChatResponse = response
        .json()
        .await
        .map_err(|e| format!("解析模型响应失败: {}", e))?;

    let assistant = body
        .choices
        .first()
        .and_then(|c| c.message.clone())
        .ok_or_else(|| "模型未返回 assistant message".to_string())?;

    Ok(assistant)
}

async fn call_chat_stream_final(
    app: &AppHandle,
    client: &reqwest::Client,
    base_url: &str,
    api_key: &str,
    model: &str,
    messages: &[ApiMessage],
) -> Result<String, String> {
    let request_body = ChatRequest {
        model: model.to_string(),
        messages: messages.to_vec(),
        stream: true,
        tools: None,
    };

    let response = client
        .post(format!("{}/chat/completions", base_url.trim_end_matches('/')))
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&request_body)
        .send()
        .await
        .map_err(|e| format!("网络请求失败: {}", e))?;

    let status = response.status();
    if !status.is_success() {
        let err = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
        return Err(format!("API 错误 ({}): {}", status, err));
    }

    use tokio::io::{AsyncBufReadExt, BufReader};
    let stream = response
        .bytes_stream()
        .map(|result| result.map_err(|e| std::io::Error::other(e.to_string())));
    let reader = BufReader::new(tokio_util::io::StreamReader::new(stream));
    let mut lines = reader.lines();
    let mut full_response = String::new();

    while let Ok(Some(line)) = lines.next_line().await {
        if line.is_empty() {
            continue;
        }
        let Some(json_str) = line.strip_prefix("data: ") else {
            continue;
        };
        if json_str == "[DONE]" {
            break;
        }

        if let Ok(parsed) = serde_json::from_str::<ChatResponse>(json_str) {
            if let Some(choice) = parsed.choices.first() {
                if let Some(delta) = &choice.delta {
                    if let Some(chunk) = &delta.content {
                        if !chunk.is_empty() {
                            full_response = merge_overlap(&full_response, chunk);
                            let _ = app.emit(
                                "stream-chunk",
                                StreamChunk {
                                    content: full_response.clone(),
                                },
                            );
                        }
                    }
                }
            }
        }
    }

    Ok(full_response)
}

fn arg_string(args: &Value, key: &str) -> Option<String> {
    args.get(key).and_then(|v| v.as_str()).map(|s| s.to_string())
}

fn validate_priority(raw: Option<String>) -> Result<String, String> {
    let value = raw.unwrap_or_else(|| "medium".to_string());
    match value.as_str() {
        "low" | "medium" | "high" => Ok(value),
        _ => Err(format!("非法 priority: {}", value)),
    }
}

fn validate_scope(raw: Option<String>) -> Result<String, String> {
    let value = raw.unwrap_or_else(|| "short_term".to_string());
    match value.as_str() {
        "short_term" | "long_term" => Ok(value),
        _ => Err(format!("非法 scope: {}", value)),
    }
}

fn validate_status(raw: Option<String>) -> Result<String, String> {
    let value = raw.ok_or_else(|| "缺少 status".to_string())?;
    match value.as_str() {
        "pending" | "in_progress" | "completed" | "cancelled" => Ok(value),
        _ => Err(format!("非法 status: {}", value)),
    }
}

async fn execute_tool_call(
    app: &AppHandle,
    state: &State<'_, AppState>,
    tool_call: &ToolCall,
) -> Result<Value, String> {
    let args: Value = serde_json::from_str(&tool_call.function.arguments).unwrap_or_else(|_| json!({}));
    let name = tool_call.function.name.as_str();

    match name {
        "todo_create" => {
            let title = arg_string(&args, "title").ok_or_else(|| "todo_create 缺少 title".to_string())?;
            let description = arg_string(&args, "description");
            let priority = validate_priority(arg_string(&args, "priority"))?;
            let scope = validate_scope(arg_string(&args, "scope"))?;
            let due_date = arg_string(&args, "due_date");

            let todo = {
                let db = state.db.lock().unwrap();
                let id = Uuid::new_v4().to_string();
                db.create_todo(
                    &id,
                    &title,
                    description.as_deref(),
                    &priority,
                    &scope,
                    due_date.as_deref(),
                )
                .map_err(|e| e.to_string())?
            };

            let _ = app.emit("todo-changed", json!({ "action": "created", "id": todo.id }));
            Ok(json!({ "ok": true, "todo": todo }))
        }
        "todo_list" => {
            let status = if args.get("status").is_some() {
                Some(validate_status(arg_string(&args, "status"))?)
            } else {
                None
            };
            let scope = if args.get("scope").is_some() {
                Some(validate_scope(arg_string(&args, "scope"))?)
            } else {
                None
            };

            let todos = {
                let db = state.db.lock().unwrap();
                db.list_todos(status.as_deref(), scope.as_deref())
                    .map_err(|e| e.to_string())?
            };

            Ok(json!({ "ok": true, "count": todos.len(), "todos": todos }))
        }
        "todo_update_status" => {
            let id = arg_string(&args, "id").ok_or_else(|| "todo_update_status 缺少 id".to_string())?;
            let status = validate_status(arg_string(&args, "status"))?;

            {
                let db = state.db.lock().unwrap();
                db.update_todo_status(&id, &status).map_err(|e| e.to_string())?;
            }

            let _ = app.emit("todo-changed", json!({ "action": "status_updated", "id": id }));
            Ok(json!({ "ok": true }))
        }
        "todo_update" => {
            let id = arg_string(&args, "id").ok_or_else(|| "todo_update 缺少 id".to_string())?;
            let title = arg_string(&args, "title");
            let description = arg_string(&args, "description");
            let priority = if args.get("priority").is_some() {
                Some(validate_priority(arg_string(&args, "priority"))?)
            } else {
                None
            };
            let scope = if args.get("scope").is_some() {
                Some(validate_scope(arg_string(&args, "scope"))?)
            } else {
                None
            };
            let due_date = arg_string(&args, "due_date");

            let todo = {
                let db = state.db.lock().unwrap();
                db.update_todo(
                    &id,
                    title.as_deref(),
                    description.as_deref(),
                    priority.as_deref(),
                    scope.as_deref(),
                    due_date.as_deref(),
                )
                .map_err(|e| e.to_string())?
            };

            let _ = app.emit("todo-changed", json!({ "action": "updated", "id": todo.id }));
            Ok(json!({ "ok": true, "todo": todo }))
        }
        "todo_delete" => {
            let id = arg_string(&args, "id").ok_or_else(|| "todo_delete 缺少 id".to_string())?;

            {
                let db = state.db.lock().unwrap();
                db.delete_todo(&id).map_err(|e| e.to_string())?;
            }

            let _ = app.emit("todo-changed", json!({ "action": "deleted", "id": id }));
            Ok(json!({ "ok": true }))
        }
        _ => Err(format!("未知工具: {}", name)),
    }
}

#[tauri::command]
pub async fn create_session(state: State<'_, AppState>, title: String) -> Result<ChatSession, String> {
    let db = state.db.lock().unwrap();
    let id = Uuid::new_v4().to_string();
    db.create_session(&id, &title).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_session(state: State<'_, AppState>, id: String) -> Result<Option<ChatSession>, String> {
    let db = state.db.lock().unwrap();
    db.get_session(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn list_sessions(state: State<'_, AppState>) -> Result<Vec<ChatSession>, String> {
    let db = state.db.lock().unwrap();
    db.list_sessions().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_messages(state: State<'_, AppState>, session_id: String) -> Result<Vec<ChatMessage>, String> {
    let db = state.db.lock().unwrap();
    db.get_messages(&session_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn send_message(
    app: AppHandle,
    state: State<'_, AppState>,
    session_id: String,
    content: String,
) -> Result<String, String> {
    let user_msg_id = Uuid::new_v4().to_string();
    {
        let db = state.db.lock().unwrap();
        db.save_message(&user_msg_id, &session_id, "user", &content)
            .map_err(|e| e.to_string())?;
    }

    let config = {
        let db = state.db.lock().unwrap();
        db.get_config().map_err(|e| e.to_string())?
    }
    .ok_or_else(|| "请先在「设置」页面填写 API Base URL、Model 和 API Key，然后保存。".to_string())?;

    let workspace = state.workspace_dir.lock().unwrap().clone();
    let (system_prompt, enabled_tool_names) = build_skill_context(&workspace);
    let tools = tool_definitions(&enabled_tool_names);

    let history = {
        let db = state.db.lock().unwrap();
        db.get_messages(&session_id).map_err(|e| e.to_string())?
    };

    let mut api_messages: Vec<ApiMessage> = Vec::new();
    if !system_prompt.is_empty() {
        api_messages.push(ApiMessage {
            role: "system".to_string(),
            content: Some(system_prompt),
            tool_call_id: None,
            tool_calls: None,
        });
    }

    for m in history {
        api_messages.push(ApiMessage {
            role: m.role,
            content: Some(m.content),
            tool_call_id: None,
            tool_calls: None,
        });
    }

    let client = reqwest::Client::new();
    let mut ready_for_final_answer = false;

    for _ in 0..MAX_TOOL_ITERATIONS {
        let assistant = call_chat_non_stream(
            &client,
            &config.base_url,
            &config.api_key,
            &config.model,
            &api_messages,
            &tools,
        )
        .await?;

        let tool_calls = assistant.tool_calls.clone().unwrap_or_default();
        if tool_calls.is_empty() {
            ready_for_final_answer = true;
            break;
        }

        api_messages.push(ApiMessage {
            role: "assistant".to_string(),
            content: assistant.content,
            tool_call_id: None,
            tool_calls: Some(tool_calls.clone()),
        });

        for tool_call in tool_calls {
            let output = execute_tool_call(&app, &state, &tool_call).await;
            let tool_result_str = match output {
                Ok(v) => serde_json::to_string(&v).unwrap_or_else(|_| "{}".to_string()),
                Err(err) => serde_json::to_string(&json!({ "ok": false, "error": err }))
                    .unwrap_or_else(|_| "{\"ok\":false}".to_string()),
            };

            api_messages.push(ApiMessage {
                role: "tool".to_string(),
                content: Some(tool_result_str),
                tool_call_id: Some(tool_call.id),
                tool_calls: None,
            });
        }
    }

    if !ready_for_final_answer {
        return Err("工具调用迭代次数超限，请简化请求后重试。".to_string());
    }

    api_messages.push(ApiMessage {
        role: "system".to_string(),
        content: Some("请基于当前上下文和工具执行结果，给出最终中文回复；不要再调用任何工具。".to_string()),
        tool_call_id: None,
        tool_calls: None,
    });

    let final_response = call_chat_stream_final(
        &app,
        &client,
        &config.base_url,
        &config.api_key,
        &config.model,
        &api_messages,
    )
    .await?;

    {
        let db = state.db.lock().unwrap();
        let assistant_msg_id = Uuid::new_v4().to_string();
        db.save_message(&assistant_msg_id, &session_id, "assistant", &final_response)
            .map_err(|e| e.to_string())?;
    }

    Ok(final_response)
}
