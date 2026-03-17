use futures::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

use crate::database::{ChatMessage, ChatSession};
use crate::skills::{parse_skill_markdown, skill_body};
use crate::state::AppState;
use crate::workspace::skills_dir;
use crate::api_adapter::{get_adapter, UnifiedMessage, UnifiedToolCall, UnifiedToolDefinition};

const MAX_TOOL_ITERATIONS: usize = 12;
const FINAL_READY_TOKEN: &str = "FINAL_READY";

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
    #[serde(default)]
    pub reasoning_content: Option<String>,
    #[serde(default)]
    pub reasoning: Option<String>,
    #[serde(default)]
    pub thinking: Option<String>,
}

#[derive(Clone, Serialize)]
pub struct StreamChunk {
    pub content: String,
    pub session_id: String,
}

#[derive(Clone, Serialize)]
pub struct StreamReasoning {
    pub content: String,
    pub session_id: String,
}

// Conversion functions between ApiMessage and UnifiedMessage
fn api_message_to_unified(msg: &ApiMessage) -> UnifiedMessage {
    UnifiedMessage {
        role: msg.role.clone(),
        content: msg.content.clone(),
        reasoning: None, // ApiMessage doesn't have reasoning field
        tool_calls: msg.tool_calls.as_ref().map(|calls| {
            calls
                .iter()
                .map(|tc| UnifiedToolCall {
                    id: tc.id.clone(),
                    name: tc.function.name.clone(),
                    arguments: tc.function.arguments.clone(),
                })
                .collect()
        }),
        tool_call_id: msg.tool_call_id.clone(),
    }
}

fn unified_to_api_message(msg: &UnifiedMessage) -> ApiMessage {
    // Note: reasoning is handled separately in chat flow, not stored in ApiMessage
    ApiMessage {
        role: msg.role.clone(),
        content: msg.content.clone(),
        tool_call_id: msg.tool_call_id.clone(),
        tool_calls: msg.tool_calls.as_ref().map(|calls| {
            calls
                .iter()
                .map(|tc| ToolCall {
                    id: tc.id.clone(),
                    kind: "function".to_string(),
                    function: ToolFunctionCall {
                        name: tc.name.clone(),
                        arguments: tc.arguments.clone(),
                    },
                })
                .collect()
        }),
    }
}

fn tool_definition_to_unified(tool: &ToolDefinition) -> UnifiedToolDefinition {
    UnifiedToolDefinition {
        name: tool.function.name.clone(),
        description: tool.function.description.clone(),
        parameters: tool.function.parameters.clone(),
    }
}

fn save_chat_message(
    state: &State<'_, AppState>,
    session_id: &str,
    role: &str,
    content: &str,
) -> Result<(), String> {
    let db = state.db.lock().unwrap();
    let id = Uuid::new_v4().to_string();
    db.save_message(&id, session_id, role, content)
        .map_err(|e| e.to_string())?;
    Ok(())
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

fn list_available_skills(workspace: &std::path::Path) -> Vec<Value> {
    let base_dir = skills_dir(workspace);
    if !base_dir.exists() {
        return Vec::new();
    }

    let mut skills = Vec::new();

    if let Ok(entries) = std::fs::read_dir(&base_dir) {
        let mut paths: Vec<_> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
        paths.sort();

        for path in paths {
            let skill_file = if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("md") {
                path.clone()
            } else {
                let nested = path.join("SKILL.md");
                if nested.exists() { nested } else { continue }
            };

            let Ok(content) = std::fs::read_to_string(&skill_file) else { continue };
            let item = parse_skill_markdown(&content, "unknown");
            
            let skill_name = if path.is_file() {
                path.file_stem().and_then(|s| s.to_str()).unwrap_or("unknown").to_string()
            } else {
                path.file_name().and_then(|s| s.to_str()).unwrap_or("unknown").to_string()
            };

            skills.push(json!({
                "name": skill_name,
                "description": item.description,
                "tools": item.tools,
                "disable_model_invocation": item.disable_model_invocation
            }));
        }
    }

    skills
}

fn load_skill_by_name(workspace: &std::path::Path, skill_name: &str) -> Result<(String, Vec<String>), String> {
    let base_dir = skills_dir(workspace);
    let skill_file = base_dir.join(skill_name).join("SKILL.md");
    
    if !skill_file.exists() {
        let alt_file = base_dir.join(format!("{}.md", skill_name));
        if !alt_file.exists() {
            return Err(format!("Skill '{}' not found", skill_name));
        }
        return load_skill_from_file(&alt_file);
    }
    
    load_skill_from_file(&skill_file)
}

fn load_skill_from_file(path: &std::path::Path) -> Result<(String, Vec<String>), String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read skill file: {}", e))?;
    
    let item = parse_skill_markdown(&content, "unknown");
    
    if item.disable_model_invocation {
        return Err("This skill has model invocation disabled".to_string());
    }
    
    let body = skill_body(&content).trim().to_string();
    
    Ok((body, item.tools))
}

fn base_tool_definitions() -> Vec<ToolDefinition> {
    vec![
        ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "skill_list".to_string(),
                description: "List all available skills in the workspace".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {},
                    "additionalProperties": false
                }),
            },
        },
        ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "skill_load".to_string(),
                description: "Load a specific skill by name to activate its tools and instructions".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "skill_name": { "type": "string", "description": "The name of the skill to load" }
                    },
                    "required": ["skill_name"],
                    "additionalProperties": false
                }),
            },
        },
    ]
}

fn register_tool_if_missing(tools: &mut Vec<ToolDefinition>, tool_name: &str) {
    if tools.iter().any(|tool| tool.function.name == tool_name) {
        return;
    }

    if let Some(tool_def) = get_tool_definition(tool_name) {
        tools.push(tool_def);
    }
}

