# agent-diff — SPEC.md

## 1. Concept & Vision

A CLI diff tool for AI agent context snapshots — helps developers understand what changed between agent runs, compare memory states, and track agent evolution over time. Feels like a specialized `git diff` for agent memory.

## 2. Design Language

- **Aesthetic**: Terminal-first, minimal chrome. Dark theme default.
- **Colors**: 
  - Additions: green (#4ade80)
  - Deletions: red (#f87171)
  - Modifications: yellow (#fbbf24)
  - Headers: cyan (#22d3ee)
  - Neutral: white/gray
- **Typography**: Monospace (system terminal font)
- **Motion**: Instant updates, no animations — snappy TUI

## 3. Layout & Structure

```
┌─ agent-diff ──────────────────────────────────────┐
│ [header: file1 → file2 metadata]                  │
├───────────────────────────────────────────────────┤
│ diff view                                         │
│   + added line (green)                            │
│   - removed line (red)                             │
│   ~ modified line (yellow, shows before→after)     │
├───────────────────────────────────────────────────┤
│ [footer: stats: +X -Y ~Z]                        │
└───────────────────────────────────────────────────┘
```

## 4. Features & Interactions

### Core Commands

1. **diff** `<snapshot-a> <snapshot-b>` — Compare two snapshots
   - `-o/--output <file>` — Save diff report
   - `--format <json|html|term>` — Output format (default: term)
   - `--color <always|never|auto>` — Color control
   - `--context <n>` — Lines of context around changes

2. **snapshot** `<dir>` — Create snapshot from agent context directory

3. **stats** `<snapshot>` — Show statistics for a snapshot

### Snapshot Format (JSON)
```json
{
  "version": "1.0",
  "agent": "claude-code",
  "timestamp": "2026-05-17T08:27:00Z",
  "sessionId": "abc123",
  "memory": {
    "working": [...],
    "longterm": [...],
    "shortterm": [...]
  },
  "toolHistory": [...],
  "contextWindow": {
    "used": 45000,
    "limit": 200000
  },
  "metadata": {}
}
```

### Diff Output Types
- **Terminal**: TUI with ratatui showing side-by-side or unified diff
- **JSON**: Structured diff with change types and locations
- **HTML**: Standalone HTML report with syntax highlighting

## 5. Component Inventory

### CLI Arguments Parser
- Subcommands: diff, snapshot, stats, init
- Global flags: --help, --version, --verbose
- Per-command flags as specified above

### Snapshot Loader
- Supports JSON and YAML formats
- Validates schema version
- Handles missing fields gracefully

### Diff Engine
- Tree-aware diffing (not just line-based)
- Detects: added, removed, modified, moved nodes
- Groups changes by section (memory, tools, metadata)

### Terminal UI (ratatui)
- Scrollable diff view
- Search/filter by change type
- Collapse/expand sections
- Copy diff to clipboard

### Export Module
- JSON: Full structured diff
- HTML: Styled single-file report
- Terminal: ANSI-colored output

## 6. Technical Approach

### Stack
- **Language**: Rust
- **CLI**: clap
- **TUI**: ratatui + crossterm
- **Serialization**: serde + serde_json + serde_yaml
- **Diffing**: similar (text diff) + custom tree diff
- **Error handling**: anyhow + thiserror

### Project Structure
```
agent-diff/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── cli.rs
│   ├── commands/
│   │   ├── mod.rs
│   │   ├── diff.rs
│   │   ├── snapshot.rs
│   │   └── stats.rs
│   ├── snapshot/
│   │   ├── mod.rs
│   │   ├── loader.rs
│   │   └── schema.rs
│   ├── diff/
│   │   ├── mod.rs
│   │   ├── engine.rs
│   │   └── tree.rs
│   ├── output/
│   │   ├── mod.rs
│   │   ├── term.rs
│   │   ├── json.rs
│   │   └── html.rs
│   └── ui/
│       ├── mod.rs
│       └── tui.rs
└── examples/
    └── sample-snapshot.json
```

### Build Verification
- `cargo build` — compiles without errors
- `cargo test` — unit tests pass
- Binary runs: `agent-diff diff file1.json file2.json`

## 7. Acceptance Criteria

- [ ] CLI parses subcommands and flags correctly
- [ ] Loads JSON and YAML snapshot files
- [ ] Diff engine produces correct add/remove/modify detection
- [ ] Terminal output renders with colors
- [ ] JSON export produces valid structured output
- [ ] HTML export produces standalone styled report
- [ ] `cargo build --release` succeeds
- [ ] Binary size < 5MB release