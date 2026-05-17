use anyhow::Result;
use std::fs;
use std::path::Path;

pub fn init_cmd() -> Result<()> {
    let here = Path::new(".");
    
    // Create example before snapshot
    let before = r#"{
  "version": "1.0",
  "agent": "claude-code",
  "timestamp": "2026-05-17T10:00:00Z",
  "session_id": "session-001",
  "memory": {
    "working": [
      {
        "id": "mem-001",
        "key": "project_name",
        "value": "agent-diff",
        "created_at": "2026-05-17T10:00:00Z"
      }
    ],
    "longterm": [],
    "shortterm": []
  },
  "tool_history": [
    {
      "tool": "read",
      "input": {"path": "src/main.rs"},
      "output": {"lines": 50},
      "timestamp": "2026-05-17T10:00:00Z",
      "success": true
    }
  ],
  "context_window": {
    "used": 45000,
    "limit": 200000
  },
  "metadata": {}
}"#;

    // Create example after snapshot
    let after = r#"{
  "version": "1.0",
  "agent": "claude-code",
  "timestamp": "2026-05-17T10:30:00Z",
  "session_id": "session-001",
  "memory": {
    "working": [
      {
        "id": "mem-001",
        "key": "project_name",
        "value": "agent-diff"
      },
      {
        "id": "mem-002",
        "key": "feature_added",
        "value": "diff engine"
      }
    ],
    "longterm": [],
    "shortterm": []
  },
  "tool_history": [
    {
      "tool": "read",
      "input": {"path": "src/main.rs"},
      "output": {"lines": 50},
      "timestamp": "2026-05-17T10:00:00Z",
      "success": true
    },
    {
      "tool": "write",
      "input": {"path": "src/diff.rs", "content": "..."},
      "output": {"bytes": 1200},
      "timestamp": "2026-05-17T10:30:00Z",
      "success": true
    }
  ],
  "context_window": {
    "used": 52000,
    "limit": 200000
  },
  "metadata": {}
}"#;

    let before_path = here.join("snapshot-before.json");
    let after_path = here.join("snapshot-after.json");

    fs::write(&before_path, before)?;
    fs::write(&after_path, after)?;

    println!("Created example snapshots:");
    println!("  - {}", before_path.display());
    println!("  - {}", after_path.display());
    println!();
    println!("Try: agent-diff diff snapshot-before.json snapshot-after.json");

    Ok(())
}