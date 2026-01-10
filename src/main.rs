use axum::{routing::{Router, get}};

#[tokio::main]

async fn main() {
    let app = Router::new().route("/", get(home));

    let listener = tokio::net::TcpListener::bind("localhost:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn home() -> &'static str{
    "Mi primer API con Rust."
}