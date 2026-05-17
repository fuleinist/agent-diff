use crate::diff::{Change, ChangeType, DiffStats};
use std::io::{self, Write};

/// ANSI color codes
const GREEN: &str = "\x1b[32m";
const RED: &str = "\x1b[31m";
const YELLOW: &str = "\x1b[33m";
const CYAN: &str = "\x1b[36m";
const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";

pub struct TermOutput;

impl TermOutput {
    /// Write diff output to terminal
    pub fn write<W: Write>(
        changes: &[Change],
        stats: &DiffStats,
        before_name: &str,
        after_name: &str,
        writer: &mut W,
        color: bool,
    ) -> io::Result<()> {
        // Header
        let prefix = if color { BOLD } else { "" };
        let suffix = if color { RESET } else { "" };
        let cyan = if color { CYAN } else { "" };
        
        writeln!(writer, "{}┌─ agent-diff: {} → {}{}", prefix, before_name, after_name, suffix)?;
        writeln!(writer, "{}│ Context snapshot comparison{}", cyan, suffix)?;
        writeln!(writer, "{}└─{}─{}─{}─", cyan, "─".repeat(40), suffix, cyan)?;
        writeln!(writer, "{}", suffix)?;

        if changes.is_empty() {
            writeln!(writer, "No changes detected.")?;
        } else {
            // Group changes
            let mut added: Vec<&Change> = Vec::new();
            let mut removed: Vec<&Change> = Vec::new();
            let mut modified: Vec<&Change> = Vec::new();

            for c in changes {
                match c.change_type {
                    ChangeType::Added => added.push(c),
                    ChangeType::Removed => removed.push(c),
                    ChangeType::Modified => modified.push(c),
                }
            }

            // Show added
            if !added.is_empty() {
                Self::write_section(writer, "+", "ADDED", GREEN, &added, color)?;
            }

            // Show removed
            if !removed.is_empty() {
                Self::write_section(writer, "-", "REMOVED", RED, &removed, color)?;
            }

            // Show modified
            if !modified.is_empty() {
                Self::write_section(writer, "~", "MODIFIED", YELLOW, &modified, color)?;
            }
        }

        // Footer with stats
        writeln!(writer)?;
        Self::write_stats(writer, stats, color)?;

        Ok(())
    }

    fn write_section<W: Write>(
        writer: &mut W,
        prefix: &str,
        label: &str,
        color_code: &str,
        changes: &[&Change],
        color: bool,
    ) -> io::Result<()> {
        let bold = if color { BOLD } else { "" };
        let reset = if color { RESET } else { "" };
        let colored = if color { color_code } else { "" };

        writeln!(writer, "{}{}{} {}", bold, colored, format!("{} {}", prefix, label), reset)?;

        for change in changes {
            writeln!(writer, "  {}{}  {}{}", colored, prefix, change.path, reset)?;

            if let Some(ref old_val) = change.old_value {
                let red = if color { RED } else { "" };
                writeln!(writer, "    {}{}  - {}{}", red, colored, old_val, reset)?;
            }
            if let Some(ref new_val) = change.new_value {
                let green = if color { GREEN } else { "" };
                writeln!(writer, "    {}{}  + {}{}", green, colored, new_val, reset)?;
            }
        }

        writeln!(writer)?;
        Ok(())
    }

    fn write_stats<W: Write>(writer: &mut W, stats: &DiffStats, color: bool) -> io::Result<()> {
        let cyan = if color { CYAN } else { "" };
        let bold = if color { BOLD } else { "" };
        let reset = if color { RESET } else { "" };
        let green = if color { GREEN } else { "" };
        let red = if color { RED } else { "" };
        let yellow = if color { YELLOW } else { "" };

        writeln!(writer, "{}Stats:{}", cyan, reset)?;
        writeln!(writer, "  {}{}+ {} added{}", green, bold, stats.added, reset)?;
        writeln!(writer, "  {}{}- {} removed{}", red, bold, stats.removed, reset)?;
        writeln!(writer, "  {}{}~ {} modified{}", yellow, bold, stats.modified, reset)?;
        Ok(())
    }
}