use axum::{Router};
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::{Connection, Sqlite, SqliteConnection, pool};

use rotion::controllers::book_controller::books_routers;

fn create_app() -> Router {
    Router::new()
        .merge(books_routers())
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error>{
    let app = create_app();

    let listener = tokio::net::TcpListener::bind("localhost:3000")
        .await
        .unwrap();

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect("sqlite://test.db").await?;

    let result = sqlx::query("CREATE TABLE IF NOT EXISTS users (id INTEGER PRIMARY KEY NOT NULL, name VARCHAR(250) NOT NULL);")
        .execute(&pool)
        .await.unwrap();

    println!("Create user table result: {:?}", result);


    Ok(())
}