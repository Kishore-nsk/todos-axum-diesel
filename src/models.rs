use diesel::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Queryable, Selectable, Serialize, Deserialize)]
#[diesel(table_name=crate::schema::todos)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Todo {
    pub id: i32,
    pub task: String,
    pub description: String,
}

#[derive(Insertable)]
#[diesel(table_name=crate::schema::todos)]
pub struct NewTodo {
    pub task: String,
    pub description: String,
}