fn extract_loaded_skill_name(content: &str) -> Option<String> {
    content
        .strip_prefix("Loaded skill: ")
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn restore_session_skills(
    workspace: &std::path::Path,
    history: &[ChatMessage],
    tools: &mut Vec<ToolDefinition>,
) -> (Option<String>, Vec<String>) {
    // Single-active mode: only restore the LAST activated skill
    let mut last_active_skill: Option<String> = None;

    for message in history {
        if message.role != "meta_skill" {
            continue;
        }

        if let Some(skill_name) = extract_loaded_skill_name(&message.content) {
            last_active_skill = Some(skill_name);
        }
    }

    let Some(skill_name) = last_active_skill else {
        return (None, Vec::new());
    };

    match load_skill_by_name(workspace, &skill_name) {
        Ok((body, skill_tools)) => {
            let mut skill_prompts = Vec::new();

            if !body.trim().is_empty() {
                skill_prompts.push(format!("## Skill: {}\n{}", skill_name, body));
            }

            for tool_name in skill_tools {
                register_tool_if_missing(tools, &tool_name);
            }

            (Some(skill_name), skill_prompts)
        }
        Err(err) => {
            eprintln!("DEBUG: Failed to restore skill '{}': {}", skill_name, err);
            (None, Vec::new())
        }
    }
}

fn get_tool_definition(tool_name: &str) -> Option<ToolDefinition> {
    match tool_name {
        "todo_create" => Some(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "todo_create".to_string(),
                description: "创建一个 TODO 任务，可以是独立任务或子任务".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "title": { "type": "string", "description": "任务标题" },
                        "description": { "type": "string", "description": "任务描述" },
                        "priority": { "type": "string", "enum": ["low", "medium", "high"], "description": "优先级" },
                        "scope": { "type": "string", "enum": ["short_term", "long_term"], "description": "短期或长期任务" },
                        "due_date": { "type": "string", "description": "截止日期" },
                        "parent_id": { "type": "string", "description": "父任务ID，如果是子任务则填写" },
                        "weight": { "type": "integer", "description": "权重，用于计算父任务进度，默认为1" },
                        "tags": { "type": "array", "items": { "type": "string" }, "description": "标签列表，如 [\"工作\", \"紧急\"]" }
                    },
                    "required": ["title"],
                    "additionalProperties": false
                }),
            },
        }),
        "todo_list" => Some(ToolDefinition {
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
        }),
        "todo_update_status" => Some(ToolDefinition {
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
        }),
        "todo_update" => Some(ToolDefinition {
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
                        "due_date": { "type": "string" },
                        "tags": { "type": "array", "items": { "type": "string" }, "description": "标签列表" }
                    },
                    "required": ["id"],
                    "additionalProperties": false
                }),
            },
        }),
        "todo_delete" => Some(ToolDefinition {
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
        }),
        "file_read" => Some(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "file_read".to_string(),
                description: "读取工作区 .pi 目录下的文件内容".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "path": { "type": "string", "description": "相对于 .pi 目录的文件路径，如 'master.md' 或 'me.md'" }
                    },
                    "required": ["path"],
                    "additionalProperties": false
                }),
            },
        }),
        "file_write" => Some(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "file_write".to_string(),
                description: "写入内容到工作区 .pi 目录下的文件（完全覆盖）".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "path": { "type": "string", "description": "相对于 .pi 目录的文件路径" },
                        "content": { "type": "string", "description": "要写入的内容" }
                    },
                    "required": ["path", "content"],
                    "additionalProperties": false
                }),
            },
        }),
        "file_append" => Some(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "file_append".to_string(),
                description: "追加内容到工作区 .pi 目录下的文件末尾".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "path": { "type": "string", "description": "相对于 .pi 目录的文件路径" },
                        "content": { "type": "string", "description": "要追加的内容" }
                    },
                    "required": ["path", "content"],
                    "additionalProperties": false
                }),
            },
        }),
        "create_folder" => Some(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "create_folder".to_string(),
                description: "创建笔记文件夹".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "name": { "type": "string", "description": "文件夹名称" },
                        "parent_id": { "type": "string", "description": "父文件夹 ID，可选" }
                    },
                    "required": ["name"],
                    "additionalProperties": false
                }),
            },
        }),
        "list_folders" => Some(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "list_folders".to_string(),
                description: "列出所有笔记文件夹".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {},
                    "additionalProperties": false
                }),
            },
        }),
        "create_note" => Some(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "create_note".to_string(),
                description: "创建一条 Markdown 笔记".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "title": { "type": "string", "description": "笔记标题" },
                        "content": { "type": "string", "description": "Markdown 内容" },
                        "folder_id": { "type": "string", "description": "文件夹 ID，可选" },
                        "tags": { "type": "array", "items": { "type": "string" }, "description": "标签列表，可选" }
                    },
                    "required": ["title", "content"],
                    "additionalProperties": false
                }),
            },
        }),
        "list_notes" => Some(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "list_notes".to_string(),
                description: "列出笔记元数据，可按文件夹和标签过滤".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "folder_id": { "type": "string", "description": "文件夹 ID，可选" },
                        "tags": { 
                            "type": "array", 
                            "items": { "type": "string" },
                            "description": "标签列表，可选。笔记必须包含所有指定的标签" 
                        }
                    },
                    "additionalProperties": false
                }),
            },
        }),
        "get_note" => Some(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "get_note".to_string(),
                description: "获取单条笔记及其内容".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "id": { "type": "string", "description": "笔记 ID" }
                    },
                    "required": ["id"],
                    "additionalProperties": false
                }),
            },
        }),
        "update_note" => Some(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "update_note".to_string(),
                description: "更新笔记的标题、内容、文件夹或标签".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "id": { "type": "string", "description": "笔记 ID" },
                        "title": { "type": "string", "description": "新标题，可选" },
                        "content": { "type": "string", "description": "新内容，可选" },
                        "folder_id": { "type": "string", "description": "新文件夹 ID，可选" },
                        "tags": { "type": "array", "items": { "type": "string" }, "description": "标签列表，可选" }
                    },
                    "required": ["id"],
                    "additionalProperties": false
                }),
            },
        }),
        "delete_note" => Some(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "delete_note".to_string(),
                description: "删除笔记及其文件".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "id": { "type": "string", "description": "笔记 ID" }
                    },
                    "required": ["id"],
                    "additionalProperties": false
                }),
            },
        }),
        "search_notes" => Some(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "search_notes".to_string(),
                description: "全文搜索笔记内容，支持中英文关键词".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "query": { "type": "string", "description": "搜索关键词，支持多个词（空格分隔）" },
                        "limit": { "type": "number", "description": "返回结果数量限制，默认 20" }
                    },
                    "required": ["query"],
                    "additionalProperties": false
                }),
            },
        }),
        "webfetch" => Some(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "webfetch".to_string(),
                description: "从指定 URL 获取网页内容".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "url": { "type": "string", "description": "完整的 URL 地址" },
                        "format": { "type": "string", "description": "返回格式：html、text、markdown（默认 markdown）", "enum": ["html", "text", "markdown"] }
                    },
                    "required": ["url"],
                    "additionalProperties": false
                }),
            },
        }),
        "bocha_search" => Some(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "bocha_search".to_string(),
                description: "使用博查 AI 搜索引擎从全网搜索网页、图片信息".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "query": { "type": "string", "description": "搜索关键词或问题" },
                        "count": { "type": "number", "description": "返回结果数量，1-50，默认 10" },
                        "summary": { "type": "boolean", "description": "是否显示文本摘要，默认 true" },
                        "freshness": { "type": "string", "description": "时间范围：noLimit（默认）、oneDay、oneWeek、oneMonth、oneYear", "enum": ["noLimit", "oneDay", "oneWeek", "oneMonth", "oneYear"] }
                    },
                    "required": ["query"],
                    "additionalProperties": false
                }),
            },
        }),
        "get_current_page_context" => Some(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "get_current_page_context".to_string(),
                description: "获取用户当前正在查看的页面内容和数据，包括待办列表、会话、笔记、代码仓库统计等".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {},
                    "additionalProperties": false
                }),
            },
        }),
        "alarm_create" => Some(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "alarm_create".to_string(),
                description: "创建一个系统闹钟，到点后触发提醒通知".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "title": { "type": "string", "description": "闹钟标题" },
                        "trigger_at": { "type": "string", "description": "RFC3339 格式时间，例如 2026-03-17T20:30:00+08:00" },
                        "minutes_from_now": { "type": "integer", "description": "多少分钟后触发。和 trigger_at 二选一" },
                        "note": { "type": "string", "description": "提醒备注，可选" }
                    },
                    "additionalProperties": false
                }),
            },
        }),
        "alarm_list" => Some(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "alarm_list".to_string(),
                description: "列出闹钟，可按状态过滤".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "status": { "type": "string", "enum": ["pending", "triggered", "cancelled"] }
                    },
                    "additionalProperties": false
                }),
            },
        }),
        "alarm_cancel" => Some(ToolDefinition {
            kind: "function".to_string(),
            function: ToolFunctionDefinition {
                name: "alarm_cancel".to_string(),
                description: "取消尚未触发的闹钟".to_string(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "id": { "type": "string", "description": "闹钟 ID" }
                    },
                    "required": ["id"],
                    "additionalProperties": false
                }),
            },
        }),
        _ => None,
    }
}

