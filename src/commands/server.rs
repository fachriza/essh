use comfy_table::Table;
use chrono::Utc;
use termion::raw::IntoRawMode;

use std::{env,io::stdout,net::TcpListener};

use crate::server::model::*;
use crate::server::lib::ServerRepository;
use crate::helpers::ssh::SshConnection;

use clap::{arg, Args};

#[derive(Debug, Args)]
pub struct ServerArgs {
    /// server ip
    pub data: Option<String>,

    /// server environment
    #[arg(short, long)]
    pub env: Option<String>,

    /// server group
    #[arg(short, long)]
    pub group: Option<String>,

    /// server tag
    #[arg(short, long)]
    pub tag: Option<String>,

    /// service port
    #[arg(short, long)]
    pub port: Option<i32>,

    /// service notes
    #[arg(short, long)]
    pub note: Option<String>,

    /// ssh connect
    #[arg(short, long, default_value_t = false)]
    pub connect: bool,
}

fn print_table(servers: Vec<Server>) {
    let mut table:Table = Table::new();
    table
        .set_header(vec![
            "ip_address",
            "tag",
            "group",
            "env",
            "notes",
            "is_active",
            "service_port",
        ]);
    for server in servers {
        table.add_row(vec![
            server.ip_address,
            server.tag.unwrap_or("-".to_string()),
            server.group.unwrap_or("-".to_string()),
            server.env.unwrap_or("-".to_string()),
            server.notes.unwrap_or("-".to_string()),
            server.is_active.unwrap_or(0).to_string(),
            server.service_port.unwrap_or(0).to_string(),
        ]);
    }
    println!("{table}");
}

pub async fn list_server(args: &ServerArgs) {
    let server = ServerRepository::search_server(SearchServer{
        ip_address:args.data.clone(),
        env:args.env.clone(),
        tag:args.tag.clone(),
        group:args.group.clone(),
    }).unwrap();

    if args.connect {
        let  username = env::var("ESSH_USER")
            .expect("Missing environment variable 'ESSH_USER'");
        let key_path = env::var("ESSH_KEY_PATH")
            .expect("Missing environment variable 'ESSH_KEY_PATH'");
        match SshConnection::connect(
            &server[0].ip_address,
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

    let _ = print_table(server);
}

pub async fn add_server(args: &ServerArgs) {
    let date = Utc::now().naive_utc().to_string();
    let data = CreateServer {
        ip_address: args.data.clone().unwrap(),
        tag: args.tag.clone().unwrap(),
        group: args.group.clone().unwrap(),
        env: args.env.clone().unwrap(),
        is_active: 1,
        service_port: args.port.unwrap_or(0),
        created_at: date.clone(),
        updated_at: date,
    };
    let result = ServerRepository::create_server(data);
    if result.is_err() {
        dbg!(&result);
    }else{
        let server = ServerRepository::search_server(SearchServer{
            ip_address: args.data.clone(),
            env:args.env.clone(),
            tag:args.tag.clone(),
            group:args.group.clone(),
        }).unwrap();
        let _ = print_table(server);
    }
}

pub async fn update_server(args: &ServerArgs) {
    let date = Utc::now().naive_utc().to_string();
    let data = UpdateServer {
        ip_address: args.data.clone().unwrap(),
        tag: args.tag.clone(),
        group: args.group.clone(),
        env: args.env.clone(),
        is_active: Some(1),
        service_port: args.port,
        notes: args.note.clone(),
        updated_at: Some(date),
    };
    let result = ServerRepository::update_server(&data.ip_address, &data);
    if result.is_err() {
        dbg!(&result);
    }else{
        let server = ServerRepository::search_server(SearchServer{
            ip_address: args.data.clone(),
            env:args.env.clone(),
            tag:args.tag.clone(),
            group:args.group.clone(),
        }).unwrap();
        let _ = print_table(server);
    }
}

pub async fn remove_server(args: &ServerArgs) {
    let result = ServerRepository::delete_server(
        &args.data.clone().unwrap(),
    );
    if result.is_err() {
        dbg!(&result);
    }else{
        let server = ServerRepository::search_server(SearchServer{
            ip_address: Some(args.data.clone().unwrap()),
            env:args.env.clone(),
            tag:args.tag.clone(),
            group:args.group.clone(),
        }).unwrap();
        let _ = print_table(server);
    }
}

fn port_is_available(host:&String, port: &u16) -> bool {
    match TcpListener::bind(format!("{}:{}", host, port)) {
        Ok(_) => true, // Successfully bound, port is available
        Err(_) => false, // Binding failed, port is likely in use
    }
}

pub async fn check_server(args: &ServerArgs) {
    let servers = ServerRepository::search_server(SearchServer{
        ip_address: args.data.clone(),
        env:args.env.clone(),
        tag:args.tag.clone(),
        group:args.group.clone(),
    }).unwrap_or(Vec::new());

    for server in servers{
        let is_available = port_is_available(&server.ip_address, &(server.service_port.unwrap() as u16));

        if !is_available {
            println!("{} {}  is reachable", server.group.unwrap(), server.ip_address);
        }else{
            println!("{} {} is not reachable", server.group.unwrap(), server.ip_address);
        }
    }
}