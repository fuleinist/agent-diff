use similar::{ChangeTag, TextDiff};
use std::collections::HashSet;

/// Represents a change in the diff
#[derive(Debug, Clone)]
pub struct Change {
    pub change_type: ChangeType,
    pub path: String,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
    pub line_number: Option<(usize, usize)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ChangeType {
    Added,
    Removed,
    Modified,
}

/// Result of diffing two values
#[derive(Debug, Clone)]
pub struct DiffResult {
    pub changes: Vec<Change>,
    pub stats: DiffStats,
}

#[derive(Debug, Clone, Default)]
pub struct DiffStats {
    pub added: usize,
    pub removed: usize,
    pub modified: usize,
}

impl DiffResult {
    pub fn new(changes: Vec<Change>) -> Self {
        let stats = DiffStats::from_changes(&changes);
        Self { changes, stats }
    }
}

impl DiffStats {
    fn from_changes(changes: &[Change]) -> Self {
        let mut stats = Self::default();
        for c in changes {
            match c.change_type {
                ChangeType::Added => stats.added += 1,
                ChangeType::Removed => stats.removed += 1,
                ChangeType::Modified => stats.modified += 1,
            }
        }
        stats
    }
}

/// Text-based diff using similar crate
pub struct DiffEngine;

impl DiffEngine {
    /// Perform text diff between two strings
    pub fn text_diff(old: &str, new: &str) -> Vec<Change> {
        let diff = TextDiff::from_lines(old, new);
        let mut changes = Vec::new();

        for (idx, op) in diff.iter_all_changes().enumerate() {
            let change_type = match op.tag() {
                ChangeTag::Delete => ChangeType::Removed,
                ChangeTag::Insert => ChangeType::Added,
                ChangeTag::Equal => continue,
            };

            changes.push(Change {
                change_type,
                path: format!("line:{}", idx + 1),
                old_value: if op.tag() == ChangeTag::Delete {
                    Some(op.value().to_string())
                } else {
                    None
                },
                new_value: if op.tag() == ChangeTag::Insert {
                    Some(op.value().to_string())
                } else {
                    None
                },
                line_number: None,
            });
        }

        changes
    }

    /// Compute diff statistics
    pub fn stats(changes: &[Change]) -> DiffStats {
        DiffStats::from_changes(changes)
    }

    /// Check if there are any changes
    pub fn has_changes(changes: &[Change]) -> bool {
        !changes.is_empty()
    }

    /// Get unique paths with changes
    pub fn changed_paths(changes: &[Change]) -> HashSet<String> {
        changes.iter().map(|c| c.path.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_diff() {
        let old = "line1\nline2\nline3";
        let new = "line1\nmodified\nline3";
        let changes = DiffEngine::text_diff(old, new);

        assert!(!changes.is_empty());
        assert!(changes.iter().any(|c| matches!(c.change_type, ChangeType::Modified)));
    }

    #[test]
    fn test_no_changes() {
        let text = "same\ncontent\nhere";
        let changes = DiffEngine::text_diff(text, text);
        assert!(changes.is_empty());
    }
}