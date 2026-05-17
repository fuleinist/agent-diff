use crate::cli::{ColorMode, OutputFormat};
use crate::diff::DiffEngine;
use crate::output::{HtmlOutput, JsonOutput, TermOutput};
use crate::snapshot::SnapshotLoader;
use anyhow::{Context, Result};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

pub fn diff_cmd(
    before_path: &Path,
    after_path: &Path,
    output_path: Option<&Path>,
    format: OutputFormat,
    color: ColorMode,
    _context: usize,
) -> Result<()> {
    // Load snapshots
    let before = SnapshotLoader::load(before_path)
        .with_context(|| format!("Failed to load: {}", before_path.display()))?;
    let after = SnapshotLoader::load(after_path)
        .with_context(|| format!("Failed to load: {}", after_path.display()))?;

    // Serialize to JSON for diffing
    let before_json = serde_json::to_string_pretty(&before)?;
    let after_json = serde_json::to_string_pretty(&after)?;

    // Perform diff
    let changes = DiffEngine::text_diff(&before_json, &after_json);
    let stats = DiffEngine::stats(&changes);

    let before_name = before_path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("before");
    let after_name = after_path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("after");

    // Generate output
    let content = match format {
        OutputFormat::Term => {
            let mut buf = Vec::new();
            let use_color = match color {
                ColorMode::Always => true,
                ColorMode::Never => false,
                ColorMode::Auto => true, // Assume tty for better UX
            };
            TermOutput::write(&changes, &stats, before_name, after_name, &mut buf, use_color)?;
            String::from_utf8(buf).context("Invalid UTF-8 in output")?
        }
        OutputFormat::Json => JsonOutput::serialize(&changes, &stats, before_name, after_name),
        OutputFormat::Html => {
            HtmlOutput::generate(&changes, &stats, before_name, after_name)
        }
    };

    // Write output
    match output_path {
        Some(path) => {
            let file = File::create(path)
                .with_context(|| format!("Failed to create: {}", path.display()))?;
            let mut writer = BufWriter::new(file);
            writer.write_all(content.as_bytes())?;
            println!("Diff written to: {}", path.display());
        }
        None => {
            println!("{}", content);
        }
    }

    Ok(())
}