use std::convert::TryFrom;
use std::env;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context};
use log::info;
use russh::keys::*;
use russh::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[derive(Clone)]
struct SshClient;

impl client::Handler for SshClient {
    type Error = anyhow::Error;

    async fn check_server_key(
        &mut self,
        _server_public_key: &PublicKey,
    ) -> anyhow::Result<bool, Self::Error> {
        Ok(true)
    }
}

pub struct SshConnection {
    session: client::Handle<SshClient>,
}

impl SshConnection {
    pub async fn connect(
        host: &str,
        port: u16,
        username: &str,
        key_path: &str,
        passphrase: Option<&str>,
    ) -> anyhow::Result<Self> {
        let client = SshClient;

        let config = client::Config {
            inactivity_timeout: Some(Duration::from_secs(60)),
            keepalive_interval: Some(Duration::from_secs(30)),
            ..Default::default()
        };

        // Load and validate the private key
        let key = load_secret_key(key_path, passphrase)?;

        let mut session = client::connect(
            Arc::new(config),
            (host, port),
            client,
        )
            .await
            .with_context(|| format!("Failed to connect to {}:{}", host, port))?;

        let pkw = PrivateKeyWithHashAlg::new(
            Arc::new(key),
            session.best_supported_rsa_hash().await?.flatten()
        );

        // Authenticate
        session
            .authenticate_publickey(username, pkw)
            .await
            .context("Authentication failed")?;

        Ok(SshConnection { session })
    }
    pub async fn call(&mut self, _command: &str) -> anyhow::Result<u32> {
        let mut channel = self.session.channel_open_session().await?;
        let (w, h) = termion::terminal_size()?;

        // Request an interactive PTY from the server
        channel
            .request_pty(
                false,
                &env::var("TERM").unwrap_or("xterm".into()),
                w as u32,
                h as u32,
                0,
                0,
                &[],
            )
            .await?;
        let _ = channel.request_shell(true).await;
        info!("PTY requested and shell started.");

        let code;
        let mut stdin = tokio_fd::AsyncFd::try_from(0)?;
        let mut stdout = tokio_fd::AsyncFd::try_from(1)?;
        let mut buf = vec![0; 4096];
        let mut stdin_closed = false;

        loop {
            // Handle one of the possible events:
            tokio::select! {
                // There's terminal input available from the user
                r = stdin.read(&mut buf), if !stdin_closed => {
                    match r {
                        Ok(0) => {
                            stdin_closed = true;
                            channel.eof().await?;
                        },
                        // Send it to the server
                        Ok(n) => channel.data(&buf[..n]).await?,
                        Err(e) => return Err(e.into()),
                    };
                },
                // There's an event available on the session channel
                Some(msg) = channel.wait() => {
                    match msg {
                        // Write data to the terminal
                        ChannelMsg::Data { ref data } => {
                            stdout.write_all(data).await?;
                            stdout.flush().await?;
                        }
                        // The command has returned an exit code
                        ChannelMsg::ExitStatus { exit_status } => {
                            code = exit_status;
                            if !stdin_closed {
                                channel.eof().await?;
                            }
                            break;
                        }
                        _ => {}
                    }
                },
            }
        }
        Ok(code)
    }

    pub async fn disconnect(self) -> anyhow::Result<()> {
        self.session
            .disconnect(Disconnect::ByApplication, "Goodbye", "English")
            .await
            .context("Failed to disconnect")
    }
}