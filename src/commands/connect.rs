use clap::{Args};
use std::io::stdout;
use termion::raw::IntoRawMode;
use std::env;

use crate::helpers::ssh::SshConnection;

#[derive(Debug, Args)]
pub struct ConnectArgs {
    /// server ip
    pub ip: Option<String>,

    /// server tag
    #[arg(short, long)]
    pub tag: Option<String>,

    /// ssh username
    #[arg(short, long)]
    pub username: Option<String>,

    /// ssh key_path
    #[arg(short, long)]
    pub key_path: Option<String>,
}

pub async fn connect(args: &ConnectArgs){
    let mut username = env::var("ESSH_USER")
        .expect("Missing environment variable 'ESSH_USER'");
    let mut key_path = env::var("ESSH_KEY_PATH")
        .expect("Missing environment variable 'ESSH_KEY_PATH'");

    if let Some(u) = &args.username{
        username = u.to_string();
    }

    if let Some(k) = &args.key_path{
        key_path = k.to_string();
    }

    match SshConnection::connect(
        &args.ip.as_deref().unwrap(),
        22,
        username.as_str(),
        key_path.as_str(),
        None,
    ).await {
        Ok(mut ssh) => {
            let _raw_term = stdout().into_raw_mode().unwrap();
            ssh.call("").await.unwrap();
            ssh.disconnect().await.unwrap();       
        },
        Err(e) => { println!("{}", e); }
    }
}