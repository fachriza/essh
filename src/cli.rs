mod commands{}

use clap::{Parser, Subcommand};
use crate::commands::{connect, ServerCommand};

#[derive(Parser)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    // Server Management
    Server(ServerCommand),
    // SSH Connect
    Connect(connect::ConnectArgs),
}