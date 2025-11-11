use crate::establish_connection;
use crate::models::*;
use axum::{extract::Query, http::StatusCode, response::Json};
use diesel::prelude::*;

pub async fn delete_todo(
    input_id: Query<UpdateParams>,
) -> Result<Json<String>, (StatusCode, String)> {
    use crate::schema::todos::dsl::*;
    let connection = &mut establish_connection();
    let check_id = input_id.0.id;

    let res = diesel::delete(todos.filter(id.eq(check_id)))
        .execute(connection)
        .expect("Error deleting user");
    Ok(Json(format!("Deleted {} user", res)))
}
