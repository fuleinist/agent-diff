use crate::diff::{Change, ChangeType, DiffStats};
use serde::{Deserialize, Serialize};

pub struct JsonOutput;

impl JsonOutput {
    /// Convert diff to structured JSON
    pub fn serialize(changes: &[Change], stats: &DiffStats, before_name: &str, after_name: &str) -> String {
        let output = JsonDiffOutput {
            version: "1.0".to_string(),
            before: before_name.to_string(),
            after: after_name.to_string(),
            stats: JsonStats {
                added: stats.added,
                removed: stats.removed,
                modified: stats.modified,
                total: changes.len(),
            },
            changes: changes
                .iter()
                .map(|c| JsonChange {
                    change_type: match c.change_type {
                        ChangeType::Added => "added".to_string(),
                        ChangeType::Removed => "removed".to_string(),
                        ChangeType::Modified => "modified".to_string(),
                    },
                    path: c.path.clone(),
                    old_value: c.old_value.clone(),
                    new_value: c.new_value.clone(),
                })
                .collect(),
        };

        serde_json::to_string_pretty(&output).unwrap_or_else(|_| r#"{"error": "serialization failed"}"#.to_string())
    }
}

#[derive(Serialize, Deserialize)]
struct JsonDiffOutput {
    version: String,
    before: String,
    after: String,
    stats: JsonStats,
    changes: Vec<JsonChange>,
}

#[derive(Serialize, Deserialize)]
struct JsonStats {
    added: usize,
    removed: usize,
    modified: usize,
    total: usize,
}

#[derive(Serialize, Deserialize)]
struct JsonChange {
    change_type: String,
    path: String,
    old_value: Option<String>,
    new_value: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::Change;

    #[test]
    fn test_json_serialize() {
        let changes = vec![Change {
            change_type: ChangeType::Added,
            path: "memory.working[0]".to_string(),
            old_value: None,
            new_value: Some("value".to_string()),
            line_number: None,
        }];
        let stats = DiffStats {
            added: 1,
            removed: 0,
            modified: 0,
        };

        let json = JsonOutput::serialize(&changes, &stats, "before.json", "after.json");
        assert!(json.contains("added"));
        assert!(json.contains("memory.working[0]"));
    }
}