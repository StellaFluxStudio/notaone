use std::fs;
use std::path::{Path, PathBuf};
use serde::Serialize;
use tauri::State;
use crate::state::AppState;
use crate::workspace::skills_dir;

// ── Domain struct ─────────────────────────────────────────────────────────────

#[derive(Serialize)]
pub struct SkillItem {
    pub name: String,
    pub description: String,
    pub file_path: String,
    pub disable_model_invocation: bool,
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

pub fn parse_skill_markdown(content: &str, fallback_name: &str) -> SkillItem {
    let mut description = String::from("No description");
    let mut name = fallback_name.to_string();
    let mut disable_model_invocation = false;

    if content.starts_with("---\n") {
        if let Some(end) = content[4..].find("\n---\n") {
            let frontmatter = &content[4..(4 + end)];
            if let Some(v) = parse_frontmatter_value(frontmatter, "name") {
                if !v.trim().is_empty() { name = v; }
            }
            if let Some(v) = parse_frontmatter_value(frontmatter, "description") {
                if !v.trim().is_empty() { description = v; }
            }
            if let Some(flag) = parse_frontmatter_value(frontmatter, "disable-model-invocation") {
                disable_model_invocation = flag.eq_ignore_ascii_case("true");
            }
        }
    }

    SkillItem { name, description, file_path: String::new(), disable_model_invocation }
}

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
    let entries = fs::read_dir(base_dir)
        .map_err(|e| format!("读取 skills 目录失败: {}", e))?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.is_file() {
            let is_md = path.extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("md"))
                .unwrap_or(false);
            if is_md { files.push(path); }
            continue;
        }
        let nested = path.join("SKILL.md");
        if nested.exists() { files.push(nested); }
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
        let content = fs::read_to_string(&file)
            .map_err(|e| format!("读取技能失败: {}", e))?;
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
    fs::create_dir_all(&skill_folder)
        .map_err(|e| format!("创建 skill 目录失败: {}", e))?;

    let markdown = format!(
        "---\nname: \"{}\"\ndescription: \"{}\"\ndisable-model-invocation: {}\n---\n{}\n",
        skill_name,
        description.trim(),
        disable_model_invocation,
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
        fs::remove_dir_all(skill_folder)
            .map_err(|e| format!("删除 skill 目录失败: {}", e))?;
        return Ok(());
    }
    if flat_file.exists() {
        fs::remove_file(flat_file)
            .map_err(|e| format!("删除 skill 文件失败: {}", e))?;
        return Ok(());
    }
    Err("未找到要删除的 Skill".to_string())
}
