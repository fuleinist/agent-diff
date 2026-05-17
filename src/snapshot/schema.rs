use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;

/// Snapshot schema for AI agent context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    /// Schema version
    pub version: String,
    /// Agent identifier (e.g., "claude-code", "cursor", "codex")
    pub agent: String,
    /// Snapshot creation timestamp
    pub timestamp: DateTime<Utc>,
    /// Session identifier
    pub session_id: String,
    /// Working memory items
    pub memory: MemoryState,
    /// Tool usage history
    pub tool_history: Vec<ToolCall>,
    /// Context window usage
    pub context_window: ContextWindow,
    /// Additional metadata
    #[serde(default)]
    pub metadata: JsonValue,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MemoryState {
    #[serde(default)]
    pub working: Vec<MemoryItem>,
    #[serde(default)]
    pub longterm: Vec<MemoryItem>,
    #[serde(default)]
    pub shortterm: Vec<MemoryItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryItem {
    pub id: String,
    pub key: String,
    pub value: JsonValue,
    #[serde(default)]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub accessed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub tool: String,
    pub input: JsonValue,
    #[serde(default)]
    pub output: Option<JsonValue>,
    pub timestamp: DateTime<Utc>,
    pub success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextWindow {
    pub used: u64,
    pub limit: u64,
}

impl Snapshot {
    /// Calculate token usage percentage
    pub fn token_usage_percent(&self) -> f64 {
        if self.context_window.limit == 0 {
            return 0.0;
        }
        (self.context_window.used as f64 / self.context_window.limit as f64) * 100.0
    }

    /// Get total memory item count
    pub fn total_memory_items(&self) -> usize {
        self.memory.working.len() + self.memory.longterm.len() + self.memory.shortterm.len()
    }
}