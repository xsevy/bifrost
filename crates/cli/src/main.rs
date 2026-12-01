mod commands;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "bifrost", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "List installed browsers")]
    Browsers,
}

fn main() -> anyhow::Result<()> {
    match Cli::parse().command {
        Command::Browsers => commands::browsers::run(),
    }
}