async fn call_chat_non_stream(
    client: &reqwest::Client,
    api_type: &str,
    base_url: &str,
    api_key: &str,
    model: &str,
    messages: &[ApiMessage],
    tools: &[ToolDefinition],
) -> Result<(ApiMessage, Option<String>), String> {
    // Get the appropriate adapter
    let adapter = get_adapter(api_type)?;
    
    // Convert to unified format
    let unified_messages: Vec<UnifiedMessage> = messages.iter().map(api_message_to_unified).collect();
    let unified_tools: Vec<UnifiedToolDefinition> = tools.iter().map(tool_definition_to_unified).collect();
    
    // Build request using adapter
    let request_body = adapter.build_request(model, &unified_messages, &unified_tools, false)?;
    
    // Get endpoint and headers from adapter
    let mut endpoint = adapter.get_endpoint(base_url);
    let headers = adapter.build_headers(api_key);
    
    // Special handling for Google Gemini
    if api_type == "google" {
        endpoint = format!("{}/{}:generateContent?key={}", endpoint, model, api_key);
    }
    
    // Build request
    let mut req = client.post(&endpoint);
    for (key, value) in headers {
        req = req.header(key, value);
    }
    
    let response = req
        .json(&request_body)
        .send()
        .await
        .map_err(|e| format!("网络请求失败: {}", e))?;

    let status = response.status();
    if !status.is_success() {
        let err = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
        return Err(format!("API 错误 ({}): {}", status, err));
    }

    let body: Value = response
        .json()
        .await
        .map_err(|e| format!("解析模型响应失败: {}", e))?;

    // Parse response using adapter
    let unified_response = adapter.parse_response(body)?;
    
    // Extract reasoning before converting
    let reasoning = unified_response.reasoning.clone();
    
    // Convert back to ApiMessage
    Ok((unified_to_api_message(&unified_response), reasoning))
}

