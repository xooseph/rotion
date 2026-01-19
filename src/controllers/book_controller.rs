use axum::{Router, routing::get};

use crate::services::book_service::{get_book, list_books};

pub fn books_routers() -> Router {
    Router::new()
        .route("/books/{id}", get(get_book))
        .route("/list", get(list_books))
}