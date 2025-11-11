use crate::models::*;
use crate::{establish_connection, internal_error};
use axum::{http::StatusCode, response::Json};
use diesel::prelude::*;

#[axum::debug_handler]
pub async fn get_todos() -> Result<Json<Vec<Todo>>, (StatusCode, String)> {
    use crate::schema::todos;

    let conn = &mut establish_connection();
    let results = todos::table
        .select(Todo::as_select())
        .load(conn)
        .map_err(internal_error)?;

    Ok(Json(results))
}
