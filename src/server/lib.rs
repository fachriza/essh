use std::env;
use diesel::prelude::*;
use diesel::result::Error;
use crate::server::model::*;

pub struct ServerRepository {}

impl ServerRepository {
    fn establish_connection() -> SqliteConnection {
        let data_url = env::var("ESSH_DATA")
            .expect("Missing environment variable 'ESSH_DATA'");
        SqliteConnection::establish(data_url.as_str())
            .unwrap_or_else(|_| panic!("Error connecting to server.db"))
    }

    pub fn get_server(server_id: i32) -> Result<Option<Server>, Error> {
        use crate::server::schema::servers::dsl::servers;
        let connection = &mut ServerRepository::establish_connection();

        let server = servers
            .find(server_id)
            .select(Server::as_select())
            .first(connection)
            .optional();

        match server {
            Ok(Some(server)) => Ok(Some(server)),
            Ok(None) => Err(Error::NotFound),
            Err(_) => Err(Error::QueryBuilderError("Failed to get server connection".into())),
        }
    }

    pub fn all_server() -> Result<Vec<Server>, Error> {
        use crate::server::schema::servers::dsl::servers;
        let connection = &mut ServerRepository::establish_connection();

        let result = servers
            .select(Server::as_select())
            .load(connection)
            .optional();

        match result {
            Ok(Some(server)) => Ok(server),
            Ok(None) => Err(Error::NotFound),
            Err(_) => Err(Error::QueryBuilderError("Failed to get server connection".into())),
        }
    }

    pub fn create_server(payload: CreateServer) -> Result<Server, Error> {
        use crate::server::schema::servers::dsl::servers;
        let connection = &mut ServerRepository::establish_connection();

        let result = diesel::insert_into(servers)
            .values(payload)
            .get_result::<Server>(connection);

        match result {
            Ok(server) => Ok(server),
            Err(e) => Err(e.into()),
        }
    }

    pub fn update_server(data_ip: &String, update_data: &UpdateServer) -> Result<bool, Error> {
        use crate::server::schema::servers::dsl::*;
        let connection = &mut ServerRepository::establish_connection();

        let result = diesel::update(servers)
        .filter(ip_address.eq(data_ip))
        .set::<&UpdateServer>(update_data)
        .execute(connection);

        match result {
            Ok(_) => Ok(true),
            Err(e) => Err(e.into()),
        }
    }

    pub fn delete_server(data_ip: &String) -> Result<bool, Error> {
        use crate::server::schema::servers::dsl::*;
        let connection = &mut ServerRepository::establish_connection();

        let result = diesel::delete(servers)
            .filter(ip_address.eq(data_ip))
            .execute(connection);

        match result {
            Ok(_) => Ok(true),
            Err(e) => Err(e.into()),
        }
    }

    pub fn search_server(data: SearchServer) -> Result<Vec<Server>, Error> {
        use crate::server::schema::servers::dsl::*;
        let connection = &mut ServerRepository::establish_connection();

        let mut query = servers.into_boxed();
        if data.ip_address != None {
            query = query.filter(ip_address.like(format!("%{}%", data.ip_address.unwrap())));
        }
        if data.env != None {
            query = query.filter(env.like(format!("%{}%", data.env.unwrap())));
        }
        if data.tag != None {
            query = query.filter(tag.like(format!("%{}%", data.tag.unwrap())));
        }
        if data.group != None {
            query = query.filter(group.like(format!("%{}%", data.group.unwrap())));
        }

        let result = query
            .select(Server::as_select())
            .load(connection)
            .optional();

        match result {
            Ok(Some(server)) => Ok(server),
            Ok(None) => Err(Error::NotFound),
            Err(_) => Err(Error::QueryBuilderError("Failed to get server connection".into()))
        }
    }
}