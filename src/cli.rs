use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "agent-diff",
    about = "Diff tool for AI agent context snapshots",
    version,
    author
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Diff {
        /// First snapshot file (before)
        #[arg(value_name = "BEFORE")]
        before: PathBuf,
        /// Second snapshot file (after)
        #[arg(value_name = "AFTER")]
        after: PathBuf,
        /// Output file for diff report
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Output format
        #[arg(short, long, value_enum, default_value_t = OutputFormat::Term)]
        format: OutputFormat,
        /// Color output mode
        #[arg(long, value_enum, default_value_t = ColorMode::Auto)]
        color: ColorMode,
        /// Number of context lines around changes
        #[arg(short, long, default_value_t = 3)]
        context: usize,
    },
    Snapshot {
        /// Input directory or file to snapshot
        #[arg(value_name = "INPUT")]
        input: PathBuf,
        /// Output file for snapshot
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    Stats {
        /// Snapshot file to analyze
        #[arg(value_name = "INPUT")]
        input: PathBuf,
    },
    Init,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OutputFormat {
    Term,
    Json,
    Html,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ColorMode {
    Always,
    Never,
    Auto,
}