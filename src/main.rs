mod cli;
mod commands;
mod diff;
mod output;
mod snapshot;

use anyhow::Result;
use clap::Parser;
use cli::Cli;
use commands::{diff_cmd, init_cmd, snapshot_cmd, stats_cmd};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        cli::Commands::Diff {
            before,
            after,
            output,
            format,
            color,
            context,
        } => diff_cmd(&before, &after, output.as_deref(), format, color, context)?,
        cli::Commands::Snapshot { input, output } => snapshot_cmd(&input, output.as_deref())?,
        cli::Commands::Stats { input } => stats_cmd(&input)?,
        cli::Commands::Init => init_cmd()?,
    }

    Ok(())
}