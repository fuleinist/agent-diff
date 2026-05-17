use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

use super::Snapshot;

/// Loads and parses snapshot files (JSON or YAML)
pub struct SnapshotLoader;

impl SnapshotLoader {
    /// Load a snapshot from a file
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Snapshot> {
        let path = path.as_ref();
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read snapshot file: {}", path.display()))?;

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        match ext.as_str() {
            "json" => Self::parse_json(&content),
            "yaml" | "yml" => Self::parse_yaml(&content),
            _ => Self::parse_auto(&content),
        }
    }

    /// Parse JSON format
    pub fn parse_json(content: &str) -> Result<Snapshot> {
        serde_json::from_str(content).context("Failed to parse JSON snapshot")
    }

    /// Parse YAML format
    pub fn parse_yaml(content: &str) -> Result<Snapshot> {
        serde_yaml::from_str(content).context("Failed to parse YAML snapshot")
    }

    /// Auto-detect format and parse
    pub fn parse_auto(content: &str) -> Result<Snapshot> {
        // Try JSON first
        if let Ok(snapshot) = serde_json::from_str::<Snapshot>(content) {
            return Ok(snapshot);
        }
        // Fall back to YAML
        serde_yaml::from_str(content).context("Failed to parse snapshot (tried JSON and YAML)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_json() {
        let json = r#"{
            "version": "1.0",
            "agent": "test-agent",
            "timestamp": "2026-05-17T08:00:00Z",
            "session_id": "test-123",
            "memory": {},
            "tool_history": [],
            "context_window": {"used": 1000, "limit": 100000}
        }"#;
        let snapshot = SnapshotLoader::parse_json(json).unwrap();
        assert_eq!(snapshot.agent, "test-agent");
        assert_eq!(snapshot.session_id, "test-123");
    }
}