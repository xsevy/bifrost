mod commands;

use clap::{Parser, Subcommand};
use commands::config::ConfigCommand;
use commands::open::OpenArgs;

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
    #[command(about = "Manage which browser, profile or container opens each link")]
    Config {
        #[command(subcommand)]
        command: ConfigCommand,
    },
    #[command(about = "Open a link in the browser, profile or container the config picks")]
    Open(OpenArgs),
    #[command(
        about = "Make bifrost the default browser, keeping the previous one for links no rule matches"
    )]
    Register,
}

fn main() -> anyhow::Result<()> {
    match Cli::parse().command {
        Command::Browsers {
            profiles,
            containers,
        } => commands::browsers::run(profiles, containers),
        Command::Config { command } => commands::config::run(command),
        Command::Open(args) => commands::open::run(args),
        Command::Register => commands::register::run(),
    }
}
