use clap::{Args, Subcommand};

#[derive(Args)]
pub struct ServerCommand {
    #[command(subcommand)]
    pub action: ServerSubcommand,
}

#[derive(Subcommand)]
pub enum ServerSubcommand {
    /// Server add sub command
    Add(server::ServerArgs),
    /// Server list sub command
    List(server::ServerArgs),
    /// Server Check
    Check(server::ServerArgs),
    /// Server update sub command
    Update(server::ServerArgs),
    /// Server delete sub command
    Delete(server::ServerArgs),
}

#[derive(Args)]
pub struct SshCommand {
    #[command(subcommand)]
    pub action: SshSubcommand,
}
#[derive(Subcommand)]
pub enum SshSubcommand {
    /// Server add sub command
    Connect(connect::ConnectArgs),
}

pub mod server;
pub mod connect;