use chrono::Utc;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub id: String,
    pub agent_id: String,
    pub content: String,
    pub memory_type: String,
    pub embedding: Option<Vec<f32>>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub role: String,
    pub content: String,
    pub timestamp: String,
}

pub struct MemoryStore {
    conn: Connection,
}

impl MemoryStore {
    pub fn new() -> Result<Self, rusqlite::Error> {
        let db_path = get_db_path();

        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).ok();
        }

        let conn = Connection::open(&db_path)?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS memory (
                id TEXT PRIMARY KEY,
                agent_id TEXT NOT NULL,
                content TEXT NOT NULL,
                memory_type TEXT NOT NULL,
                embedding BLOB,
                created_at TEXT NOT NULL
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS conversations (
                id TEXT PRIMARY KEY,
                agent_id TEXT NOT NULL,
                role TEXT NOT NULL,
                content TEXT NOT NULL,
                timestamp TEXT NOT NULL
            )",
            [],
        )?;

        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_memory_agent ON memory(agent_id)",
            [],
        )?;

        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_conversations_agent ON conversations(agent_id)",
            [],
        )?;

        tracing::info!("Memory store initialized at {:?}", db_path);

        Ok(Self { conn })
    }

    pub fn store(
        &mut self,
        agent_id: &str,
        content: &str,
        memory_type: &str,
    ) -> Result<MemoryEntry, String> {
        let id = Uuid::new_v4().to_string();
        let created_at = Utc::now().to_rfc3339();

        self.conn.execute(
            "INSERT INTO memory (id, agent_id, content, memory_type, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, agent_id, content, memory_type, created_at],
        ).map_err(|e| e.to_string())?;

        Ok(MemoryEntry {
            id,
            agent_id: agent_id.to_string(),
            content: content.to_string(),
            memory_type: memory_type.to_string(),
            embedding: None,
            created_at,
        })
    }

    pub fn get_all_entries(&self) -> Vec<MemoryEntry> {
        let mut stmt = self.conn.prepare(
            "SELECT id, agent_id, content, memory_type, created_at FROM memory ORDER BY created_at DESC LIMIT 100"
        ).unwrap();

        let entries = stmt
            .query_map([], |row| {
                Ok(MemoryEntry {
                    id: row.get(0)?,
                    agent_id: row.get(1)?,
                    content: row.get(2)?,
                    memory_type: row.get(3)?,
                    embedding: None,
                    created_at: row.get(4)?,
                })
            })
            .unwrap();

        entries.filter_map(|e| e.ok()).collect()
    }

    pub fn get_by_agent(&self, agent_id: &str) -> Vec<MemoryEntry> {
        let mut stmt = self.conn.prepare(
            "SELECT id, agent_id, content, memory_type, created_at FROM memory WHERE agent_id = ?1 ORDER BY created_at DESC"
        ).unwrap();

        let entries = stmt
            .query_map([agent_id], |row| {
                Ok(MemoryEntry {
                    id: row.get(0)?,
                    agent_id: row.get(1)?,
                    content: row.get(2)?,
                    memory_type: row.get(3)?,
                    embedding: None,
                    created_at: row.get(4)?,
                })
            })
            .unwrap();

        entries.filter_map(|e| e.ok()).collect()
    }

    pub fn search(&self, query: &str) -> Vec<MemoryEntry> {
        let search_pattern = format!("%{}%", query);

        let mut stmt = self.conn.prepare(
            "SELECT id, agent_id, content, memory_type, created_at FROM memory WHERE content LIKE ?1 ORDER BY created_at DESC LIMIT 20"
        ).unwrap();

        let entries = stmt
            .query_map([&search_pattern], |row| {
                Ok(MemoryEntry {
                    id: row.get(0)?,
                    agent_id: row.get(1)?,
                    content: row.get(2)?,
                    memory_type: row.get(3)?,
                    embedding: None,
                    created_at: row.get(4)?,
                })
            })
            .unwrap();

        entries.filter_map(|e| e.ok()).collect()
    }

    pub fn store_message(
        &mut self,
        agent_id: &str,
        role: &str,
        content: &str,
    ) -> Result<Message, String> {
        let id = Uuid::new_v4().to_string();
        let timestamp = Utc::now().to_rfc3339();

        self.conn.execute(
            "INSERT INTO conversations (id, agent_id, role, content, timestamp) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, agent_id, role, content, timestamp],
        ).map_err(|e| e.to_string())?;

        Ok(Message {
            id,
            role: role.to_string(),
            content: content.to_string(),
            timestamp,
        })
    }

    pub fn get_conversation(&self, agent_id: &str) -> Vec<Message> {
        let mut stmt = self.conn.prepare(
            "SELECT id, role, content, timestamp FROM conversations WHERE agent_id = ?1 ORDER BY timestamp ASC LIMIT 50"
        ).unwrap();

        let messages = stmt
            .query_map([agent_id], |row| {
                Ok(Message {
                    id: row.get(0)?,
                    role: row.get(1)?,
                    content: row.get(2)?,
                    timestamp: row.get(3)?,
                })
            })
            .unwrap();

        messages.filter_map(|m| m.ok()).collect()
    }
}

fn get_db_path() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));

    base.join("AgentOS").join("memory.db")
}
