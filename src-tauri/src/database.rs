use rusqlite::{Connection, OptionalExtension, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppConfig {
    pub id: i64,
    pub base_url: String,
    pub model: String,
    pub api_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assistant_shortcut: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wakapi_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wakapi_api_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gitea_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gitea_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub github_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gitlab_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gitlab_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_host_provider: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bocha_api_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_model_config_id: Option<i64>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ModelConfig {
    pub id: i64,
    pub name: String,
    pub api_type: String, // "openai", "anthropic", "google"
    pub base_url: String,
    pub model: String,
    pub api_key: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChatSession {
    pub id: String,
    pub title: String,
    pub session_scope: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChatMessage {
    pub id: String,
    pub session_id: String,
    pub role: String,
    pub content: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TodoItem {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub status: String,   // pending | in_progress | completed | cancelled
    pub priority: String, // low | medium | high
    pub scope: String,    // short_term | long_term
    pub due_date: Option<String>,
    pub parent_id: Option<String>,
    pub weight: i64,
    pub tags: Option<Vec<String>>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtasks: Option<Vec<TodoItem>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ScheduledTask {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub task_type: String, // auto_title_sessions, custom, etc.
    pub cron_expression: String,
    pub enabled: bool,
    pub config: Option<String>, // JSON config for task-specific params
    pub last_run: Option<String>,
    pub next_run: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TaskExecutionLog {
    pub id: i64,
    pub task_id: String,
    pub status: String, // success, failed, running
    pub output: Option<String>,
    pub error: Option<String>,
    pub duration_ms: Option<i64>,
    pub executed_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FocusSession {
    pub id: String,
    pub planned_minutes: i64,
    pub duration_seconds: i64,
    pub started_at: String,
    pub completed_at: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FocusStats {
    pub total_sessions: i64,
    pub total_focus_seconds: i64,
    pub today_sessions: i64,
    pub today_focus_seconds: i64,
    pub week_sessions: i64,
    pub week_focus_seconds: i64,
    pub average_focus_seconds: i64,
    pub longest_focus_seconds: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AlarmItem {
    pub id: String,
    pub title: String,
    pub trigger_at: String,
    pub note: Option<String>,
    pub status: String,
    pub created_at: String,
    pub triggered_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub file_path: String, // 相对路径，如 "notes/idea.md"
    pub folder_id: Option<String>,
    pub tags: Option<Vec<String>>,
    pub created_at: String,
    pub updated_at: String,
    pub last_accessed_at: Option<String>,
    pub last_retrieved_at: Option<String>,
    pub access_count: i64,
    pub retrieval_count: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NoteSearchResult {
    pub note: Note,
    pub snippet: String, // 匹配的文本片段
    pub rank: f64,       // FTS5 相关性得分
    pub weight: f64,     // 结合遗忘曲线的权重
}

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    fn ensure_app_config_row(conn: &Connection) -> Result<()> {
        let count: i64 = conn.query_row("SELECT COUNT(*) FROM app_config", [], |row| row.get(0))?;

        if count == 0 {
            let now = chrono::Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO app_config (id, base_url, model, api_key, created_at, updated_at) VALUES (1, '', '', '', ?1, ?2)",
                [&now, &now],
            )?;
        }

        Ok(())
    }

    pub fn new(db_path: PathBuf) -> Result<Self> {
        let conn = Connection::open(db_path)?;
        let db = Database {
            conn: Mutex::new(conn),
        };
        db.init_tables()?;
        Ok(db)
    }

    fn init_tables(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();

        conn.execute(
            "CREATE TABLE IF NOT EXISTS app_config (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                base_url TEXT NOT NULL,
                model TEXT NOT NULL,
                api_key TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS chat_sessions (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                session_scope TEXT NOT NULL DEFAULT 'main',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS chat_messages (
                id TEXT PRIMARY KEY,
                session_id TEXT NOT NULL,
                role TEXT NOT NULL,
                content TEXT NOT NULL,
                created_at TEXT NOT NULL,
                seq INTEGER,
                FOREIGN KEY (session_id) REFERENCES chat_sessions(id)
            )",
            [],
        )?;

        // Add seq column if it doesn't exist (migration)
        let _ = conn.execute("ALTER TABLE chat_messages ADD COLUMN seq INTEGER", []);

        // Create model_configs table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS model_configs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                api_type TEXT NOT NULL DEFAULT 'openai',
                base_url TEXT NOT NULL,
                model TEXT NOT NULL,
                api_key TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )",
            [],
        )?;

        // Migrate: add active_model_config_id to app_config
        let _ = conn.execute(
            "ALTER TABLE app_config ADD COLUMN active_model_config_id INTEGER",
            [],
        );

        // Migrate: add assistant_shortcut to app_config
        let _ = conn.execute(
            "ALTER TABLE app_config ADD COLUMN assistant_shortcut TEXT DEFAULT 'CommandOrControl+Shift+Space'",
            [],
        );

        let _ = conn.execute(
            "ALTER TABLE chat_sessions ADD COLUMN session_scope TEXT NOT NULL DEFAULT 'main'",
            [],
        );

        let _ = conn.execute(
            "UPDATE chat_sessions SET session_scope = 'main' WHERE session_scope IS NULL OR session_scope = ''",
            [],
        );

        // Migrate: add api_type to model_configs
        let _ = conn.execute(
            "ALTER TABLE model_configs ADD COLUMN api_type TEXT NOT NULL DEFAULT 'openai'",
            [],
        );

        conn.execute(
            "CREATE TABLE IF NOT EXISTS todos (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                description TEXT,
                status TEXT NOT NULL DEFAULT 'pending',
                priority TEXT NOT NULL DEFAULT 'medium',
                scope TEXT NOT NULL DEFAULT 'short_term',
                due_date TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )",
            [],
        )?;

        // Migrate: add scope column if it doesn't exist (for existing DBs)
        let _ = conn.execute(
            "ALTER TABLE todos ADD COLUMN scope TEXT NOT NULL DEFAULT 'short_term'",
            [],
        );

        // Migrate: add parent_id column for subtasks
        let _ = conn.execute("ALTER TABLE todos ADD COLUMN parent_id TEXT", []);

        // Migrate: add weight column for progress calculation
        let _ = conn.execute(
            "ALTER TABLE todos ADD COLUMN weight INTEGER NOT NULL DEFAULT 1",
            [],
        );

        // Migrate: add tags column
        let _ = conn.execute("ALTER TABLE todos ADD COLUMN tags TEXT", []);

        // Migrate: add Wakapi configuration columns
        let _ = conn.execute("ALTER TABLE app_config ADD COLUMN wakapi_url TEXT", []);
        let _ = conn.execute("ALTER TABLE app_config ADD COLUMN wakapi_api_key TEXT", []);

        // Migrate: add Gitea configuration columns
        let _ = conn.execute("ALTER TABLE app_config ADD COLUMN gitea_url TEXT", []);
        let _ = conn.execute("ALTER TABLE app_config ADD COLUMN gitea_token TEXT", []);
        let _ = conn.execute("ALTER TABLE app_config ADD COLUMN github_token TEXT", []);
        let _ = conn.execute("ALTER TABLE app_config ADD COLUMN gitlab_url TEXT", []);
        let _ = conn.execute("ALTER TABLE app_config ADD COLUMN gitlab_token TEXT", []);
        let _ = conn.execute(
            "ALTER TABLE app_config ADD COLUMN code_host_provider TEXT",
            [],
        );

        // Migrate: add Bocha API key column
        let _ = conn.execute("ALTER TABLE app_config ADD COLUMN bocha_api_key TEXT", []);

        // Create scheduled_tasks table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS scheduled_tasks (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                description TEXT,
                task_type TEXT NOT NULL,
                cron_expression TEXT NOT NULL,
                enabled INTEGER NOT NULL DEFAULT 1,
                config TEXT,
                last_run TEXT,
                next_run TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )",
            [],
        )?;

        // Create task_execution_logs table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS task_execution_logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                task_id TEXT NOT NULL,
                status TEXT NOT NULL,
                output TEXT,
                error TEXT,
                duration_ms INTEGER,
                executed_at TEXT NOT NULL,
                FOREIGN KEY (task_id) REFERENCES scheduled_tasks(id)
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS focus_sessions (
                id TEXT PRIMARY KEY,
                planned_minutes INTEGER NOT NULL,
                duration_seconds INTEGER NOT NULL,
                started_at TEXT NOT NULL,
                completed_at TEXT NOT NULL,
                created_at TEXT NOT NULL
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS alarms (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                trigger_at TEXT NOT NULL,
                note TEXT,
                status TEXT NOT NULL DEFAULT 'pending',
                created_at TEXT NOT NULL,
                triggered_at TEXT
            )",
            [],
        )?;

        // Create folders table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS folders (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                parent_id TEXT,
                created_at TEXT NOT NULL,
                FOREIGN KEY (parent_id) REFERENCES folders(id)
            )",
            [],
        )?;

        // Create notes table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS notes (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                file_path TEXT NOT NULL,
                folder_id TEXT,
                tags TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (folder_id) REFERENCES folders(id)
            )",
            [],
        )?;

        // Migrate: add usage tracking columns
        let _ = conn.execute("ALTER TABLE notes ADD COLUMN last_accessed_at TEXT", []);
        let _ = conn.execute("ALTER TABLE notes ADD COLUMN last_retrieved_at TEXT", []);
        let _ = conn.execute(
            "ALTER TABLE notes ADD COLUMN access_count INTEGER NOT NULL DEFAULT 0",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE notes ADD COLUMN retrieval_count INTEGER NOT NULL DEFAULT 0",
            [],
        );

        // Check if FTS5 table needs migration (old structure without tags column)
        let needs_migration = conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('notes_fts') WHERE name='tags'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap_or(0)
            == 0;

        if needs_migration {
            eprintln!("检测到旧的 FTS5 表结构，正在迁移...");
            let _ = conn.execute("DROP TABLE IF EXISTS notes_fts", []);
        }

        // Create FTS5 virtual table for full-text search
        // Using porter tokenizer for English and unicode61 for Chinese
        conn.execute(
            "CREATE VIRTUAL TABLE IF NOT EXISTS notes_fts USING fts5(
                note_id UNINDEXED,
                title,
                content,
                tags,
                tokenize = 'porter unicode61 remove_diacritics 2'
            )",
            [],
        )?;

        // Create cache tables for Gitea and Wakapi data
        conn.execute(
            "CREATE TABLE IF NOT EXISTS data_cache (
                cache_key TEXT PRIMARY KEY,
                cache_data TEXT NOT NULL,
                cached_at TEXT NOT NULL,
                expires_at TEXT NOT NULL
            )",
            [],
        )?;

        Ok(())
    }

    pub fn save_config(&self, base_url: &str, model: &str, api_key: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        Self::ensure_app_config_row(&conn)?;

        conn.execute(
            "UPDATE app_config SET base_url = ?1, model = ?2, api_key = ?3, updated_at = ?4 WHERE id = 1",
            [base_url, model, api_key, &now],
        )?;

        Ok(())
    }

    pub fn get_config(&self) -> Result<Option<AppConfig>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, base_url, model, api_key, assistant_shortcut, wakapi_url, wakapi_api_key, gitea_url, gitea_token, github_token, gitlab_url, gitlab_token, code_host_provider, bocha_api_key, active_model_config_id, created_at, updated_at FROM app_config LIMIT 1",
            [],
            |row| {
                Ok(AppConfig {
                    id: row.get(0)?,
                    base_url: row.get(1)?,
                    model: row.get(2)?,
                    api_key: row.get(3)?,
                    assistant_shortcut: row.get(4)?,
                    wakapi_url: row.get(5)?,
                    wakapi_api_key: row.get(6)?,
                    gitea_url: row.get(7)?,
                    gitea_token: row.get(8)?,
                    github_token: row.get(9)?,
                    gitlab_url: row.get(10)?,
                    gitlab_token: row.get(11)?,
                    code_host_provider: row.get(12)?,
                    bocha_api_key: row.get(13)?,
                    active_model_config_id: row.get(14)?,
                    created_at: row.get(15)?,
                    updated_at: row.get(16)?,
                })
            },
        )
        .optional()
    }

    pub fn update_wakapi_config(
        &self,
        wakapi_url: Option<&str>,
        wakapi_api_key: Option<&str>,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        Self::ensure_app_config_row(&conn)?;

        conn.execute(
            "UPDATE app_config SET wakapi_url = ?1, wakapi_api_key = ?2, updated_at = ?3 WHERE id = 1",
            rusqlite::params![wakapi_url, wakapi_api_key, &now],
        )?;

        Ok(())
    }

    pub fn update_gitea_config(
        &self,
        gitea_url: Option<&str>,
        gitea_token: Option<&str>,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        Self::ensure_app_config_row(&conn)?;

        conn.execute(
            "UPDATE app_config SET gitea_url = ?1, gitea_token = ?2, updated_at = ?3 WHERE id = 1",
            rusqlite::params![gitea_url, gitea_token, &now],
        )?;

        Ok(())
    }

    pub fn update_code_host_config(
        &self,
        provider: Option<&str>,
        gitea_url: Option<&str>,
        gitea_token: Option<&str>,
        github_token: Option<&str>,
        gitlab_url: Option<&str>,
        gitlab_token: Option<&str>,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        Self::ensure_app_config_row(&conn)?;

        conn.execute(
            "UPDATE app_config SET code_host_provider = ?1, gitea_url = ?2, gitea_token = ?3, github_token = ?4, gitlab_url = ?5, gitlab_token = ?6, updated_at = ?7 WHERE id = 1",
            rusqlite::params![provider, gitea_url, gitea_token, github_token, gitlab_url, gitlab_token, &now],
        )?;

        Ok(())
    }

    pub fn update_bocha_config(&self, bocha_api_key: Option<&str>) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        Self::ensure_app_config_row(&conn)?;

        conn.execute(
            "UPDATE app_config SET bocha_api_key = ?1, updated_at = ?2 WHERE id = 1",
            rusqlite::params![bocha_api_key, &now],
        )?;

        Ok(())
    }

    pub fn update_assistant_shortcut(&self, shortcut: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        Self::ensure_app_config_row(&conn)?;

        conn.execute(
            "UPDATE app_config SET assistant_shortcut = ?1, updated_at = ?2 WHERE id = 1",
            rusqlite::params![shortcut, &now],
        )?;

        Ok(())
    }

    pub fn get_assistant_shortcut(&self) -> Result<String> {
        let conn = self.conn.lock().unwrap();

        let shortcut = conn
            .query_row(
                "SELECT assistant_shortcut FROM app_config WHERE id = 1",
                [],
                |row| row.get::<_, Option<String>>(0),
            )
            .optional()?
            .flatten()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "CommandOrControl+Shift+Space".to_string());

        Ok(shortcut)
    }

    // ── Model Configs ─────────────────────────────────────────────────────────

    pub fn create_model_config(
        &self,
        name: &str,
        api_type: &str,
        base_url: &str,
        model: &str,
        api_key: &str,
    ) -> Result<ModelConfig> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO model_configs (name, api_type, base_url, model, api_key, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![name, api_type, base_url, model, api_key, &now, &now],
        )?;

        let id = conn.last_insert_rowid();

        Ok(ModelConfig {
            id,
            name: name.to_string(),
            api_type: api_type.to_string(),
            base_url: base_url.to_string(),
            model: model.to_string(),
            api_key: api_key.to_string(),
            created_at: now.clone(),
            updated_at: now,
        })
    }

    pub fn list_model_configs(&self) -> Result<Vec<ModelConfig>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, name, api_type, base_url, model, api_key, created_at, updated_at FROM model_configs ORDER BY created_at DESC"
        )?;

        let configs = stmt
            .query_map([], |row| {
                Ok(ModelConfig {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    api_type: row.get(2)?,
                    base_url: row.get(3)?,
                    model: row.get(4)?,
                    api_key: row.get(5)?,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(configs)
    }

    pub fn update_model_config(
        &self,
        id: i64,
        name: &str,
        api_type: &str,
        base_url: &str,
        model: &str,
        api_key: &str,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        conn.execute(
            "UPDATE model_configs SET name = ?1, api_type = ?2, base_url = ?3, model = ?4, api_key = ?5, updated_at = ?6 WHERE id = ?7",
            rusqlite::params![name, api_type, base_url, model, api_key, &now, id],
        )?;

        Ok(())
    }

    pub fn delete_model_config(&self, id: i64) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM model_configs WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn set_active_model_config(&self, config_id: i64) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        Self::ensure_app_config_row(&conn)?;

        conn.execute(
            "UPDATE app_config SET active_model_config_id = ?1, updated_at = ?2 WHERE id = 1",
            rusqlite::params![config_id, &now],
        )?;

        Ok(())
    }

    pub fn get_active_model_config(&self) -> Result<Option<ModelConfig>> {
        let conn = self.conn.lock().unwrap();

        // Get active config ID from app_config
        let active_id: Option<i64> = conn
            .query_row(
                "SELECT active_model_config_id FROM app_config LIMIT 1",
                [],
                |row| row.get::<_, Option<i64>>(0),
            )
            .optional()?
            .flatten();

        if let Some(id) = active_id {
            conn.query_row(
                "SELECT id, name, api_type, base_url, model, api_key, created_at, updated_at FROM model_configs WHERE id = ?1",
                [id],
                |row| {
                    Ok(ModelConfig {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        api_type: row.get(2)?,
                        base_url: row.get(3)?,
                        model: row.get(4)?,
                        api_key: row.get(5)?,
                        created_at: row.get(6)?,
                        updated_at: row.get(7)?,
                    })
                },
            ).optional()
        } else {
            Ok(None)
        }
    }

    pub fn create_session_with_scope(
        &self,
        id: &str,
        title: &str,
        session_scope: &str,
    ) -> Result<ChatSession> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO chat_sessions (id, title, session_scope, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            [id, title, session_scope, &now, &now],
        )?;

        Ok(ChatSession {
            id: id.to_string(),
            title: title.to_string(),
            session_scope: session_scope.to_string(),
            created_at: now.clone(),
            updated_at: now,
        })
    }

    pub fn create_session(&self, id: &str, title: &str) -> Result<ChatSession> {
        self.create_session_with_scope(id, title, "main")
    }

    pub fn get_session(&self, id: &str) -> Result<Option<ChatSession>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, title, session_scope, created_at, updated_at FROM chat_sessions WHERE id = ?1",
            [id],
            |row| {
                Ok(ChatSession {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    session_scope: row.get(2)?,
                    created_at: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            },
        )
        .optional()
    }

    pub fn list_sessions_by_scope(&self, session_scope: &str) -> Result<Vec<ChatSession>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, title, session_scope, created_at, updated_at FROM chat_sessions WHERE session_scope = ?1 ORDER BY updated_at DESC",
        )?;

        let sessions = stmt
            .query_map([session_scope], |row| {
                Ok(ChatSession {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    session_scope: row.get(2)?,
                    created_at: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(sessions)
    }

    pub fn list_sessions(&self) -> Result<Vec<ChatSession>> {
        self.list_sessions_by_scope("main")
    }

    pub fn save_message(
        &self,
        id: &str,
        session_id: &str,
        role: &str,
        content: &str,
    ) -> Result<ChatMessage> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        // Get next sequence number for this session
        let seq: i64 = conn.query_row(
            "SELECT COALESCE(MAX(seq), 0) + 1 FROM chat_messages WHERE session_id = ?1",
            [session_id],
            |row| row.get(0),
        )?;

        conn.execute(
            "INSERT INTO chat_messages (id, session_id, role, content, created_at, seq) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![id, session_id, role, content, &now, seq],
        )?;

        Ok(ChatMessage {
            id: id.to_string(),
            session_id: session_id.to_string(),
            role: role.to_string(),
            content: content.to_string(),
            created_at: now,
        })
    }

    pub fn get_messages(&self, session_id: &str) -> Result<Vec<ChatMessage>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT id, session_id, role, content, created_at FROM chat_messages WHERE session_id = ?1 ORDER BY seq ASC, created_at ASC")?;

        let messages = stmt
            .query_map([session_id], |row| {
                Ok(ChatMessage {
                    id: row.get(0)?,
                    session_id: row.get(1)?,
                    role: row.get(2)?,
                    content: row.get(3)?,
                    created_at: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(messages)
    }

    pub fn create_todo(
        &self,
        id: &str,
        title: &str,
        description: Option<&str>,
        priority: &str,
        scope: &str,
        due_date: Option<&str>,
        parent_id: Option<&str>,
        weight: i64,
        tags: Option<Vec<String>>,
    ) -> Result<TodoItem> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        let tags_json = tags
            .as_ref()
            .map(|t| serde_json::to_string(t).unwrap_or_else(|_| "[]".to_string()));

        conn.execute(
            "INSERT INTO todos (id, title, description, status, priority, scope, due_date, parent_id, weight, tags, created_at, updated_at) \
             VALUES (?1, ?2, ?3, 'pending', ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            rusqlite::params![id, title, description, priority, scope, due_date, parent_id, weight, tags_json, &now, &now],
        )?;

        Ok(TodoItem {
            id: id.to_string(),
            title: title.to_string(),
            description: description.map(|s| s.to_string()),
            status: "pending".to_string(),
            priority: priority.to_string(),
            scope: scope.to_string(),
            due_date: due_date.map(|s| s.to_string()),
            parent_id: parent_id.map(|s| s.to_string()),
            weight,
            tags,
            created_at: now.clone(),
            updated_at: now,
            progress: None,
            subtasks: None,
        })
    }

    fn calculate_progress(&self, conn: &Connection, parent_id: &str) -> Result<f64> {
        let mut stmt = conn.prepare("SELECT status, weight FROM todos WHERE parent_id = ?1")?;

        let subtasks: Vec<(String, i64)> = stmt
            .query_map([parent_id], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<Vec<_>>>()?;

        if subtasks.is_empty() {
            return Ok(0.0);
        }

        let total_weight: i64 = subtasks.iter().map(|(_, w)| w).sum();
        if total_weight == 0 {
            return Ok(0.0);
        }

        let completed_weight: i64 = subtasks
            .iter()
            .filter(|(status, _)| status == "completed")
            .map(|(_, w)| w)
            .sum();

        Ok((completed_weight as f64 / total_weight as f64) * 100.0)
    }

    pub fn list_todos(
        &self,
        status_filter: Option<&str>,
        scope_filter: Option<&str>,
    ) -> Result<Vec<TodoItem>> {
        let conn = self.conn.lock().unwrap();

        // Build dynamic WHERE clauses
        let mut conditions: Vec<String> = Vec::new();
        let mut params: Vec<String> = Vec::new();

        if let Some(status) = status_filter {
            params.push(status.to_string());
            conditions.push(format!("status = ?{}", params.len()));
        }
        if let Some(scope) = scope_filter {
            params.push(scope.to_string());
            conditions.push(format!("scope = ?{}", params.len()));
        }

        let where_clause = if conditions.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", conditions.join(" AND "))
        };

        let query = format!(
            "SELECT id, title, description, status, priority, scope, due_date, parent_id, weight, tags, created_at, updated_at \
             FROM todos {} ORDER BY \
             CASE WHEN parent_id IS NULL THEN 0 ELSE 1 END, \
             CASE priority WHEN 'high' THEN 0 WHEN 'medium' THEN 1 ELSE 2 END, \
             created_at DESC",
            where_clause
        );

        let mut stmt = conn.prepare(&query)?;
        let mut todos = stmt
            .query_map(rusqlite::params_from_iter(params), |row| {
                let id: String = row.get(0)?;
                let parent_id: Option<String> = row.get(7)?;
                let tags_json: Option<String> = row.get(9)?;
                let tags = tags_json.and_then(|s| serde_json::from_str(&s).ok());

                Ok(TodoItem {
                    id: id.clone(),
                    title: row.get(1)?,
                    description: row.get(2)?,
                    status: row.get(3)?,
                    priority: row.get(4)?,
                    scope: row.get(5)?,
                    due_date: row.get(6)?,
                    parent_id,
                    weight: row.get(8)?,
                    tags,
                    created_at: row.get(10)?,
                    updated_at: row.get(11)?,
                    progress: None,
                    subtasks: None,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        // Calculate progress for parent tasks
        for todo in &mut todos {
            if todo.parent_id.is_none() {
                todo.progress = Some(self.calculate_progress(&conn, &todo.id)?);
            }
        }

        Ok(todos)
    }

    pub fn update_todo_status(&self, id: &str, status: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        conn.execute(
            "UPDATE todos SET status = ?1, updated_at = ?2 WHERE id = ?3",
            [status, &now, id],
        )?;

        Ok(())
    }

    pub fn update_todo(
        &self,
        id: &str,
        title: Option<&str>,
        description: Option<&str>,
        priority: Option<&str>,
        scope: Option<&str>,
        due_date: Option<&str>,
        tags: Option<Vec<String>>,
    ) -> Result<TodoItem> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        // Fetch current values first
        let mut stmt = conn.prepare(
            "SELECT id, title, description, status, priority, scope, due_date, parent_id, weight, tags, created_at, updated_at FROM todos WHERE id = ?1"
        )?;
        let current = stmt.query_row([id], |row| {
            let tags_json: Option<String> = row.get(9)?;
            let tags = tags_json.and_then(|s| serde_json::from_str(&s).ok());

            Ok(TodoItem {
                id: row.get(0)?,
                title: row.get(1)?,
                description: row.get(2)?,
                status: row.get(3)?,
                priority: row.get(4)?,
                scope: row.get(5)?,
                due_date: row.get(6)?,
                parent_id: row.get(7)?,
                weight: row.get(8)?,
                tags,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
                progress: None,
                subtasks: None,
            })
        })?;

        let new_title = title.unwrap_or(&current.title);
        let new_description = description.or(current.description.as_deref());
        let new_priority = priority.unwrap_or(&current.priority);
        let new_scope = scope.unwrap_or(&current.scope);
        let new_due_date = due_date.or(current.due_date.as_deref());
        let new_tags = tags.or(current.tags.clone());
        let new_tags_json = new_tags
            .as_ref()
            .map(|t| serde_json::to_string(t).unwrap_or_else(|_| "[]".to_string()));

        conn.execute(
            "UPDATE todos SET title = ?1, description = ?2, priority = ?3, scope = ?4, due_date = ?5, tags = ?6, updated_at = ?7 WHERE id = ?8",
            rusqlite::params![new_title, new_description, new_priority, new_scope, new_due_date, new_tags_json, &now, id],
        )?;

        Ok(TodoItem {
            id: current.id,
            title: new_title.to_string(),
            description: new_description.map(|s| s.to_string()),
            status: current.status,
            priority: new_priority.to_string(),
            scope: new_scope.to_string(),
            due_date: new_due_date.map(|s| s.to_string()),
            parent_id: current.parent_id,
            weight: current.weight,
            tags: new_tags,
            created_at: current.created_at,
            updated_at: now,
            progress: None,
            subtasks: None,
        })
    }

    pub fn delete_todo(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM todos WHERE parent_id = ?1", [id])?;
        let deleted = conn.execute("DELETE FROM todos WHERE id = ?1", [id])?;
        if deleted == 0 {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        Ok(())
    }

    pub fn create_focus_session(
        &self,
        id: &str,
        planned_minutes: i64,
        duration_seconds: i64,
        started_at: &str,
        completed_at: &str,
    ) -> Result<FocusSession> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO focus_sessions (id, planned_minutes, duration_seconds, started_at, completed_at, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![id, planned_minutes, duration_seconds, started_at, completed_at, &now],
        )?;

        Ok(FocusSession {
            id: id.to_string(),
            planned_minutes,
            duration_seconds,
            started_at: started_at.to_string(),
            completed_at: completed_at.to_string(),
            created_at: now,
        })
    }

    pub fn list_focus_sessions(&self, limit: Option<i64>) -> Result<Vec<FocusSession>> {
        let conn = self.conn.lock().unwrap();
        let query = match limit {
            Some(_) => "SELECT id, planned_minutes, duration_seconds, started_at, completed_at, created_at FROM focus_sessions ORDER BY completed_at DESC LIMIT ?1",
            None => "SELECT id, planned_minutes, duration_seconds, started_at, completed_at, created_at FROM focus_sessions ORDER BY completed_at DESC",
        };
        let mut stmt = conn.prepare(query)?;

        let sessions = match limit {
            Some(limit) => stmt
                .query_map([limit], |row| {
                    Ok(FocusSession {
                        id: row.get(0)?,
                        planned_minutes: row.get(1)?,
                        duration_seconds: row.get(2)?,
                        started_at: row.get(3)?,
                        completed_at: row.get(4)?,
                        created_at: row.get(5)?,
                    })
                })?
                .collect::<Result<Vec<_>>>()?,
            None => stmt
                .query_map([], |row| {
                    Ok(FocusSession {
                        id: row.get(0)?,
                        planned_minutes: row.get(1)?,
                        duration_seconds: row.get(2)?,
                        started_at: row.get(3)?,
                        completed_at: row.get(4)?,
                        created_at: row.get(5)?,
                    })
                })?
                .collect::<Result<Vec<_>>>()?,
        };

        Ok(sessions)
    }

    pub fn get_focus_stats(&self) -> Result<FocusStats> {
        let conn = self.conn.lock().unwrap();
        let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
        let week_ago = (chrono::Utc::now() - chrono::Duration::days(7)).to_rfc3339();

        let (total_sessions, total_focus_seconds, average_focus_seconds, longest_focus_seconds): (i64, i64, f64, i64) = conn.query_row(
            "SELECT COUNT(*), COALESCE(SUM(duration_seconds), 0), COALESCE(AVG(duration_seconds), 0), COALESCE(MAX(duration_seconds), 0) FROM focus_sessions",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )?;

        let (today_sessions, today_focus_seconds): (i64, i64) = conn.query_row(
            "SELECT COUNT(*), COALESCE(SUM(duration_seconds), 0) FROM focus_sessions WHERE substr(completed_at, 1, 10) = ?1",
            [today],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;

        let (week_sessions, week_focus_seconds): (i64, i64) = conn.query_row(
            "SELECT COUNT(*), COALESCE(SUM(duration_seconds), 0) FROM focus_sessions WHERE completed_at >= ?1",
            [week_ago],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;

        Ok(FocusStats {
            total_sessions,
            total_focus_seconds,
            today_sessions,
            today_focus_seconds,
            week_sessions,
            week_focus_seconds,
            average_focus_seconds: average_focus_seconds.round() as i64,
            longest_focus_seconds,
        })
    }

    pub fn create_alarm(
        &self,
        id: &str,
        title: &str,
        trigger_at: &str,
        note: Option<&str>,
    ) -> Result<AlarmItem> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO alarms (id, title, trigger_at, note, status, created_at, triggered_at) VALUES (?1, ?2, ?3, ?4, 'pending', ?5, NULL)",
            rusqlite::params![id, title, trigger_at, note, &now],
        )?;

        Ok(AlarmItem {
            id: id.to_string(),
            title: title.to_string(),
            trigger_at: trigger_at.to_string(),
            note: note.map(|value| value.to_string()),
            status: "pending".to_string(),
            created_at: now,
            triggered_at: None,
        })
    }

    pub fn list_alarms(&self, status: Option<&str>) -> Result<Vec<AlarmItem>> {
        let conn = self.conn.lock().unwrap();
        let (query, params): (&str, Vec<String>) = if let Some(status) = status {
            (
                "SELECT id, title, trigger_at, note, status, created_at, triggered_at FROM alarms WHERE status = ?1 ORDER BY trigger_at ASC",
                vec![status.to_string()],
            )
        } else {
            (
                "SELECT id, title, trigger_at, note, status, created_at, triggered_at FROM alarms ORDER BY trigger_at ASC",
                Vec::new(),
            )
        };

        let mut stmt = conn.prepare(query)?;
        let alarms = stmt
            .query_map(rusqlite::params_from_iter(params), |row| {
                Ok(AlarmItem {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    trigger_at: row.get(2)?,
                    note: row.get(3)?,
                    status: row.get(4)?,
                    created_at: row.get(5)?,
                    triggered_at: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(alarms)
    }

    pub fn mark_alarm_triggered(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE alarms SET status = 'triggered', triggered_at = ?1 WHERE id = ?2",
            rusqlite::params![&now, id],
        )?;
        Ok(())
    }

    pub fn cancel_alarm(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("UPDATE alarms SET status = 'cancelled' WHERE id = ?1", [id])?;
        Ok(())
    }

    // ── Scheduled Tasks ───────────────────────────────────────────────────────

    pub fn create_scheduled_task(
        &self,
        id: &str,
        name: &str,
        description: Option<&str>,
        task_type: &str,
        cron_expression: &str,
        enabled: bool,
        config: Option<&str>,
    ) -> Result<ScheduledTask> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO scheduled_tasks (id, name, description, task_type, cron_expression, enabled, config, created_at, updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            rusqlite::params![id, name, description, task_type, cron_expression, enabled as i32, config, &now, &now],
        )?;

        Ok(ScheduledTask {
            id: id.to_string(),
            name: name.to_string(),
            description: description.map(|s| s.to_string()),
            task_type: task_type.to_string(),
            cron_expression: cron_expression.to_string(),
            enabled,
            config: config.map(|s| s.to_string()),
            last_run: None,
            next_run: None,
            created_at: now.clone(),
            updated_at: now,
        })
    }

    pub fn list_scheduled_tasks(&self) -> Result<Vec<ScheduledTask>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, name, description, task_type, cron_expression, enabled, config, last_run, next_run, created_at, updated_at \
             FROM scheduled_tasks ORDER BY created_at DESC"
        )?;

        let tasks = stmt
            .query_map([], |row| {
                Ok(ScheduledTask {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    task_type: row.get(3)?,
                    cron_expression: row.get(4)?,
                    enabled: row.get::<_, i32>(5)? != 0,
                    config: row.get(6)?,
                    last_run: row.get(7)?,
                    next_run: row.get(8)?,
                    created_at: row.get(9)?,
                    updated_at: row.get(10)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(tasks)
    }

    pub fn get_scheduled_task(&self, id: &str) -> Result<Option<ScheduledTask>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, name, description, task_type, cron_expression, enabled, config, last_run, next_run, created_at, updated_at \
             FROM scheduled_tasks WHERE id = ?1",
            [id],
            |row| {
                Ok(ScheduledTask {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    task_type: row.get(3)?,
                    cron_expression: row.get(4)?,
                    enabled: row.get::<_, i32>(5)? != 0,
                    config: row.get(6)?,
                    last_run: row.get(7)?,
                    next_run: row.get(8)?,
                    created_at: row.get(9)?,
                    updated_at: row.get(10)?,
                })
            },
        )
        .optional()
    }

    pub fn update_scheduled_task(
        &self,
        id: &str,
        name: Option<&str>,
        description: Option<&str>,
        cron_expression: Option<&str>,
        enabled: Option<bool>,
        config: Option<&str>,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        // Fetch current values
        let current = self
            .get_scheduled_task(id)?
            .ok_or_else(|| rusqlite::Error::QueryReturnedNoRows)?;

        let new_name = name.unwrap_or(&current.name);
        let new_description = description.or(current.description.as_deref());
        let new_cron = cron_expression.unwrap_or(&current.cron_expression);
        let new_enabled = enabled.unwrap_or(current.enabled);
        let new_config = config.or(current.config.as_deref());

        conn.execute(
            "UPDATE scheduled_tasks SET name = ?1, description = ?2, cron_expression = ?3, enabled = ?4, config = ?5, updated_at = ?6 WHERE id = ?7",
            rusqlite::params![new_name, new_description, new_cron, new_enabled as i32, new_config, &now, id],
        )?;

        Ok(())
    }

    pub fn delete_scheduled_task(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM scheduled_tasks WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn update_task_run_time(
        &self,
        id: &str,
        last_run: &str,
        next_run: Option<&str>,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE scheduled_tasks SET last_run = ?1, next_run = ?2 WHERE id = ?3",
            rusqlite::params![last_run, next_run, id],
        )?;
        Ok(())
    }

    pub fn log_task_execution(
        &self,
        task_id: &str,
        status: &str,
        output: Option<&str>,
        error: Option<&str>,
        duration_ms: Option<i64>,
    ) -> Result<i64> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO task_execution_logs (task_id, status, output, error, duration_ms, executed_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![task_id, status, output, error, duration_ms, &now],
        )?;

        Ok(conn.last_insert_rowid())
    }

    pub fn get_task_execution_logs(
        &self,
        task_id: &str,
        limit: usize,
    ) -> Result<Vec<TaskExecutionLog>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, task_id, status, output, error, duration_ms, executed_at \
             FROM task_execution_logs WHERE task_id = ?1 ORDER BY executed_at DESC LIMIT ?2",
        )?;

        let logs = stmt
            .query_map(rusqlite::params![task_id, limit as i64], |row| {
                Ok(TaskExecutionLog {
                    id: row.get(0)?,
                    task_id: row.get(1)?,
                    status: row.get(2)?,
                    output: row.get(3)?,
                    error: row.get(4)?,
                    duration_ms: row.get(5)?,
                    executed_at: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(logs)
    }

    // Update session title
    pub fn update_session_title(&self, id: &str, title: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE chat_sessions SET title = ?1, updated_at = ?2 WHERE id = ?3",
            [title, &now, id],
        )?;
        Ok(())
    }

    // Delete session and its messages
    pub fn delete_session(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM chat_messages WHERE session_id = ?1", [id])?;
        conn.execute("DELETE FROM chat_sessions WHERE id = ?1", [id])?;
        Ok(())
    }

    // ── Notes & Folders ───────────────────────────────────────────────────────

    pub fn create_folder(&self, id: &str, name: &str, parent_id: Option<&str>) -> Result<Folder> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO folders (id, name, parent_id, created_at) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![id, name, parent_id, &now],
        )?;

        Ok(Folder {
            id: id.to_string(),
            name: name.to_string(),
            parent_id: parent_id.map(|s| s.to_string()),
            created_at: now,
        })
    }

    pub fn list_folders(&self) -> Result<Vec<Folder>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT id, name, parent_id, created_at FROM folders ORDER BY created_at")?;

        let folders = stmt
            .query_map([], |row| {
                Ok(Folder {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    parent_id: row.get(2)?,
                    created_at: row.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(folders)
    }

    pub fn create_note(
        &self,
        id: &str,
        title: &str,
        file_path: &str,
        folder_id: Option<&str>,
        tags: Option<Vec<String>>,
    ) -> Result<Note> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();
        let tags_json = tags.as_ref().map(|t| serde_json::to_string(t).unwrap());

        conn.execute(
            "INSERT INTO notes (id, title, file_path, folder_id, tags, created_at, updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![id, title, file_path, folder_id, tags_json, &now, &now],
        )?;

        Ok(Note {
            id: id.to_string(),
            title: title.to_string(),
            file_path: file_path.to_string(),
            folder_id: folder_id.map(|s| s.to_string()),
            tags,
            created_at: now.clone(),
            updated_at: now,
            last_accessed_at: None,
            last_retrieved_at: None,
            access_count: 0,
            retrieval_count: 0,
        })
    }

    pub fn list_notes(
        &self,
        folder_id: Option<&str>,
        tags: Option<Vec<String>>,
    ) -> Result<Vec<Note>> {
        let conn = self.conn.lock().unwrap();

        let mut conditions = Vec::new();
        let mut params: Vec<String> = Vec::new();

        // Add folder filter
        if let Some(fid) = folder_id {
            params.push(fid.to_string());
            conditions.push(format!("folder_id = ?{}", params.len()));
        }

        // Add tags filter (note must have ALL specified tags)
        if let Some(tag_list) = tags {
            for tag in tag_list {
                params.push(format!("%\"{}\":%", tag));
                conditions.push(format!("tags LIKE ?{}", params.len()));
            }
        }

        let where_clause = if conditions.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", conditions.join(" AND "))
        };

        let query = format!(
            "SELECT id, title, file_path, folder_id, tags, created_at, updated_at, \
             last_accessed_at, last_retrieved_at, access_count, retrieval_count \
             FROM notes {} ORDER BY updated_at DESC",
            where_clause
        );

        let mut stmt = conn.prepare(&query)?;
        let notes = stmt
            .query_map(rusqlite::params_from_iter(params.iter()), |row| {
                let tags_json: Option<String> = row.get(4)?;
                let tags = tags_json.and_then(|s| serde_json::from_str(&s).ok());

                Ok(Note {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    file_path: row.get(2)?,
                    folder_id: row.get(3)?,
                    tags,
                    created_at: row.get(5)?,
                    updated_at: row.get(6)?,
                    last_accessed_at: row.get(7)?,
                    last_retrieved_at: row.get(8)?,
                    access_count: row.get(9)?,
                    retrieval_count: row.get(10)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;

        Ok(notes)
    }

    pub fn get_note(&self, id: &str) -> Result<Option<Note>> {
        let conn = self.conn.lock().unwrap();

        // Query note with all fields
        let note = conn
            .query_row(
                "SELECT id, title, file_path, folder_id, tags, created_at, updated_at, \
             last_accessed_at, last_retrieved_at, access_count, retrieval_count \
             FROM notes WHERE id = ?1",
                [id],
                |row| {
                    let tags_json: Option<String> = row.get(4)?;
                    let tags = tags_json.and_then(|s| serde_json::from_str(&s).ok());

                    Ok(Note {
                        id: row.get(0)?,
                        title: row.get(1)?,
                        file_path: row.get(2)?,
                        folder_id: row.get(3)?,
                        tags,
                        created_at: row.get(5)?,
                        updated_at: row.get(6)?,
                        last_accessed_at: row.get(7)?,
                        last_retrieved_at: row.get(8)?,
                        access_count: row.get(9)?,
                        retrieval_count: row.get(10)?,
                    })
                },
            )
            .optional()?;

        // Update access statistics
        if note.is_some() {
            let now = chrono::Utc::now().to_rfc3339();
            conn.execute(
                "UPDATE notes SET last_accessed_at = ?1, access_count = access_count + 1 WHERE id = ?2",
                [&now, id],
            )?;
        }

        Ok(note)
    }

    pub fn update_note(
        &self,
        id: &str,
        title: Option<&str>,
        folder_id: Option<&str>,
        tags: Option<Vec<String>>,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        if let Some(t) = title {
            conn.execute(
                "UPDATE notes SET title = ?1, updated_at = ?2 WHERE id = ?3",
                [t, &now, id],
            )?;
        }

        if let Some(fid) = folder_id {
            conn.execute(
                "UPDATE notes SET folder_id = ?1, updated_at = ?2 WHERE id = ?3",
                [fid, &now, id],
            )?;
        }

        if let Some(t) = tags {
            let tags_json = serde_json::to_string(&t).unwrap();
            conn.execute(
                "UPDATE notes SET tags = ?1, updated_at = ?2 WHERE id = ?3",
                [&tags_json, &now, id],
            )?;
        }

        Ok(())
    }

    pub fn delete_note(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        // Delete from FTS5 index first
        conn.execute("DELETE FROM notes_fts WHERE note_id = ?1", [id])?;
        // Delete from notes table
        conn.execute("DELETE FROM notes WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Update retrieval statistics when note appears in search results
    pub fn update_note_retrieval(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE notes SET last_retrieved_at = ?1, retrieval_count = retrieval_count + 1 WHERE id = ?2",
            [&now, id],
        )?;
        Ok(())
    }

    /// Calculate note weight based on forgetting curve
    /// Weight = base_weight * time_decay * access_frequency
    pub fn calculate_note_weight(&self, note: &Note) -> f64 {
        let base_weight = 1.0;

        // Time decay factor (forgetting curve)
        let time_decay = if let Some(last_accessed) = &note.last_accessed_at {
            if let Ok(last_time) = chrono::DateTime::parse_from_rfc3339(last_accessed) {
                let now = chrono::Utc::now();
                let last_time_utc = last_time.with_timezone(&chrono::Utc);
                let days_since_access = (now - last_time_utc).num_days() as f64;
                let decay_rate = 30.0; // 30 days half-life
                1.0 / (1.0 + days_since_access / decay_rate)
            } else {
                0.5 // Default if parse fails
            }
        } else {
            0.3 // Never accessed
        };

        // Access frequency factor
        let access_frequency = (1.0 + note.access_count as f64).ln();

        base_weight * time_decay * access_frequency
    }

    /// Index note content in FTS5 for full-text search
    pub fn index_note_content(
        &self,
        note_id: &str,
        title: &str,
        content: &str,
        tags: Option<&Vec<String>>,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();

        // Delete existing index entry if any
        conn.execute("DELETE FROM notes_fts WHERE note_id = ?1", [note_id])?;

        // Convert tags to space-separated string for indexing
        let tags_text = tags.map(|t| t.join(" ")).unwrap_or_default();

        // Insert new index entry
        conn.execute(
            "INSERT INTO notes_fts (note_id, title, content, tags) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![note_id, title, content, tags_text],
        )?;

        Ok(())
    }

    /// Remove note from FTS5 index
    pub fn remove_note_index(&self, note_id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM notes_fts WHERE note_id = ?1", [note_id])?;
        Ok(())
    }

    /// Search notes using FTS5 full-text search
    /// Returns results sorted by combined FTS rank and note weight
    pub fn search_notes(&self, query: &str, limit: usize) -> Result<Vec<NoteSearchResult>> {
        let conn = self.conn.lock().unwrap();

        // For Chinese and mixed queries, use prefix matching with wildcards
        // Split query into tokens and add wildcards
        let tokens: Vec<String> = query
            .split_whitespace()
            .filter(|s| !s.is_empty())
            .map(|s| {
                // Escape FTS5 special characters
                let escaped = s
                    .replace('"', "\"\"")
                    .replace('\'', "''")
                    .replace('*', "")
                    .replace('(', "")
                    .replace(')', "");
                // Add wildcard for prefix matching
                format!("{}*", escaped)
            })
            .collect();

        // Join tokens with OR for flexible matching
        let fts_query = if tokens.is_empty() {
            return Ok(Vec::new());
        } else if tokens.len() == 1 {
            tokens[0].clone()
        } else {
            tokens.join(" OR ")
        };

        // FTS5 query with snippet extraction
        let mut stmt = conn.prepare(
            "SELECT 
                n.id, n.title, n.file_path, n.folder_id, n.tags, 
                n.created_at, n.updated_at, n.last_accessed_at, n.last_retrieved_at, 
                n.access_count, n.retrieval_count,
                snippet(notes_fts, 2, '<mark>', '</mark>', '...', 64) as snippet,
                bm25(notes_fts) as rank
             FROM notes_fts 
             JOIN notes n ON notes_fts.note_id = n.id
             WHERE notes_fts MATCH ?1
             ORDER BY rank
             LIMIT ?2",
        )?;

        let results = stmt
            .query_map(rusqlite::params![fts_query, limit as i64], |row| {
                let tags_json: Option<String> = row.get(4)?;
                let tags = tags_json.and_then(|s| serde_json::from_str(&s).ok());

                let note = Note {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    file_path: row.get(2)?,
                    folder_id: row.get(3)?,
                    tags,
                    created_at: row.get(5)?,
                    updated_at: row.get(6)?,
                    last_accessed_at: row.get(7)?,
                    last_retrieved_at: row.get(8)?,
                    access_count: row.get(9)?,
                    retrieval_count: row.get(10)?,
                };

                let snippet: String = row.get(11)?;
                let rank: f64 = row.get(12)?;

                Ok((note, snippet, rank))
            })?
            .collect::<Result<Vec<_>>>()?;

        // Calculate combined weight (FTS rank + forgetting curve weight)
        let mut search_results: Vec<NoteSearchResult> = results
            .into_iter()
            .map(|(note, snippet, rank)| {
                let note_weight = self.calculate_note_weight(&note);
                // Combine FTS rank (negative, lower is better) with note weight (positive, higher is better)
                // Normalize: -rank is positive, add note_weight
                let combined_weight = -rank + note_weight * 10.0;

                NoteSearchResult {
                    note,
                    snippet,
                    rank,
                    weight: combined_weight,
                }
            })
            .collect();

        // Sort by combined weight (descending)
        search_results.sort_by(|a, b| {
            b.weight
                .partial_cmp(&a.weight)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        Ok(search_results)
    }

    /// Debug: Get FTS5 index count
    pub fn get_fts_index_count(&self) -> Result<i64> {
        let conn = self.conn.lock().unwrap();
        conn.query_row("SELECT COUNT(*) FROM notes_fts", [], |row| row.get(0))
    }

    // Cache management methods
    pub fn set_cache(&self, key: &str, data: &str, ttl_minutes: i64) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now();
        let cached_at = now.to_rfc3339();
        let expires_at = (now + chrono::Duration::minutes(ttl_minutes)).to_rfc3339();

        conn.execute(
            "INSERT OR REPLACE INTO data_cache (cache_key, cache_data, cached_at, expires_at) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![key, data, &cached_at, &expires_at],
        )?;

        Ok(())
    }

    pub fn get_cache(&self, key: &str) -> Result<Option<String>> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        conn.query_row(
            "SELECT cache_data FROM data_cache WHERE cache_key = ?1 AND expires_at > ?2",
            rusqlite::params![key, &now],
            |row| row.get(0),
        )
        .optional()
    }

    pub fn is_cache_expired(&self, key: &str) -> Result<bool> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        let expired: Option<i64> = conn
            .query_row(
                "SELECT 1 FROM data_cache WHERE cache_key = ?1 AND expires_at <= ?2",
                rusqlite::params![key, &now],
                |row| row.get(0),
            )
            .optional()?;

        Ok(expired.is_some())
    }

    pub fn clear_expired_cache(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        conn.execute(
            "DELETE FROM data_cache WHERE expires_at <= ?1",
            rusqlite::params![&now],
        )?;

        Ok(())
    }

    pub fn delete_cache(&self, key: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "DELETE FROM data_cache WHERE cache_key = ?1",
            rusqlite::params![key],
        )?;
        Ok(())
    }
}