async fn call_chat_stream_final(
    app: &AppHandle,
    client: &reqwest::Client,
    api_type: &str,
    base_url: &str,
    api_key: &str,
    model: &str,
    messages: &[ApiMessage],
    session_id: &str,
) -> Result<(String, String), String> {
    // Get the appropriate adapter
    let adapter = get_adapter(api_type)?;
    
    // Convert to unified format
    let unified_messages: Vec<UnifiedMessage> = messages.iter().map(api_message_to_unified).collect();
    
    // Build request using adapter
    let request_body = adapter.build_request(model, &unified_messages, &[], true)?;
    
    // Get endpoint and headers from adapter
    let mut endpoint = adapter.get_endpoint(base_url);
    let headers = adapter.build_headers(api_key);
    
    // Special handling for Google Gemini
    if api_type == "google" {
        endpoint = format!("{}/{}:streamGenerateContent?key={}", endpoint, model, api_key);
    }
    
    // Build request
    let mut req = client.post(&endpoint);
    for (key, value) in headers {
        req = req.header(key, value);
    }

    let response = req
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
    let mut full_reasoning = String::new();

    while let Ok(Some(line)) = lines.next_line().await {
        if line.is_empty() {
            continue;
        }
        
        // Use adapter to parse stream chunk
        if let Ok(Some(chunk)) = adapter.parse_stream_chunk(&line) {
            if let Some(reasoning_piece) = chunk.reasoning {
                full_reasoning = merge_overlap(&full_reasoning, &reasoning_piece);
                let _ = app.emit(
                    "stream-reasoning",
                    StreamReasoning {
                        content: full_reasoning.clone(),
                        session_id: session_id.to_string(),
                    },
                );
            }

            if let Some(content_piece) = chunk.content {
                full_response = merge_overlap(&full_response, &content_piece);
                let _ = app.emit("stream-chunk", StreamChunk {
                    content: full_response.clone(),
                    session_id: session_id.to_string(),
                });
            }
        }
    }

    Ok((full_response, full_reasoning))
}

