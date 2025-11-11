use axum::http::StatusCode;
use diesel::prelude::*;
use dotenv::dotenv;
use std::env;

pub mod handlers;
pub mod models;
pub mod schema;

pub fn establish_connection() -> PgConnection {
    dotenv().ok();
    let db_url = env::var("DATABASE_URL").expect("DB URL must be set");

    PgConnection::establish(&db_url).unwrap_or_else(|_| panic!("Error connecting to db"))
}

pub fn internal_error<E>(err: E) -> (StatusCode, String)
where
    E: std::error::Error,
{
    (StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
}
