// @generated automatically by Diesel CLI.

diesel::table! {
    todos (id) {
        id -> Int4,
        task -> Varchar,
        description -> Varchar,
    }
}

diesel::table! {
    users (id) {
        id -> Int4,
        name -> Varchar,
        age -> Int4,
    }
}

diesel::allow_tables_to_appear_in_same_query!(todos, users,);
