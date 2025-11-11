use axum::{
    Router,
    routing::{delete, get, post, put},
};
use axum_diesel::handlers::{
    delete_handler::delete_todo, get_handler::get_todos, post_handler::new_todo,
    put_handler::update_todo,
};

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/todos", get(get_todos))
        .route("/todo", post(new_todo))
        .route("/todo", put(update_todo))
        .route("/todo", delete(delete_todo));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    println!("Listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
