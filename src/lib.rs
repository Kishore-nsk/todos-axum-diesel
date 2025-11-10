use axum::{http::StatusCode, response::Json};
use diesel::prelude::*;
use dotenv::dotenv;
use std::env;

use crate::models::Todo;

pub mod models;
pub mod schema;

pub fn get_todos() -> Result<Json<Vec<Todo>>, (StatusCode, String)> {
    use crate::schema::todos;

    let conn = &mut establish_connection();
    let results = todos::table
        .select(Todo::as_select())
        .load(conn)
        .map_err(internal_error)?;

    Ok(Json(results))
}

pub async fn new_todo() {}

pub async fn update_todo() {}

pub async fn delete_todo() {}

pub fn establish_connection() -> PgConnection {
    dotenv().ok();
    let db_url = env::var("DATABASE_URL").expect("DB URL must be set");

    PgConnection::establish(&db_url).unwrap_or_else(|_| panic!("Error connecting to db"))
}

fn internal_error<E>(err: E) -> (StatusCode, String)
where
    E: std::error::Error,
{
    (StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
}
