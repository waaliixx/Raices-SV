use axum::{http::StatusCode, Json};
use serde_json::{json, Value};

pub type ApiResult<T> = Result<Json<T>, (StatusCode, Json<Value>)>;

pub fn err(
    code: StatusCode,
    message: &str,
) -> (StatusCode, Json<Value>) {
    (code, Json(json!({"error": message})))
}