fn build_tool_follow_up_prompt(draft_response: &str) -> String {
    format!(
        "You just drafted the following response for the user:\n\n{}\n\nDo not answer the user normally in this turn. Re-check whether you still need any tool call to fully satisfy the latest user request. If any tool is needed, call it now. Otherwise reply with exactly {}.",
        draft_response,
        FINAL_READY_TOKEN
    )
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

fn optional_string_array(args: &Value, key: &str) -> Option<Vec<String>> {
    args.get(key).and_then(|v| v.as_array()).map(|arr| {
        arr.iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect()
    })
}

async fn execute_tool_call(
    app: &AppHandle,
    state: &State<'_, AppState>,
    tool_call: &ToolCall,
    workspace: &std::path::Path,
) -> Result<Value, String> {
    let args: Value = serde_json::from_str(&tool_call.function.arguments).unwrap_or_else(|_| json!({}));
    let name = tool_call.function.name.as_str();

    match name {
        "skill_list" => {
            let skills = list_available_skills(workspace);
            Ok(json!({ "ok": true, "skills": skills }))
        }
        "skill_load" => {
            let skill_name = arg_string(&args, "skill_name")
                .ok_or_else(|| "skill_load requires skill_name parameter".to_string())?;
            
            let (body, tools) = load_skill_by_name(workspace, &skill_name)?;
            
            Ok(json!({
                "ok": true,
                "skill_name": skill_name,
                "body": body,
                "tools": tools
            }))
        }
        "todo_create" => {
            let title = arg_string(&args, "title").ok_or_else(|| "todo_create 缺少 title".to_string())?;
            let description = arg_string(&args, "description");
            let priority = validate_priority(arg_string(&args, "priority"))?;
            let scope = validate_scope(arg_string(&args, "scope"))?;
            let due_date = arg_string(&args, "due_date");
            let parent_id = arg_string(&args, "parent_id");
            let weight = args.get("weight").and_then(|v| v.as_i64()).unwrap_or(1);
            let tags = args.get("tags").and_then(|v| v.as_array())
                .map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect());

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
                    parent_id.as_deref(),
                    weight,
                    tags,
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
            let tags = args.get("tags").and_then(|v| v.as_array())
                .map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect());

            let todo = {
                let db = state.db.lock().unwrap();
                db.update_todo(
                    &id,
                    title.as_deref(),
                    description.as_deref(),
                    priority.as_deref(),
                    scope.as_deref(),
                    due_date.as_deref(),
                    tags,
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
        "file_read" => {
            let path = arg_string(&args, "path").ok_or_else(|| "file_read 缺少 path".to_string())?;
            
            let workspace = state.workspace_dir.lock().unwrap().clone();
            let file_path = workspace.join(".pi").join(&path);
            
            if !file_path.exists() {
                return Ok(json!({
                    "ok": true,
                    "exists": false,
                    "content": "",
                    "message": "文件不存在"
                }));
            }
            
            let content = std::fs::read_to_string(&file_path)
                .map_err(|e| format!("读取文件失败: {}", e))?;
            
            Ok(json!({
                "ok": true,
                "exists": true,
                "content": content,
                "path": file_path.to_string_lossy()
            }))
        }
        "file_write" => {
            let path = arg_string(&args, "path").ok_or_else(|| "file_write 缺少 path".to_string())?;
            let content = arg_string(&args, "content").ok_or_else(|| "file_write 缺少 content".to_string())?;
            
            let workspace = state.workspace_dir.lock().unwrap().clone();
            let file_path = workspace.join(".pi").join(&path);
            
            if let Some(parent) = file_path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("创建目录失败: {}", e))?;
            }
            
            std::fs::write(&file_path, &content)
                .map_err(|e| format!("写入文件失败: {}", e))?;
            
            Ok(json!({
                "ok": true,
                "path": file_path.to_string_lossy(),
                "bytes_written": content.len()
            }))
        }
        "file_append" => {
            let path = arg_string(&args, "path").ok_or_else(|| "file_append 缺少 path".to_string())?;
            let content = arg_string(&args, "content").ok_or_else(|| "file_append 缺少 content".to_string())?;
            
            let workspace = state.workspace_dir.lock().unwrap().clone();
            let file_path = workspace.join(".pi").join(&path);
            
            if let Some(parent) = file_path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("创建目录失败: {}", e))?;
            }
            
            let mut existing = if file_path.exists() {
                std::fs::read_to_string(&file_path)
                    .map_err(|e| format!("读取文件失败: {}", e))?
            } else {
                String::new()
            };
            
            if !existing.is_empty() && !existing.ends_with('\n') {
                existing.push('\n');
            }
            existing.push_str(&content);
            
            std::fs::write(&file_path, &existing)
                .map_err(|e| format!("写入文件失败: {}", e))?;
            
            Ok(json!({
                "ok": true,
                "path": file_path.to_string_lossy(),
                "total_bytes": existing.len()
            }))
        }
        "create_folder" => {
            let name = arg_string(&args, "name").ok_or_else(|| "create_folder 缺少 name".to_string())?;
            let parent_id = arg_string(&args, "parent_id");

            let folder = {
                let db = state.db.lock().unwrap();
                let id = Uuid::new_v4().to_string();
                db.create_folder(&id, &name, parent_id.as_deref())
                    .map_err(|e| e.to_string())?
            };

            let _ = app.emit("note-changed", json!({ "action": "folder_created", "id": folder.id.clone() }));
            Ok(json!({ "ok": true, "folder": folder }))
        }
        "list_folders" => {
            let folders = {
                let db = state.db.lock().unwrap();
                db.list_folders().map_err(|e| e.to_string())?
            };

            Ok(json!({ "ok": true, "count": folders.len(), "folders": folders }))
        }
        "create_note" => {
            let title = arg_string(&args, "title").ok_or_else(|| "create_note 缺少 title".to_string())?;
            let content = arg_string(&args, "content").ok_or_else(|| "create_note 缺少 content".to_string())?;
            let folder_id = arg_string(&args, "folder_id");
            let tags = optional_string_array(&args, "tags");

            let note = {
                let id = Uuid::new_v4().to_string();
                let file_name = format!("{}.md", id);
                let file_path = format!("notes/{}", file_name);

                let full_path = workspace.join(".pi").join(&file_path);
                if let Some(parent) = full_path.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("创建目录失败: {}", e))?;
                }
                std::fs::write(&full_path, &content)
                    .map_err(|e| format!("写入笔记文件失败: {}", e))?;

                let db = state.db.lock().unwrap();
                let note = db.create_note(&id, &title, &file_path, folder_id.as_deref(), tags.clone())
                    .map_err(|e| e.to_string())?;
                
                // Index content for full-text search
                db.index_note_content(&id, &title, &content, tags.as_ref())
                    .map_err(|e| e.to_string())?;
                
                note
            };

            let _ = app.emit("note-changed", json!({ "action": "created", "id": note.id.clone() }));
            Ok(json!({ "ok": true, "note": note }))
        }
        "list_notes" => {
            let folder_id = arg_string(&args, "folder_id");
            let tags = optional_string_array(&args, "tags");

            let notes = {
                let db = state.db.lock().unwrap();
                db.list_notes(folder_id.as_deref(), tags).map_err(|e| e.to_string())?
            };

            Ok(json!({ "ok": true, "count": notes.len(), "notes": notes }))
        }
        "get_note" => {
            let id = arg_string(&args, "id").ok_or_else(|| "get_note 缺少 id".to_string())?;

            let note = {
                let db = state.db.lock().unwrap();
                db.get_note(&id).map_err(|e| e.to_string())?
            };

            if let Some(note) = note {
                let full_path = workspace.join(".pi").join(&note.file_path);
                let content = std::fs::read_to_string(&full_path)
                    .map_err(|e| format!("读取笔记文件失败: {}", e))?;

                Ok(json!({ "ok": true, "exists": true, "note": note, "content": content }))
            } else {
                Ok(json!({ "ok": true, "exists": false }))
            }
        }
        "update_note" => {
            let id = arg_string(&args, "id").ok_or_else(|| "update_note 缺少 id".to_string())?;
            let title = arg_string(&args, "title");
            let content = arg_string(&args, "content");
            let folder_id = arg_string(&args, "folder_id");
            let tags = optional_string_array(&args, "tags");

            let note = {
                let db = state.db.lock().unwrap();
                db.get_note(&id)
                    .map_err(|e| e.to_string())?
                    .ok_or_else(|| "笔记不存在".to_string())?
            };

            let full_path = workspace.join(".pi").join(&note.file_path);
            
            // Update file content if provided
            let final_content = if let Some(ref new_content) = content {
                std::fs::write(&full_path, new_content)
                    .map_err(|e| format!("写入笔记文件失败: {}", e))?;
                new_content.clone()
            } else {
                // Read existing content for re-indexing
                std::fs::read_to_string(&full_path)
                    .map_err(|e| format!("读取笔记文件失败: {}", e))?
            };

            {
                let db = state.db.lock().unwrap();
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
            }

            let _ = app.emit("note-changed", json!({ "action": "updated", "id": id }));
            Ok(json!({ "ok": true }))
        }
        "delete_note" => {
            let id = arg_string(&args, "id").ok_or_else(|| "delete_note 缺少 id".to_string())?;

            let note = {
                let db = state.db.lock().unwrap();
                db.get_note(&id)
                    .map_err(|e| e.to_string())?
                    .ok_or_else(|| "笔记不存在".to_string())?
            };

            let full_path = workspace.join(".pi").join(&note.file_path);
            if full_path.exists() {
                std::fs::remove_file(&full_path)
                    .map_err(|e| format!("删除笔记文件失败: {}", e))?;
            }

            {
                let db = state.db.lock().unwrap();
                db.delete_note(&id).map_err(|e| e.to_string())?;
            }

            let _ = app.emit("note-changed", json!({ "action": "deleted", "id": id }));
            Ok(json!({ "ok": true }))
        }
        "search_notes" => {
            let query = arg_string(&args, "query").ok_or_else(|| "search_notes 缺少 query".to_string())?;
            let limit = args.get("limit")
                .and_then(|v| v.as_u64())
                .map(|v| v as usize)
                .unwrap_or(20);

            let results = {
                let db = state.db.lock().unwrap();
                db.search_notes(&query, limit).map_err(|e| e.to_string())?
            };

            Ok(json!({ 
                "ok": true, 
                "count": results.len(), 
                "results": results 
            }))
        }
        "webfetch" => {
            let url = arg_string(&args, "url").ok_or_else(|| "webfetch 缺少 url".to_string())?;
            let format = arg_string(&args, "format").unwrap_or_else(|| "markdown".to_string());

            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .map_err(|e| format!("创建 HTTP 客户端失败: {}", e))?;

            let response = client.get(&url)
                .send()
                .await
                .map_err(|e| format!("请求失败: {}", e))?;

            if !response.status().is_success() {
                return Err(format!("HTTP 错误: {}", response.status()));
            }

            let content = response.text().await
                .map_err(|e| format!("读取响应失败: {}", e))?;

            let result = match format.as_str() {
                "html" => content,
                "text" => {
                    // Simple HTML tag removal
                    let re = regex::Regex::new(r"<[^>]*>").unwrap();
                    re.replace_all(&content, "").to_string()
                }
                "markdown" | _ => {
                    // For markdown, we'll just strip HTML tags for now
                    // A full HTML-to-Markdown converter would be better
                    let re = regex::Regex::new(r"<[^>]*>").unwrap();
                    re.replace_all(&content, "").to_string()
                }
            };

            Ok(json!({
                "ok": true,
                "url": url,
                "format": format,
                "content": result
            }))
        }
        "bocha_search" => {
            let query = arg_string(&args, "query").ok_or_else(|| "bocha_search 缺少 query".to_string())?;
            let count = args.get("count")
                .and_then(|v| v.as_u64())
                .map(|v| v as i64)
                .unwrap_or(10);
            let summary = args.get("summary")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let freshness = arg_string(&args, "freshness").unwrap_or_else(|| "noLimit".to_string());

            let bocha_api_key = {
                let db = state.db.lock().unwrap();
                let config = db.get_config().map_err(|e| e.to_string())?;
                config.and_then(|c| c.bocha_api_key)
                    .ok_or_else(|| "Bocha API Key 未配置，请在设置中填写".to_string())?
            };

            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .map_err(|e| format!("创建 HTTP 客户端失败: {}", e))?;

            let request_body = json!({
                "query": query,
                "count": count,
                "summary": summary,
                "freshness": freshness
            });

            let response = client.post("https://api.bocha.cn/v1/web-search")
                .header("Authorization", format!("Bearer {}", bocha_api_key))
                .header("Content-Type", "application/json")
                .json(&request_body)
                .send()
                .await
                .map_err(|e| format!("Bocha API 请求失败: {}", e))?;

            let status = response.status();
            if !status.is_success() {
                let err_text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
                return Err(format!("Bocha API 错误 ({}): {}", status, err_text));
            }

            let result: Value = response.json().await
                .map_err(|e| format!("解析 Bocha 响应失败: {}", e))?;

            Ok(json!({
                "ok": true,
                "query": query,
                "data": result
            }))
        }
        "get_current_page_context" => {
            let context = crate::commands::page_context::build_page_context(state.inner())
                .await
                .map_err(|e| format!("获取页面上下文失败: {}", e))?;
            Ok(serde_json::json!({
                "ok": true,
                "view": context.view,
                "label": context.label,
                "data": context.data
            }))
        }
        "alarm_create" => {
            let title = arg_string(&args, "title").ok_or_else(|| "alarm_create 缺少 title".to_string())?;
            let trigger_at = if let Some(trigger_at) = arg_string(&args, "trigger_at") {
                trigger_at
            } else if let Some(minutes) = args.get("minutes_from_now").and_then(|v| v.as_i64()) {
                if minutes <= 0 {
                    return Err("minutes_from_now 必须大于 0".to_string());
                }
                (chrono::Utc::now() + chrono::Duration::minutes(minutes)).to_rfc3339()
            } else {
                return Err("alarm_create 需要 trigger_at 或 minutes_from_now".to_string());
            };
            let note = arg_string(&args, "note");

            let pending_ids = {
                let db = state.db.lock().unwrap();
                db.list_alarms(Some("pending"))
                    .map_err(|e| e.to_string())?
                    .into_iter()
                    .map(|alarm| alarm.id)
                    .collect::<Vec<_>>()
            };

            for id in pending_ids {
                {
                    let db = state.db.lock().unwrap();
                    db.cancel_alarm(&id).map_err(|e| e.to_string())?;
                }
                crate::alarm::cancel_alarm_task(state.inner(), &id);
            }

            let alarm = {
                let db = state.db.lock().unwrap();
                let id = Uuid::new_v4().to_string();
                db.create_alarm(&id, &title, &trigger_at, note.as_deref())
                    .map_err(|e| e.to_string())?
            };

            crate::alarm::schedule_alarm(app.clone(), state.inner(), alarm.clone())?;
            let _ = app.emit("alarm-changed", json!({ "action": "created", "id": alarm.id.clone() }));
            Ok(json!({ "ok": true, "alarm": alarm }))
        }
        "alarm_list" => {
            let status = arg_string(&args, "status");
            let alarms = {
                let db = state.db.lock().unwrap();
                db.list_alarms(status.as_deref()).map_err(|e| e.to_string())?
            };
            Ok(json!({ "ok": true, "count": alarms.len(), "alarms": alarms }))
        }
        "alarm_cancel" => {
            let id = arg_string(&args, "id").ok_or_else(|| "alarm_cancel 缺少 id".to_string())?;
            {
                let db = state.db.lock().unwrap();
                db.cancel_alarm(&id).map_err(|e| e.to_string())?;
            }
            crate::alarm::cancel_alarm_task(state.inner(), &id);
            let _ = app.emit("alarm-changed", json!({ "action": "cancelled", "id": id }));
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
pub async fn create_assistant_session(state: State<'_, AppState>, title: String) -> Result<ChatSession, String> {
    let db = state.db.lock().unwrap();
    let id = Uuid::new_v4().to_string();
    db.create_session_with_scope(&id, &title, "assistant")
        .map_err(|e| e.to_string())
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
pub async fn list_assistant_sessions(state: State<'_, AppState>) -> Result<Vec<ChatSession>, String> {
    let db = state.db.lock().unwrap();
    db.list_sessions_by_scope("assistant")
        .map_err(|e| e.to_string())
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
    save_chat_message(&state, &session_id, "user", &content)?;
    
    // Emit event so frontend can show user message immediately
    let _ = app.emit("message-added", json!({ "session_id": session_id }));

    let config = {
        let db = state.db.lock().unwrap();
        db.get_active_model_config().map_err(|e| e.to_string())?
    }
    .ok_or_else(|| "请先在「设置」页面添加并激活一个模型配置。".to_string())?;

    let workspace = state.workspace_dir.lock().unwrap().clone();

    // Start with base tools, then restore skills previously activated in this session.
    let mut tools = base_tool_definitions();

    let history = {
        let db = state.db.lock().unwrap();
        db.get_messages(&session_id).map_err(|e| e.to_string())?
    };

    let (mut active_skill, restored_skill_prompts) =
        restore_session_skills(&workspace, &history, &mut tools);
    let mut skill_prompts: Vec<String> = Vec::new();

    let mut api_messages: Vec<ApiMessage> = Vec::new();
    
    // Load personalization files (me.md and master.md)
    let me_content = {
        let me_path = workspace.join(".pi").join("me.md");
        if me_path.exists() {
            std::fs::read_to_string(&me_path).ok()
        } else {
            None
        }
    };
    
    let master_content = {
        let master_path = workspace.join(".pi").join("master.md");
        if master_path.exists() {
            std::fs::read_to_string(&master_path).ok()
        } else {
            None
        }
    };
    
    // Build system prompt with personalization context
    let mut system_prompt = String::from(
        "You are Stella, a task management assistant. You have access to skills that provide specialized tools.\n\n"
    );
    
    // Inject me.md (AI's self-awareness)
    if let Some(me) = me_content {
        system_prompt.push_str("# YOUR SELF-AWARENESS (me.md)\n");
        system_prompt.push_str(&me);
        system_prompt.push_str("\n\n");
    }
    
    // Inject master.md (knowledge about the user)
    if let Some(master) = master_content {
        system_prompt.push_str("# YOUR KNOWLEDGE ABOUT THE USER (master.md)\n");
        system_prompt.push_str(&master);
        system_prompt.push_str("\n\n");
    }
    
    system_prompt.push_str(
        "IMPORTANT RULES:\n\
        1. New sessions start with only two tools: skill_list and skill_load\n\
        2. To use any other tools (like todo_create, todo_list, etc.), you MUST first:\n\
           - Call skill_load with the skill name to activate its tools\n\
           - After loading, immediately call the required tool in the SAME response if possible, or in the next iteration\n\
        3. You can provide brief context before calling tools (e.g., \"让我帮你查一下。\")\n\
        4. When calling tools, use the structured tool_use format, NOT text descriptions or pseudo-XML tags\n\
        5. Do NOT output pseudo-XML like <skill_list></skill_list> - use real tool calls\n\
        6. Your thinking/reasoning should stay internal - do not output \"REASONING\" or similar headers to the user\n\
        7. You can call multiple tools in sequence - just keep calling tools until the task is complete\n\
        8. When all tool operations are done, provide a final text response to the user\n\
        9. When you learn new information about yourself or the user, update me.md or master.md using file_write/file_append\n\n\
        Example workflow:\n\
        User: \"帮我找找二八定律相关的内容\"\n\
        You: \"我来帮你查找。\" [then call skill_list tool]\n\
        [tool executes]\n\
        You: \"我找到了以下内容...\"\n\n\
        Another example:\n\
        User: \"Create a todo for me\"\n\
        Step 1: Call skill_load(\"todo-manager\")\n\
        Step 2: Call todo_create(...)\n\
        Step 3: Provide final response to user"
    );

    if let Some(ref skill_name) = active_skill {
        system_prompt.push_str("\n\nCURRENT ACTIVE SKILL: ");
        system_prompt.push_str(skill_name);
        system_prompt.push_str("\n(Loading a new skill will replace the current one)\n");
    }
    
    // Add system prompt explaining skill loading mechanism
    api_messages.push(ApiMessage {
        role: "system".to_string(),
        content: Some(system_prompt),
        tool_call_id: None,
        tool_calls: None,
    });

    if !restored_skill_prompts.is_empty() {
        api_messages.push(ApiMessage {
            role: "system".to_string(),
            content: Some(restored_skill_prompts.join("\n\n---\n\n")),
            tool_call_id: None,
            tool_calls: None,
        });
    }

    for m in history {
        if m.role == "user" || m.role == "assistant" || m.role == "system" {
            api_messages.push(ApiMessage {
                role: m.role,
                content: Some(m.content),
                tool_call_id: None,
                tool_calls: None,
            });
        }
    }

    let client = reqwest::Client::new();
    let mut ready_for_final_answer = false;

    for _ in 0..MAX_TOOL_ITERATIONS {
        let (mut assistant, reasoning) = call_chat_non_stream(
            &client,
            &config.api_type,
            &config.base_url,
            &config.api_key,
            &config.model,
            &api_messages,
            &tools,
        )
        .await?;
        
        // Save reasoning if present
        if let Some(thinking) = reasoning {
            if !thinking.trim().is_empty() {
                save_chat_message(&state, &session_id, "reasoning", &thinking)?;
            }
        }

        let mut tool_calls = assistant.tool_calls.clone().unwrap_or_default();
        
        // NEW: Save intermediate assistant content ONLY if there are also tool calls
        // This handles the "text + tool_call" mixed turn case
        if !tool_calls.is_empty() {
            if let Some(ref content) = assistant.content {
                let trimmed = content.trim();
                if !trimmed.is_empty() {
                    save_chat_message(&state, &session_id, "assistant", trimmed)?;
                    let _ = app.emit("message-added", json!({ "session_id": session_id }));
                }
            }
        }
        
        if tool_calls.is_empty() {

            let draft_response = assistant.content.clone().unwrap_or_default();

            if !draft_response.trim().is_empty() {
                let mut follow_up_messages = api_messages.clone();
                follow_up_messages.push(ApiMessage {
                    role: "system".to_string(),
                    content: Some(build_tool_follow_up_prompt(&draft_response)),
                    tool_call_id: None,
                    tool_calls: None,
                });

                let (follow_up, follow_up_reasoning) = call_chat_non_stream(
                    &client,
                    &config.api_type,
                    &config.base_url,
                    &config.api_key,
                    &config.model,
                    &follow_up_messages,
                    &tools,
                )
                .await?;
                
                // Save follow-up reasoning if present
                if let Some(thinking) = follow_up_reasoning {
                    if !thinking.trim().is_empty() {
                        save_chat_message(&state, &session_id, "reasoning", &thinking)?;
                    }
                }

                let follow_up_tool_calls = follow_up.tool_calls.clone().unwrap_or_default();
                if !follow_up_tool_calls.is_empty() {
                    assistant = follow_up;
                    tool_calls = follow_up_tool_calls;
                } else {
                    ready_for_final_answer = true;
                    break;
                }
            } else {
                ready_for_final_answer = true;
                break;
            }
        }

        api_messages.push(ApiMessage {
            role: "assistant".to_string(),
            content: assistant.content,
            tool_call_id: None,
            tool_calls: Some(tool_calls.clone()),
        });

        for tool_call in tool_calls {
            let tool_call_text = format!(
                "Tool call: {}\nargs: {}",
                tool_call.function.name,
                tool_call.function.arguments
            );
            save_chat_message(&state, &session_id, "tool_call", &tool_call_text)?;
            
            // Emit event to notify frontend immediately
            let _ = app.emit("message-added", json!({ "session_id": session_id }));

            let output = execute_tool_call(&app, &state, &tool_call, &workspace).await;
            
            let tool_result_str = match &output {
                Ok(v) => serde_json::to_string(&v).unwrap_or_else(|_| "{}".to_string()),
                Err(err) => serde_json::to_string(&json!({ "ok": false, "error": err }))
                    .unwrap_or_else(|_| "{\"ok\":false}".to_string()),
            };

            save_chat_message(&state, &session_id, "tool_result", &tool_result_str)?;
            
            // Emit event to notify frontend immediately
            let _ = app.emit("message-added", json!({ "session_id": session_id }));
            
            // Handle skill_load specially: dynamically register tools AFTER saving tool_result
            if tool_call.function.name == "skill_load" {
                if let Ok(ref result) = output {
                    if let Some(skill_name) = result.get("skill_name").and_then(|v| v.as_str()) {
                        if let Some(skill_tools) = result.get("tools").and_then(|v| v.as_array()) {
                            // Single-active mode: check if this is a different skill
                            let is_replacing = active_skill.as_ref().map_or(false, |current| current != skill_name);

                            if is_replacing {
                                // Clear old skill's tools from the tools list
                                tools.retain(|tool| {
                                    let is_base_tool = tool.function.name == "skill_list" || tool.function.name == "skill_load";
                                    is_base_tool
                                });
                            }

                            // Always update active_skill and register new tools
                            active_skill = Some(skill_name.to_string());

                            if let Some(body) = result.get("body").and_then(|v| v.as_str()) {
                                if !body.trim().is_empty() {
                                    skill_prompts.push(format!("## Skill: {}\n{}", skill_name, body));
                                }
                            }

                            for tool in skill_tools {
                                if let Some(tool_name) = tool.as_str() {
                                    register_tool_if_missing(&mut tools, tool_name);
                                }
                            }

                            let meta = format!("Loaded skill: {}", skill_name);
                            save_chat_message(&state, &session_id, "meta_skill", &meta)?;
                            let _ = app.emit("message-added", json!({ "session_id": session_id }));
                        }
                    }
                }
            }

            api_messages.push(ApiMessage {
                role: "tool".to_string(),
                content: Some(tool_result_str),
                tool_call_id: Some(tool_call.id),
                tool_calls: None,
            });
        }
        
        // Inject skill prompts into system context after tools are loaded
        if !skill_prompts.is_empty() {
            let combined_prompt = skill_prompts.join("\n\n---\n\n");
            api_messages.insert(0, ApiMessage {
                role: "system".to_string(),
                content: Some(combined_prompt),
                tool_call_id: None,
                tool_calls: None,
            });
            skill_prompts.clear();
        }
    }

    if !ready_for_final_answer {
        return Err("工具调用迭代次数超限，请简化请求后重试。".to_string());
    }

    api_messages.push(ApiMessage {
        role: "system".to_string(),
        content: Some("请基于当前上下文和工具执行结果，给出最终中文回复；不要再调用任何工具。如果你之前已经给出了部分回复，请继续完成回答，不要重复之前说过的内容。".to_string()),
        tool_call_id: None,
        tool_calls: None,
    });

    let (final_response, final_reasoning) = call_chat_stream_final(
        &app,
        &client,
        &config.api_type,
        &config.base_url,
        &config.api_key,
        &config.model,
        &api_messages,
        &session_id,
    )
    .await?;

    if !final_reasoning.trim().is_empty() {
        save_chat_message(&state, &session_id, "reasoning", &final_reasoning)?;
    }
    
    // Only save final response if it has actual content
    if !final_response.trim().is_empty() {
        save_chat_message(&state, &session_id, "assistant", &final_response)?;
    }

    Ok(final_response)
}
