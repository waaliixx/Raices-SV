use std::{
    env,
    sync::{Arc, atomic::AtomicU64},
    time::Duration,
};

use crate::state::AppState;

pub fn create_state() -> AppState {
    AppState {
        http: reqwest::Client::builder()
            .timeout(Duration::from_secs(8))
            .build()
            .unwrap(),

        url: env::var("COUCHDB_URL")
            .unwrap_or("http://localhost:5984".into()),

        user: env::var("COUCHDB_USER")
            .unwrap_or("admin".into()),

        pass: env::var("COUCHDB_PASSWORD")
            .unwrap_or_default(),

        admin_key: env::var("ADMIN_KEY")
            .unwrap_or_default(),

        requests: Arc::new(AtomicU64::new(0)),
        errors: Arc::new(AtomicU64::new(0)),
        latency_ms: Arc::new(AtomicU64::new(0)),
    }
}

pub fn get_port() -> String {
    env::var("PORT").unwrap_or("8080".into())
}