use crate::models::*;
use crate::{establish_connection, internal_error};
use axum::{extract::Query, http::StatusCode, response::Json};
use diesel::prelude::*;

#[axum::debug_handler]
pub async fn update_todo(
    input_id: Query<UpdateParams>,
    Json(new_todo): Json<NewTodo>,
) -> Result<Json<Todo>, (StatusCode, String)> {
    use crate::schema::todos::dsl::*;
    let conn = &mut establish_connection();
    let check_id = input_id.0.id;

    let res = diesel::update(todos.filter(id.eq(check_id)))
        .set((task.eq(new_todo.task), description.eq(new_todo.description)))
        .returning(Todo::as_returning())
        .get_result(conn)
        .map_err(internal_error)?;

    Ok(Json(res))
}
