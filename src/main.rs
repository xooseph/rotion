use axum::{Router};

use rotion::controllers::book_controller::books_routers;

fn create_app() -> Router {
    Router::new()
        .merge(books_routers())
}

#[tokio::main]
async fn main() {
    let app = create_app();

    let listener = tokio::net::TcpListener::bind("localhost:3000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
}