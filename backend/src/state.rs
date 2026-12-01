use std::sync::{Arc, atomic::AtomicU64};

#[derive(Clone)]
pub struct AppState {
    pub http: reqwest::Client,
    pub url: String,
    pub user: String,
    pub pass: String,
    pub admin_key: String,
    pub requests: Arc<AtomicU64>,
    pub errors: Arc<AtomicU64>,
    pub latency_ms: Arc<AtomicU64>,
}