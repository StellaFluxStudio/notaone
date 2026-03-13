use rusqlite::{Connection, Result, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppConfig {
    pub id: i64,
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
    pub status: String,    // pending | in_progress | completed | cancelled
    pub priority: String,  // low | medium | high
    pub scope: String,     // short_term | long_term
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

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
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
        let _ = conn.execute(
            "ALTER TABLE chat_messages ADD COLUMN seq INTEGER",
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
        let _ = conn.execute(
            "ALTER TABLE todos ADD COLUMN parent_id TEXT",
            [],
        );
        
        // Migrate: add weight column for progress calculation
        let _ = conn.execute(
            "ALTER TABLE todos ADD COLUMN weight INTEGER NOT NULL DEFAULT 1",
            [],
        );
        
        // Migrate: add tags column
        let _ = conn.execute(
            "ALTER TABLE todos ADD COLUMN tags TEXT",
            [],
        );

        Ok(())
    }

    pub fn save_config(&self, base_url: &str, model: &str, api_key: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        let count: i64 = conn.query_row("SELECT COUNT(*) FROM app_config", [], |row| row.get(0))?;

        if count > 0 {
            conn.execute(
                "UPDATE app_config SET base_url = ?1, model = ?2, api_key = ?3, updated_at = ?4 WHERE id = 1",
                [base_url, model, api_key, &now],
            )?;
        } else {
            conn.execute(
                "INSERT INTO app_config (base_url, model, api_key, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                [base_url, model, api_key, &now, &now],
            )?;
        }

        Ok(())
    }

    pub fn get_config(&self) -> Result<Option<AppConfig>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, base_url, model, api_key, created_at, updated_at FROM app_config LIMIT 1",
            [],
            |row| {
                Ok(AppConfig {
                    id: row.get(0)?,
                    base_url: row.get(1)?,
                    model: row.get(2)?,
                    api_key: row.get(3)?,
                    created_at: row.get(4)?,
                    updated_at: row.get(5)?,
                })
            },
        )
        .optional()
    }

    pub fn create_session(&self, id: &str, title: &str) -> Result<ChatSession> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO chat_sessions (id, title, created_at, updated_at) VALUES (?1, ?2, ?3, ?4)",
            [id, title, &now, &now],
        )?;

        Ok(ChatSession {
            id: id.to_string(),
            title: title.to_string(),
            created_at: now.clone(),
            updated_at: now,
        })
    }

    pub fn get_session(&self, id: &str) -> Result<Option<ChatSession>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, title, created_at, updated_at FROM chat_sessions WHERE id = ?1",
            [id],
            |row| {
                Ok(ChatSession {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    created_at: row.get(2)?,
                    updated_at: row.get(3)?,
                })
            },
        )
        .optional()
    }

    pub fn list_sessions(&self) -> Result<Vec<ChatSession>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT id, title, created_at, updated_at FROM chat_sessions ORDER BY updated_at DESC")?;
        
        let sessions = stmt.query_map([], |row| {
            Ok(ChatSession {
                id: row.get(0)?,
                title: row.get(1)?,
                created_at: row.get(2)?,
                updated_at: row.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

        Ok(sessions)
    }

    pub fn save_message(&self, id: &str, session_id: &str, role: &str, content: &str) -> Result<ChatMessage> {
        let conn = self.conn.lock().unwrap();
        let now = chrono::Utc::now().to_rfc3339();
        
        // Get next sequence number for this session
        let seq: i64 = conn.query_row(
            "SELECT COALESCE(MAX(seq), 0) + 1 FROM chat_messages WHERE session_id = ?1",
            [session_id],
            |row| row.get(0)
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
        
        let messages = stmt.query_map([session_id], |row| {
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
        
        let tags_json = tags.as_ref().map(|t| serde_json::to_string(t).unwrap_or_else(|_| "[]".to_string()));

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
        let mut stmt = conn.prepare(
            "SELECT status, weight FROM todos WHERE parent_id = ?1"
        )?;
        
        let subtasks: Vec<(String, i64)> = stmt.query_map([parent_id], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<Result<Vec<_>>>()?;
        
        if subtasks.is_empty() {
            return Ok(0.0);
        }
        
        let total_weight: i64 = subtasks.iter().map(|(_, w)| w).sum();
        if total_weight == 0 {
            return Ok(0.0);
        }
        
        let completed_weight: i64 = subtasks.iter()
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
        let new_tags_json = new_tags.as_ref().map(|t| serde_json::to_string(t).unwrap_or_else(|_| "[]".to_string()));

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
        conn.execute("DELETE FROM todos WHERE id = ?1", [id])?;
        Ok(())
    }
}
