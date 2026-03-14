use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

// Unified internal message format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedMessage {
    pub role: String,
    pub content: Option<String>,
    pub reasoning: Option<String>,
    pub tool_calls: Option<Vec<UnifiedToolCall>>,
    pub tool_call_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedToolDefinition {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

#[derive(Debug, Clone)]
pub struct StreamChunk {
    pub content: Option<String>,
    pub reasoning: Option<String>,
}

// Factory function to get the right adapter
pub fn get_adapter(api_type: &str) -> Result<Box<dyn ApiAdapter>, String> {
    match api_type.to_lowercase().as_str() {
        "openai" => Ok(Box::new(OpenAIAdapter)),
        "anthropic" => Ok(Box::new(AnthropicAdapter)),
        "google" => Ok(Box::new(GoogleAdapter)),
        _ => Err(format!("Unsupported API type: {}", api_type)),
    }
}

// API Adapter trait
pub trait ApiAdapter: Send + Sync {
    fn build_request(
        &self,
        model: &str,
        messages: &[UnifiedMessage],
        tools: &[UnifiedToolDefinition],
        stream: bool,
    ) -> Result<Value, String>;

    fn parse_response(&self, response: Value) -> Result<UnifiedMessage, String>;

    fn parse_stream_chunk(&self, chunk: &str) -> Result<Option<StreamChunk>, String>;

    fn get_endpoint(&self, base_url: &str) -> String;

    fn build_headers(&self, api_key: &str) -> Vec<(String, String)>;
}

// OpenAI Adapter
pub struct OpenAIAdapter;

impl ApiAdapter for OpenAIAdapter {
    fn build_request(
        &self,
        model: &str,
        messages: &[UnifiedMessage],
        tools: &[UnifiedToolDefinition],
        stream: bool,
    ) -> Result<Value, String> {
        let openai_messages: Vec<Value> = messages
            .iter()
            .map(|msg| {
                let mut m = json!({
                    "role": msg.role,
                });

                if let Some(content) = &msg.content {
                    m["content"] = json!(content);
                }

                if let Some(tool_calls) = &msg.tool_calls {
                    m["tool_calls"] = json!(tool_calls
                        .iter()
                        .map(|tc| {
                            json!({
                                "id": tc.id,
                                "type": "function",
                                "function": {
                                    "name": tc.name,
                                    "arguments": tc.arguments,
                                }
                            })
                        })
                        .collect::<Vec<_>>());
                }

                if let Some(tool_call_id) = &msg.tool_call_id {
                    m["tool_call_id"] = json!(tool_call_id);
                }

                m
            })
            .collect();

        let openai_tools: Option<Vec<Value>> = if tools.is_empty() {
            None
        } else {
            Some(
                tools
                    .iter()
                    .map(|t| {
                        json!({
                            "type": "function",
                            "function": {
                                "name": t.name,
                                "description": t.description,
                                "parameters": t.parameters,
                            }
                        })
                    })
                    .collect(),
            )
        };

        let mut request = json!({
            "model": model,
            "messages": openai_messages,
            "stream": stream,
        });

        if let Some(tools) = openai_tools {
            request["tools"] = json!(tools);
        }

        Ok(request)
    }

    fn parse_response(&self, response: Value) -> Result<UnifiedMessage, String> {
        let message = response["choices"][0]["message"]
            .as_object()
            .ok_or("Invalid response format")?;

        let role = message["role"].as_str().ok_or("Missing role")?.to_string();

        let content = message
            .get("content")
            .and_then(|c| c.as_str())
            .map(String::from);

        let tool_calls = message.get("tool_calls").and_then(|tc| {
            tc.as_array().map(|arr| {
                arr.iter()
                    .filter_map(|call| {
                        Some(UnifiedToolCall {
                            id: call["id"].as_str()?.to_string(),
                            name: call["function"]["name"].as_str()?.to_string(),
                            arguments: call["function"]["arguments"].as_str()?.to_string(),
                        })
                    })
                    .collect()
            })
        });

        Ok(UnifiedMessage {
            role,
            content,
            reasoning: None,
            tool_calls,
            tool_call_id: None,
        })
    }

    fn parse_stream_chunk(&self, chunk: &str) -> Result<Option<StreamChunk>, String> {
        if chunk.trim().is_empty() || chunk.trim() == "data: [DONE]" {
            return Ok(None);
        }

        let data = chunk.trim().strip_prefix("data: ").unwrap_or(chunk.trim());
        let parsed: Value = serde_json::from_str(data).map_err(|e| e.to_string())?;

        let delta = &parsed["choices"][0]["delta"];

        let content = delta["content"].as_str().map(String::from);
        let reasoning = delta["reasoning_content"]
            .as_str()
            .or_else(|| delta["reasoning"].as_str())
            .or_else(|| delta["thinking"].as_str())
            .map(String::from);

        if content.is_some() || reasoning.is_some() {
            Ok(Some(StreamChunk { content, reasoning }))
        } else {
            Ok(None)
        }
    }

    fn get_endpoint(&self, base_url: &str) -> String {
        format!("{}/chat/completions", base_url.trim_end_matches('/'))
    }

    fn build_headers(&self, api_key: &str) -> Vec<(String, String)> {
        vec![
            ("Authorization".to_string(), format!("Bearer {}", api_key)),
            ("Content-Type".to_string(), "application/json".to_string()),
        ]
    }
}

// Anthropic (Claude) Adapter
pub struct AnthropicAdapter;

impl ApiAdapter for AnthropicAdapter {
    fn build_request(
        &self,
        model: &str,
        messages: &[UnifiedMessage],
        tools: &[UnifiedToolDefinition],
        stream: bool,
    ) -> Result<Value, String> {
        // Convert messages to Anthropic format
        let mut anthropic_messages: Vec<Value> = Vec::new();

        for msg in messages {
            if msg.role == "system" {
                // System messages are handled separately in Anthropic
                continue;
            }

            let mut content_parts: Vec<Value> = Vec::new();

            if let Some(text) = &msg.content {
                content_parts.push(json!({
                    "type": "text",
                    "text": text,
                }));
            }

            if let Some(tool_calls) = &msg.tool_calls {
                for tc in tool_calls {
                    content_parts.push(json!({
                        "type": "tool_use",
                        "id": tc.id,
                        "name": tc.name,
                        "input": serde_json::from_str::<Value>(&tc.arguments).unwrap_or(json!({})),
                    }));
                }
            }

            if let Some(tool_call_id) = &msg.tool_call_id {
                content_parts.push(json!({
                    "type": "tool_result",
                    "tool_use_id": tool_call_id,
                    "content": msg.content.as_ref().unwrap_or(&String::new()),
                }));
            }

            anthropic_messages.push(json!({
                "role": if msg.role == "assistant" { "assistant" } else { "user" },
                "content": content_parts,
            }));
        }

        // Extract system message
        let system_message = messages
            .iter()
            .find(|m| m.role == "system")
            .and_then(|m| m.content.as_ref())
            .map(|s| s.as_str())
            .unwrap_or("");

        let anthropic_tools: Option<Vec<Value>> = if tools.is_empty() {
            None
        } else {
            Some(
                tools
                    .iter()
                    .map(|t| {
                        json!({
                            "name": t.name,
                            "description": t.description,
                            "input_schema": t.parameters,
                        })
                    })
                    .collect(),
            )
        };

        let mut request = json!({
            "model": model,
            "messages": anthropic_messages,
            "max_tokens": 4096,
            "stream": stream,
        });

        if !system_message.is_empty() {
            request["system"] = json!(system_message);
        }

        if let Some(tools) = anthropic_tools {
            request["tools"] = json!(tools);
            // Add tool_choice to encourage structured tool calls
            request["tool_choice"] = json!({"type": "auto"});
        }

        Ok(request)
    }

    fn parse_response(&self, response: Value) -> Result<UnifiedMessage, String> {
        let role = response["role"].as_str().ok_or("Missing role")?.to_string();

        let content_array = response["content"]
            .as_array()
            .ok_or("Missing content array")?;

        let mut text_content = String::new();
        let mut thinking_content = String::new();
        let mut tool_calls = Vec::new();

        for item in content_array {
            match item["type"].as_str() {
                Some("text") => {
                    if let Some(text) = item["text"].as_str() {
                        // Filter out leaked thinking/reasoning headers
                        let trimmed = text.trim();
                        if trimmed.starts_with("REASONING")
                            || trimmed.starts_with("THINKING")
                            || trimmed.starts_with("# REASONING")
                            || trimmed.starts_with("# THINKING")
                        {
                            // This is leaked thinking, move to reasoning instead
                            thinking_content.push_str(text);
                        } else {
                            text_content.push_str(text);
                        }
                    }
                }
                Some("thinking") => {
                    // Claude's extended thinking content
                    if let Some(thinking) = item["thinking"].as_str() {
                        thinking_content.push_str(thinking);
                    }
                }
                Some("tool_use") => {
                    if let (Some(id), Some(name), Some(input)) = (
                        item["id"].as_str(),
                        item["name"].as_str(),
                        item.get("input"),
                    ) {
                        tool_calls.push(UnifiedToolCall {
                            id: id.to_string(),
                            name: name.to_string(),
                            arguments: serde_json::to_string(input).unwrap_or_default(),
                        });
                    }
                }
                _ => {}
            }
        }

        Ok(UnifiedMessage {
            role,
            content: if text_content.is_empty() {
                None
            } else {
                Some(text_content)
            },
            reasoning: if thinking_content.is_empty() {
                None
            } else {
                Some(thinking_content)
            },
            tool_calls: if tool_calls.is_empty() {
                None
            } else {
                Some(tool_calls)
            },
            tool_call_id: None,
        })
    }

    fn parse_stream_chunk(&self, chunk: &str) -> Result<Option<StreamChunk>, String> {
        if chunk.trim().is_empty() {
            return Ok(None);
        }

        let data = chunk.trim().strip_prefix("data: ").unwrap_or(chunk.trim());

        if data == "[DONE]" {
            return Ok(None);
        }

        let parsed: Value = serde_json::from_str(data).map_err(|e| e.to_string())?;

        // Anthropic uses different event types
        match parsed["type"].as_str() {
            Some("content_block_delta") => {
                // Check for text delta
                if let Some(text) = parsed["delta"]["text"].as_str() {
                    return Ok(Some(StreamChunk {
                        content: Some(text.to_string()),
                        reasoning: None,
                    }));
                }
                // Check for thinking delta
                if let Some(thinking) = parsed["delta"]["thinking"].as_str() {
                    return Ok(Some(StreamChunk {
                        content: None,
                        reasoning: Some(thinking.to_string()),
                    }));
                }
            }
            _ => {}
        }

        Ok(None)
    }

    fn get_endpoint(&self, base_url: &str) -> String {
        format!("{}/v1/messages", base_url.trim_end_matches('/'))
    }

    fn build_headers(&self, api_key: &str) -> Vec<(String, String)> {
        vec![
            ("x-api-key".to_string(), api_key.to_string()),
            ("anthropic-version".to_string(), "2023-06-01".to_string()),
            ("Content-Type".to_string(), "application/json".to_string()),
        ]
    }
}

// Google (Gemini) Adapter
pub struct GoogleAdapter;

impl ApiAdapter for GoogleAdapter {
    fn build_request(
        &self,
        _model: &str,
        messages: &[UnifiedMessage],
        tools: &[UnifiedToolDefinition],
        _stream: bool,
    ) -> Result<Value, String> {
        // Convert messages to Gemini format
        let gemini_contents: Vec<Value> = messages
            .iter()
            .filter(|m| m.role != "system") // Gemini handles system differently
            .map(|msg| {
                let role = match msg.role.as_str() {
                    "assistant" => "model",
                    _ => "user",
                };

                let mut parts: Vec<Value> = Vec::new();

                if let Some(text) = &msg.content {
                    parts.push(json!({
                        "text": text,
                    }));
                }

                if let Some(tool_calls) = &msg.tool_calls {
                    for tc in tool_calls {
                        parts.push(json!({
                            "functionCall": {
                                "name": tc.name,
                                "args": serde_json::from_str::<Value>(&tc.arguments).unwrap_or(json!({})),
                            }
                        }));
                    }
                }

                if let Some(tool_call_id) = &msg.tool_call_id {
                    parts.push(json!({
                        "functionResponse": {
                            "name": tool_call_id,
                            "response": {
                                "content": msg.content.as_ref().unwrap_or(&String::new()),
                            }
                        }
                    }));
                }

                json!({
                    "role": role,
                    "parts": parts,
                })
            })
            .collect();

        let gemini_tools: Option<Vec<Value>> = if tools.is_empty() {
            None
        } else {
            Some(vec![json!({
                "functionDeclarations": tools.iter().map(|t| {
                    json!({
                        "name": t.name,
                        "description": t.description,
                        "parameters": t.parameters,
                    })
                }).collect::<Vec<_>>()
            })])
        };

        // Extract system instruction
        let system_instruction = messages
            .iter()
            .find(|m| m.role == "system")
            .and_then(|m| m.content.as_ref())
            .map(|s| json!({ "parts": [{ "text": s }] }));

        let mut request = json!({
            "contents": gemini_contents,
        });

        if let Some(system) = system_instruction {
            request["systemInstruction"] = system;
        }

        if let Some(tools) = gemini_tools {
            request["tools"] = json!(tools);
        }

        Ok(request)
    }

    fn parse_response(&self, response: Value) -> Result<UnifiedMessage, String> {
        let candidate = response["candidates"][0]
            .as_object()
            .ok_or("Invalid response format")?;

        let content = &candidate["content"];
        let parts = content["parts"].as_array().ok_or("Missing parts array")?;

        let mut text_content = String::new();
        let mut tool_calls = Vec::new();

        for part in parts {
            if let Some(text) = part["text"].as_str() {
                text_content.push_str(text);
            }

            if let Some(function_call) = part.get("functionCall") {
                if let (Some(name), Some(args)) =
                    (function_call["name"].as_str(), function_call.get("args"))
                {
                    tool_calls.push(UnifiedToolCall {
                        id: format!("call_{}", uuid::Uuid::new_v4()),
                        name: name.to_string(),
                        arguments: serde_json::to_string(args).unwrap_or_default(),
                    });
                }
            }
        }

        Ok(UnifiedMessage {
            role: "assistant".to_string(),
            content: if text_content.is_empty() {
                None
            } else {
                Some(text_content)
            },
            reasoning: None,
            tool_calls: if tool_calls.is_empty() {
                None
            } else {
                Some(tool_calls)
            },
            tool_call_id: None,
        })
    }

    fn parse_stream_chunk(&self, chunk: &str) -> Result<Option<StreamChunk>, String> {
        if chunk.trim().is_empty() {
            return Ok(None);
        }

        let data = chunk.trim().strip_prefix("data: ").unwrap_or(chunk.trim());
        let parsed: Value = serde_json::from_str(data).map_err(|e| e.to_string())?;

        if let Some(parts) = parsed["candidates"][0]["content"]["parts"].as_array() {
            for part in parts {
                if let Some(text) = part["text"].as_str() {
                    return Ok(Some(StreamChunk {
                        content: Some(text.to_string()),
                        reasoning: None,
                    }));
                }
            }
        }

        Ok(None)
    }

    fn get_endpoint(&self, base_url: &str) -> String {
        // Note: This returns a template. The actual endpoint needs model name and API key
        // which should be handled by the caller
        format!("{}/v1beta/models", base_url.trim_end_matches('/'))
    }

    fn build_headers(&self, _api_key: &str) -> Vec<(String, String)> {
        // Gemini uses API key in URL parameter, not header
        vec![("Content-Type".to_string(), "application/json".to_string())]
    }
}
