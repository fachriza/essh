mod cli;
mod commands;
mod server;
mod helpers;

use clap::Parser;
use cli::{Cli, Commands};
use commands::server::*;
use commands::connect::*;

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    let cli:Cli = Cli::parse();
    match &cli.command {
        Commands::Server(server_cmd) => match &server_cmd.action {
            commands::ServerSubcommand::List(args) => list_server(&args).await,
            commands::ServerSubcommand::Add(args) => add_server(&args).await,
            commands::ServerSubcommand::Check(args) => check_server(&args).await,
            commands::ServerSubcommand::Update(args) => update_server(&args).await,
            commands::ServerSubcommand::Delete(args) => remove_server(&args).await,
        },
        Commands::Connect(args) => connect(&args).await,
    };
    Ok(())
}