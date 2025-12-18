use crate::server::schema::*;
use diesel::prelude::*;

#[derive(Debug, Queryable,Selectable)]
#[diesel(table_name = servers)]
pub struct Server {
    pub id: i32,
    pub ip_address: String,
    pub tag: Option<String>,
    pub group: Option<String>,
    pub env: Option<String>,
    pub is_active: Option<i32>,
    pub notes: Option<String>,
    pub service_port: Option<i32>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub deleted_at: Option<String>
}

#[derive(Debug, Insertable)]
#[diesel(table_name = servers)]
pub struct CreateServer {
    pub ip_address: String,
    pub tag: String,
    pub group: String,
    pub env: String,
    pub is_active: i32,
    pub service_port: i32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, AsChangeset)]
#[diesel(table_name = servers)]
pub struct UpdateServer {
    pub ip_address: String,
    pub tag: Option<String>,
    pub group: Option<String>,
    pub env: Option<String>,
    pub is_active: Option<i32>,
    pub notes: Option<String>,
    pub service_port: Option<i32>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Queryable,Selectable)]
#[diesel(table_name = servers)]
pub struct SearchServer {
    pub ip_address: Option<String>,
    pub tag: Option<String>,
    pub group: Option<String>,
    pub env: Option<String>,
}