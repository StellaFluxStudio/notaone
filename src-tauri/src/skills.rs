use crate::state::AppState;
use crate::workspace::skills_dir;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use tauri::State;

// ── Default skill content (embedded at compile time) ─────────────────────────

const TODO_MANAGER_SKILL: &str = include_str!("../../skills-default/todo-manager/SKILL.md");
const PROFILE_SKILL: &str = include_str!("../../skills-default/profile/SKILL.md");
const NOTE_MANAGER_SKILL: &str = include_str!("../../skills-default/note-manager/SKILL.md");
const SEARCH_NOTES_SKILL: &str = include_str!("../../skills-default/search-notes/SKILL.md");
const WEBFETCH_SKILL: &str = include_str!("../../skills-default/webfetch/SKILL.md");
const BOCHA_SEARCH_SKILL: &str = include_str!("../../skills-default/bocha-search/SKILL.md");
const PAGE_CONTEXT_SKILL: &str = include_str!("../../skills-default/page-context/SKILL.md");
const ALARM_MANAGER_SKILL: &str = include_str!("../../skills-default/alarm-manager/SKILL.md");
const SUPPORTED_TOOLS: &[&str] = &[
    "todo_create",
    "todo_list",
    "todo_update_status",
    "todo_update",
    "todo_delete",
    "file_read",
    "file_write",
    "file_append",
    "create_folder",
    "list_folders",
    "create_note",
    "list_notes",
    "get_note",
    "update_note",
    "delete_note",
    "search_notes",
    "webfetch",
    "bocha_search",
    "get_current_page_context",
    "alarm_create",
    "alarm_list",
    "alarm_cancel",
];

/// Write built-in skills into the workspace if they don't exist yet.
/// This is called once on startup so users have working skills out of the box.
pub fn ensure_default_skills(workspace: &Path) {
    let base = skills_dir(workspace);
    let defaults = [
        ("todo-manager", TODO_MANAGER_SKILL),
        ("profile", PROFILE_SKILL),
        ("note-manager", NOTE_MANAGER_SKILL),
        ("search-notes", SEARCH_NOTES_SKILL),
        ("webfetch", WEBFETCH_SKILL),
        ("bocha-search", BOCHA_SEARCH_SKILL),
        ("page-context", PAGE_CONTEXT_SKILL),
        ("alarm-manager", ALARM_MANAGER_SKILL),
    ];

    for (name, content) in defaults {
        let folder = base.join(name);
        let file = folder.join("SKILL.md");
        if !file.exists() {
            if let Err(e) = fs::create_dir_all(&folder) {
                eprintln!("ensure_default_skills: mkdir {} failed: {}", name, e);
                continue;
            }
            if let Err(e) = fs::write(&file, content) {
                eprintln!("ensure_default_skills: write {} failed: {}", name, e);
            }
        }
    }
}

// ── Domain struct ─────────────────────────────────────────────────────────────

#[derive(Serialize, Clone)]
pub struct SkillItem {
    pub name: String,
    pub description: String,
    pub file_path: String,
    pub disable_model_invocation: bool,
    pub tools: Vec<String>,
}

// ── Parsing helpers ───────────────────────────────────────────────────────────

fn parse_frontmatter_value(frontmatter: &str, key: &str) -> Option<String> {
    frontmatter.lines().find_map(|line| {
        let mut parts = line.splitn(2, ':');
        let k = parts.next()?.trim();
        if k != key {
            return None;
        }
        let raw = parts.next()?.trim();
        Some(raw.trim_matches('"').trim_matches('\'').to_string())
    })
}

/// Parse `tools:\n  - foo\n  - bar` block from frontmatter
fn parse_tools_list(frontmatter: &str) -> Vec<String> {
    let mut in_tools = false;
    let mut tools = Vec::new();
    for line in frontmatter.lines() {
        let trimmed = line.trim();
        if trimmed == "tools:" {
            in_tools = true;
            continue;
        }
        if in_tools {
            if let Some(item) = trimmed.strip_prefix("- ") {
                tools.push(item.trim().to_string());
            } else if !trimmed.is_empty() && !trimmed.starts_with('#') {
                // new key — end of tools block
                break;
            }
        }
    }
    tools
}

pub fn parse_skill_markdown(content: &str, fallback_name: &str) -> SkillItem {
    let mut description = String::from("No description");
    let mut name = fallback_name.to_string();
    let mut disable_model_invocation = false;
    let mut tools = Vec::new();

    if content.starts_with("---\n") {
        if let Some(end) = content[4..].find("\n---\n") {
            let frontmatter = &content[4..(4 + end)];
            if let Some(v) = parse_frontmatter_value(frontmatter, "name") {
                if !v.trim().is_empty() {
                    name = v;
                }
            }
            if let Some(v) = parse_frontmatter_value(frontmatter, "description") {
                if !v.trim().is_empty() {
                    description = v;
                }
            }
            if let Some(flag) = parse_frontmatter_value(frontmatter, "disable-model-invocation") {
                disable_model_invocation = flag.eq_ignore_ascii_case("true");
            }
            tools = parse_tools_list(frontmatter);
        }
    }

    SkillItem {
        name,
        description,
        file_path: String::new(),
        disable_model_invocation,
        tools,
    }
}

