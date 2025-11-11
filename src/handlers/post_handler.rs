use crate::establish_connection;
use crate::models::*;
use axum::{http::StatusCode, response::Json};
use diesel::prelude::*;

#[axum::debug_handler]
pub async fn new_todo(Json(new_todo): Json<NewTodo>) -> Result<Json<Todo>, (StatusCode, String)> {
    use crate::schema::todos;

    let conn = &mut establish_connection();
    let res = diesel::insert_into(todos::table)
        .values(new_todo)
        .returning(Todo::as_returning())
        .get_result(conn)
        .unwrap();

    Ok(Json(res))
}
