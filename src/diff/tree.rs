use serde_json::{Map, Value as JsonValue};
use std::collections::HashSet;

/// Tree-based diff for structured data (JSON)
pub struct TreeDiff;

impl TreeDiff {
    /// Diff two JSON values and return changes
    pub fn diff_json(old: &JsonValue, new: &JsonValue) -> Vec<TreeChange> {
        let mut changes = Vec::new();
        Self::diff_values("", old, new, &mut changes);
        changes
    }

    fn diff_values(path: &str, old: &JsonValue, new: &JsonValue, changes: &mut Vec<TreeChange>) {
        match (old, new) {
            // Both are objects
            (JsonValue::Object(old_map), JsonValue::Object(new_map)) => {
                Self::diff_objects(path, old_map, new_map, changes);
            }
            // Both are arrays
            (JsonValue::Array(old_arr), JsonValue::Array(new_arr)) => {
                Self::diff_arrays(path, old_arr, new_arr, changes);
            }
            // Values differ
            _ if old != new => {
                changes.push(TreeChange {
                    path: path.to_string(),
                    change_type: TreeChangeType::Modified,
                    old_value: Some(old.clone()),
                    new_value: Some(new.clone()),
                });
            }
            // Values are equal
            _ => {}
        }
    }

    fn diff_objects(
        path: &str,
        old_map: &Map<String, JsonValue>,
        new_map: &Map<String, JsonValue>,
        changes: &mut Vec<TreeChange>,
    ) {
        // Find removed keys
        for key in old_map.keys() {
            if !new_map.contains_key(key) {
                let child_path = Self::make_path(path, key);
                changes.push(TreeChange {
                    path: child_path,
                    change_type: TreeChangeType::Removed,
                    old_value: old_map.get(key).cloned(),
                    new_value: None,
                });
            }
        }

        // Find added and modified keys
        for (key, new_val) in new_map {
            let child_path = Self::make_path(path, key);
            match old_map.get(key) {
                Some(old_val) => {
                    Self::diff_values(&child_path, old_val, new_val, changes);
                }
                None => {
                    changes.push(TreeChange {
                        path: child_path,
                        change_type: TreeChangeType::Added,
                        old_value: None,
                        new_value: Some(new_val.clone()),
                    });
                }
            }
        }
    }

    fn diff_arrays(
        path: &str,
        old_arr: &[JsonValue],
        new_arr: &[JsonValue],
        changes: &mut Vec<TreeChange>,
    ) {
        let max_len = old_arr.len().max(new_arr.len());

        for i in 0..max_len {
            let item_path = format!("{}[{}]", path, i);
            match (old_arr.get(i), new_arr.get(i)) {
                // Both have item
                (Some(old_item), Some(new_item)) => {
                    if old_item != new_item {
                        Self::diff_values(&item_path, old_item, new_item, changes);
                    }
                }
                // Removed
                (Some(old_item), None) => {
                    changes.push(TreeChange {
                        path: item_path,
                        change_type: TreeChangeType::Removed,
                        old_value: Some(old_item.clone()),
                        new_value: None,
                    });
                }
                // Added
                (None, Some(new_item)) => {
                    changes.push(TreeChange {
                        path: item_path,
                        change_type: TreeChangeType::Added,
                        old_value: None,
                        new_value: Some(new_item.clone()),
                    });
                }
                _ => {}
            }
        }
    }

    fn make_path(parent: &str, key: &str) -> String {
        if parent.is_empty() {
            key.to_string()
        } else {
            format!("{}.{}", parent, key)
        }
    }

    /// Check if there are any changes
    pub fn has_changes(changes: &[TreeChange]) -> bool {
        !changes.is_empty()
    }

    /// Get unique paths with changes
    pub fn changed_paths(changes: &[TreeChange]) -> HashSet<String> {
        changes.iter().map(|c| c.path.clone()).collect()
    }
}

#[derive(Debug, Clone)]
pub struct TreeChange {
    pub path: String,
    pub change_type: TreeChangeType,
    pub old_value: Option<JsonValue>,
    pub new_value: Option<JsonValue>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TreeChangeType {
    Added,
    Removed,
    Modified,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_json_diff_added() {
        let old = json!({});
        let new = json!({"key": "value"});
        let changes = TreeDiff::diff_json(&old, &new);

        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].change_type, TreeChangeType::Added);
    }

    #[test]
    fn test_json_diff_modified() {
        let old = json!({"key": "old"});
        let new = json!({"key": "new"});
        let changes = TreeDiff::diff_json(&old, &new);

        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].change_type, TreeChangeType::Modified);
    }

    #[test]
    fn test_json_diff_nested() {
        let old = json!({"a": {"b": 1}});
        let new = json!({"a": {"b": 2}});
        let changes = TreeDiff::diff_json(&old, &new);

        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].path, "a.b");
        assert_eq!(changes[0].change_type, TreeChangeType::Modified);
    }
}