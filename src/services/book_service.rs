use axum::{extract::Path, response::Json};
use serde_json::{Value, json};

use crate::errors::api_error::ApiError;

pub async fn get_book(Path(id): Path<u32>) -> Result<Json<Value>, ApiError> {
    if id > 10 {
        return Err(ApiError::NotFound);
    }

    Ok(Json(json!({
        "id": id, "name": "User"
    })))
}

pub async fn list_books() -> Result<Json<Value>, ApiError> {
    Err(ApiError::InternalError)
}