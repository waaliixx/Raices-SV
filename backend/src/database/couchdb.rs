use axum::{http::StatusCode, Json};
use serde_json::{json, Value};

use crate::state::AppState;
use crate::errors::err;

pub async fn couch(
    s: &AppState,
    method: reqwest::Method,
    path: &str,
    body: Option<Value>,
) -> Result<(StatusCode, Value), (StatusCode, Json<Value>)> {

    let mut request = s.http
        .request(method, format!("{}{}", s.url, path))
        .basic_auth(&s.user, Some(&s.pass));

    if let Some(v) = body {
        request = request.json(&v);
    }

    let res = request.send().await.map_err(|_| {
        err(
            StatusCode::SERVICE_UNAVAILABLE,
            "CouchDB no disponible",
        )
    })?;

    let status = StatusCode::from_u16(res.status().as_u16())
        .unwrap_or(StatusCode::BAD_GATEWAY);

    let value = res.json::<Value>()
        .await
        .unwrap_or(json!({}));

    Ok((status, value))
}