/// Return the body text (everything after the closing `---`)
pub fn skill_body(content: &str) -> &str {
    if content.starts_with("---\n") {
        if let Some(end) = content[4..].find("\n---\n") {
            return &content[(4 + end + 5)..];
        }
    }
    content
}

fn collect_skill_files(base_dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    if !base_dir.exists() {
        return Ok(files);
    }
    let entries = fs::read_dir(base_dir).map_err(|e| format!("读取 skills 目录失败: {}", e))?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.is_file() {
            let is_md = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("md"))
                .unwrap_or(false);
            if is_md {
                files.push(path);
            }
            continue;
        }
        let nested = path.join("SKILL.md");
        if nested.exists() {
            files.push(nested);
        }
    }
    files.sort();
    Ok(files)
}

// ── Commands ──────────────────────────────────────────────────────────────────

#[tauri::command]
pub fn list_skills(state: State<'_, AppState>) -> Result<Vec<SkillItem>, String> {
    let workspace = state.workspace_dir.lock().unwrap().clone();
    let base_dir = skills_dir(&workspace);
    let skill_files = collect_skill_files(&base_dir)?;

    let mut skills = Vec::new();
    for file in skill_files {
        let content = fs::read_to_string(&file).map_err(|e| format!("读取技能失败: {}", e))?;
        let fallback_name = file
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("unknown-skill");
        let mut item = parse_skill_markdown(&content, fallback_name);
        item.file_path = file.to_string_lossy().to_string();
        skills.push(item);
    }
    Ok(skills)
}

#[tauri::command]
pub fn save_skill(
    state: State<'_, AppState>,
    name: String,
    description: String,
    content: String,
    disable_model_invocation: bool,
    tools: Option<Vec<String>>,
) -> Result<(), String> {
    let skill_name = name.trim();
    if skill_name.is_empty() {
        return Err("Skill 名称不能为空".to_string());
    }
    if skill_name.contains('/') || skill_name.contains('\\') {
        return Err("Skill 名称不能包含路径分隔符".to_string());
    }
    let workspace = state.workspace_dir.lock().unwrap().clone();
    let skill_folder = skills_dir(&workspace).join(skill_name);
    fs::create_dir_all(&skill_folder).map_err(|e| format!("创建 skill 目录失败: {}", e))?;

    let mut normalized_tools = Vec::new();
    for t in tools.unwrap_or_default() {
        let tool = t.trim();
        if tool.is_empty() {
            continue;
        }
        if !SUPPORTED_TOOLS.contains(&tool) {
            return Err(format!("不支持的工具: {}", tool));
        }
        if !normalized_tools.iter().any(|v| v == tool) {
            normalized_tools.push(tool.to_string());
        }
    }

    let tools_block = if normalized_tools.is_empty() {
        String::new()
    } else {
        let lines = normalized_tools
            .iter()
            .map(|t| format!("  - {}", t))
            .collect::<Vec<_>>()
            .join("\n");
        format!("tools:\n{}\n", lines)
    };

    let markdown = format!(
        "---\nname: \"{}\"\ndescription: \"{}\"\ndisable-model-invocation: {}\n{}---\n{}\n",
        skill_name,
        description.trim(),
        disable_model_invocation,
        tools_block,
        content.trim()
    );
    fs::write(skill_folder.join("SKILL.md"), markdown)
        .map_err(|e| format!("写入 skill 文件失败: {}", e))?;
    Ok(())
}

#[tauri::command]
pub fn delete_skill(state: State<'_, AppState>, name: String) -> Result<(), String> {
    let skill_name = name.trim();
    if skill_name.is_empty() {
        return Err("Skill 名称不能为空".to_string());
    }
    let workspace = state.workspace_dir.lock().unwrap().clone();
    let skill_folder = skills_dir(&workspace).join(skill_name);
    let flat_file = skills_dir(&workspace).join(format!("{}.md", skill_name));
    if skill_folder.exists() {
        fs::remove_dir_all(skill_folder).map_err(|e| format!("删除 skill 目录失败: {}", e))?;
        return Ok(());
    }
    if flat_file.exists() {
        fs::remove_file(flat_file).map_err(|e| format!("删除 skill 文件失败: {}", e))?;
        return Ok(());
    }
    Err("未找到要删除的 Skill".to_string())
}
