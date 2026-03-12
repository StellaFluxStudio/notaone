use futures::StreamExt;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;
use crate::state::AppState;
use crate::database::{ChatMessage, ChatSession};
use crate::workspace::skills_dir;
use crate::skills::parse_skill_markdown;

// ── OpenAI-compatible API structs ─────────────────────────────────────────────

#[derive(Serialize, Clone)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ApiMessage>,
    pub stream: bool,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ApiMessage {
    pub role: String,
    pub content: String,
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
    pub role: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
}

#[derive(Clone, Serialize)]
pub struct StreamChunk {
    pub content: String,
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// Deduplicate overlapping SSE chunks so we never double-emit text.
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

/// Load all skill bodies from the workspace and concatenate them as a system prompt.
fn build_system_prompt(workspace: &std::path::Path) -> String {
    let base_dir = skills_dir(workspace);
    if !base_dir.exists() {
        return String::new();
    }

    let mut parts: Vec<String> = Vec::new();

    if let Ok(entries) = std::fs::read_dir(&base_dir) {
        let mut paths: Vec<_> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .collect();
        paths.sort();

        for path in paths {
            let skill_file = if path.is_file()
                && path.extension().and_then(|e| e.to_str()) == Some("md")
            {
                path.clone()
            } else {
                let nested = path.join("SKILL.md");
                if nested.exists() { nested } else { continue; }
            };

            if let Ok(content) = std::fs::read_to_string(&skill_file) {
                let item = parse_skill_markdown(&content, "unknown");
                if item.disable_model_invocation {
                    continue;
                }
                // Append skill body (everything after the frontmatter)
                let body = crate::skills::skill_body(&content).trim();
                if !body.is_empty() {
                    parts.push(format!("## Skill: {}\n{}", item.name, body));
                }
            }
        }
    }

    parts.join("\n\n---\n\n")
}

// ── Session commands ──────────────────────────────────────────────────────────

#[tauri::command]
pub async fn create_session(
    state: State<'_, AppState>,
    title: String,
) -> Result<ChatSession, String> {
    let db = state.db.lock().unwrap();
    let id = Uuid::new_v4().to_string();
    db.create_session(&id, &title).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_session(
    state: State<'_, AppState>,
    id: String,
) -> Result<Option<ChatSession>, String> {
    let db = state.db.lock().unwrap();
    db.get_session(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn list_sessions(state: State<'_, AppState>) -> Result<Vec<ChatSession>, String> {
    let db = state.db.lock().unwrap();
    db.list_sessions().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_messages(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<Vec<ChatMessage>, String> {
    let db = state.db.lock().unwrap();
    db.get_messages(&session_id).map_err(|e| e.to_string())
}

// ── Main streaming command ────────────────────────────────────────────────────

#[tauri::command]
pub async fn send_message(
    app: AppHandle,
    state: State<'_, AppState>,
    session_id: String,
    content: String,
) -> Result<String, String> {
    println!("=== send_message ===  session={}", session_id);

    // 1. Save user message
    let user_msg_id = Uuid::new_v4().to_string();
    {
        let db = state.db.lock().unwrap();
        db.save_message(&user_msg_id, &session_id, "user", &content)
            .map_err(|e| e.to_string())?;
    }

    // 2. Load config — return user-visible error on missing config
    let config = {
        let db = state.db.lock().unwrap();
        db.get_config().map_err(|e| e.to_string())?
    };
    let config = config.ok_or_else(|| {
        "请先在「设置」页面填写 API Base URL、Model 和 API Key，然后保存。".to_string()
    })?;

    // 3. Build system prompt from skills
    let workspace = state.workspace_dir.lock().unwrap().clone();
    let system_prompt = build_system_prompt(&workspace);

    // 4. Assemble message history
    let history = {
        let db = state.db.lock().unwrap();
        db.get_messages(&session_id).map_err(|e| e.to_string())?
    };

    let mut api_messages: Vec<ApiMessage> = Vec::new();

    if !system_prompt.is_empty() {
        api_messages.push(ApiMessage {
            role: "system".to_string(),
            content: system_prompt,
        });
    }

    for m in &history {
        api_messages.push(ApiMessage {
            role: m.role.clone(),
            content: m.content.clone(),
        });
    }

    // 5. HTTP streaming call
    let client = reqwest::Client::new();
    let request_body = ChatRequest {
        model: config.model.clone(),
        messages: api_messages,
        stream: true,
    };

    println!("POST {}/chat/completions  model={}", config.base_url, config.model);

    let response = client
        .post(format!("{}/chat/completions", config.base_url.trim_end_matches('/')))
        .header("Authorization", format!("Bearer {}", config.api_key))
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

    // 6. Stream SSE
    use tokio::io::{AsyncBufReadExt, BufReader};

    let stream = response.bytes_stream().map(|result| {
        result.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
    });
    let reader = BufReader::new(tokio_util::io::StreamReader::new(stream));
    let mut lines = reader.lines();

    let mut full_response = String::new();

    while let Ok(Some(line)) = lines.next_line().await {
        if line.is_empty() { continue; }
        let Some(json_str) = line.strip_prefix("data: ") else { continue };
        if json_str == "[DONE]" { break; }

        match serde_json::from_str::<ChatResponse>(json_str) {
            Ok(parsed) => {
                if let Some(choice) = parsed.choices.first() {
                    if let Some(delta) = &choice.delta {
                        if let Some(chunk) = &delta.content {
                            if !chunk.is_empty() {
                                full_response = merge_overlap(&full_response, chunk);
                                let _ = app.emit("stream-chunk", StreamChunk {
                                    content: full_response.clone(),
                                });
                            }
                        }
                    }
                }
            }
            Err(e) => println!("SSE JSON parse error: {} — raw: {}", e, json_str),
        }
    }

    // 7. Persist assistant message
    {
        let db = state.db.lock().unwrap();
        let assistant_msg_id = Uuid::new_v4().to_string();
        db.save_message(&assistant_msg_id, &session_id, "assistant", &full_response)
            .map_err(|e| e.to_string())?;
    }

    println!("send_message done, {} chars", full_response.len());
    Ok(full_response)
}
