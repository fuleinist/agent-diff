use crate::snapshot::SnapshotLoader;
use anyhow::{Context, Result};
use std::path::Path;

pub fn stats_cmd(input_path: &Path) -> Result<()> {
    let snapshot = SnapshotLoader::load(input_path)
        .with_context(|| format!("Failed to load: {}", input_path.display()))?;

    println!("Snapshot Statistics");
    println!("===================");
    println!();
    println!("Agent: {}", snapshot.agent);
    println!("Session: {}", snapshot.session_id);
    println!("Timestamp: {}", snapshot.timestamp);
    println!();
    println!("Memory Items:");
    println!("  Working: {}", snapshot.memory.working.len());
    println!("  Long-term: {}", snapshot.memory.longterm.len());
    println!("  Short-term: {}", snapshot.memory.shortterm.len());
    println!("  Total: {}", snapshot.total_memory_items());
    println!();
    println!("Tool History: {} calls", snapshot.tool_history.len());
    println!();
    println!("Context Window:");
    println!("  Used: {} tokens", snapshot.context_window.used);
    println!("  Limit: {} tokens", snapshot.context_window.limit);
    println!("  Usage: {:.1}%", snapshot.token_usage_percent());

    Ok(())
}