use crate::diff::{Change, ChangeType, DiffStats};
use html_escape;

pub struct HtmlOutput;

impl HtmlOutput {
    /// Generate standalone HTML diff report
    pub fn generate(
        changes: &[Change],
        stats: &DiffStats,
        before_name: &str,
        after_name: &str,
    ) -> String {
        let mut html = String::new();

        html.push_str(HTML_HEADER);
        html.push_str(&format!(
            r#"<title>agent-diff: {} → {}</title>"#,
            html_escape::encode_text(before_name),
            html_escape::encode_text(after_name)
        ));
        html.push_str("</head><body>\n");

        // Header
        html.push_str(&format!(
            r#"<div class="header">
<h1>agent-diff</h1>
<p class="subtitle">Comparing: <span class="file">{}</span> → <span class="file">{}</span></p>
</div>"#,
            html_escape::encode_text(before_name),
            html_escape::encode_text(after_name)
        ));

        // Stats bar
        html.push_str(r#"<div class="stats-bar">"#);
        html.push_str(&format!(
            r#"<span class="stat added">+{} added</span>"#,
            stats.added
        ));
        html.push_str(&format!(
            r#"<span class="stat removed">-{} removed</span>"#,
            stats.removed
        ));
        html.push_str(&format!(
            r#"<span class="stat modified">~{} modified</span>"#,
            stats.modified
        ));
        html.push_str("</div>\n");

        // Changes list
        if changes.is_empty() {
            html.push_str(r#"<div class="no-changes"><p>No changes detected.</p></div>"#);
        } else {
            html.push_str(r#"<div class="changes">"#);

            for change in changes {
                let (symbol, class) = match change.change_type {
                    ChangeType::Added => ("+", "added"),
                    ChangeType::Removed => ("-", "removed"),
                    ChangeType::Modified => ("~", "modified"),
                };

                html.push_str(&format!(
                    r#"<div class="change {}">
<div class="change-header">
<span class="symbol">{}</span>
<span class="path">{}</span>
</div>"#,
                    class,
                    symbol,
                    html_escape::encode_text(&change.path)
                ));

                if let Some(ref old_val) = change.old_value {
                    html.push_str(&format!(
                        r#"<div class="value old">- {}</div>"#,
                        html_escape::encode_text(old_val)
                    ));
                }
                if let Some(ref new_val) = change.new_value {
                    html.push_str(&format!(
                        r#"<div class="value new">+ {}</div>"#,
                        html_escape::encode_text(new_val)
                    ));
                }

                html.push_str("</div>\n");
            }

            html.push_str("</div>\n");
        }

        html.push_str("</body></html>");

        html
    }
}

const HTML_HEADER: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<style>
* { box-sizing: border-box; margin: 0; padding: 0; }
body {
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
    background: #1a1a2e;
    color: #eee;
    padding: 2rem;
    line-height: 1.6;
}
.header { margin-bottom: 2rem; }
h1 { color: #22d3ee; font-size: 2rem; margin-bottom: 0.5rem; }
.subtitle { color: #888; }
.file { color: #fbbf24; }
.stats-bar {
    display: flex;
    gap: 1.5rem;
    margin-bottom: 2rem;
    padding: 1rem;
    background: #16213e;
    border-radius: 8px;
}
.stat { font-weight: bold; padding: 0.25rem 0.75rem; border-radius: 4px; }
.stat.added { background: #166534; color: #4ade80; }
.stat.removed { background: #991b1b; color: #f87171; }
.stat.modified { background: #854d0e; color: #fbbf24; }
.changes { display: flex; flex-direction: column; gap: 1rem; }
.change {
    background: #16213e;
    border-radius: 8px;
    overflow: hidden;
}
.change-header {
    display: flex;
    gap: 0.75rem;
    padding: 0.75rem 1rem;
    border-bottom: 1px solid #2d3a5a;
}
.symbol { font-weight: bold; font-size: 1.25rem; width: 1.5rem; }
.path { color: #22d3ee; font-family: 'SF Mono', Consolas, monospace; }
.value {
    padding: 0.5rem 1rem 0.5rem 3rem;
    font-family: 'SF Mono', Consolas, monospace;
    font-size: 0.9rem;
    white-space: pre-wrap;
    word-break: break-all;
}
.value.old { background: #450a0a; color: #fca5a5; }
.value.new { background: #14532d; color: #86efac; }
.change.added { border-left: 4px solid #4ade80; }
.change.removed { border-left: 4px solid #f87171; }
.change.modified { border-left: 4px solid #fbbf24; }
.no-changes {
    text-align: center;
    padding: 3rem;
    background: #16213e;
    border-radius: 8px;
    color: #888;
}
</style>
</head>
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::Change;

    #[test]
    fn test_html_generation() {
        let changes = vec![Change {
            change_type: ChangeType::Added,
            path: "memory.key".to_string(),
            old_value: None,
            new_value: Some("value".to_string()),
            line_number: None,
        }];
        let stats = DiffStats {
            added: 1,
            removed: 0,
            modified: 0,
        };

        let html = HtmlOutput::generate(&changes, &stats, "before.json", "after.json");
        assert!(html.contains("agent-diff"));
        assert!(html.contains("added"));
    }
}