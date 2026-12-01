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
    Browsers {
        #[arg(long, help = "Also list each browser's profiles")]
        profiles: bool,
        #[arg(long, help = "Also list each profile's containers, implies --profiles")]
        containers: bool,
    },
}

fn main() -> anyhow::Result<()> {
    match Cli::parse().command {
        Command::Browsers {
            profiles,
            containers,
        } => commands::browsers::run(profiles, containers),
    }
}
