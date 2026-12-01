use axum::http::StatusCode;
use serde_json::json;
use std::time::Duration;

use crate::state::AppState;
use super::couchdb::couch;

pub async fn initialize(s: &AppState) {
    for db in ["experiencias", "cupos"] {
        for attempt in 0..30 {
            if let Ok((code, _)) = couch(s, reqwest::Method::PUT, &format!("/{db}"), None).await {
                if code.is_success() || code == StatusCode::PRECONDITION_FAILED { break; }
            }
            if attempt == 29 { tracing::error!("No se pudo preparar base {db}"); }
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    }
    for (id, title, place, kind, cost, capacity, description, accent) in [
        ("ruta-flores", "Senderos de la Ruta de las Flores", "Apaneca, Ahuachapán", "Senderismo", 18, 12, "Un recorrido entre cafetales, miradores y naturaleza.", "forest"),
        ("cabana-niebla", "Cabaña entre las nubes", "Concepción de Ataco, Ahuachapán", "Alojamiento", 85, 4, "Descansá rodeado de montañas y aire fresco.", "mist"),
        ("cascadas", "Aventura en cascadas", "Juayúa, Sonsonate", "Aventura", 28, 10, "Caminata guiada hacia pozas y cascadas.", "water"),
        ("boqueron", "Miradores del Boquerón", "San Salvador", "Naturaleza", 15, 15, "Conocé paisajes volcánicos con un guía local.", "sunset"),
        ("campamento", "Noche bajo las estrellas", "Santa Ana", "Camping", 45, 8, "Una experiencia para conectar con el bosque.", "night"),
        ("manglares", "Ruta de manglares", "La Libertad", "Ecoturismo", 25, 6, "Conocé ecosistemas costeros y su biodiversidad.", "coast"),
    ] {
        let doc = json!({"_id":id,"type":"experiencia","title":title,"place":place,"kind":kind,"price":cost,"capacity":capacity,"description":description,"accent":accent});
        let _ = couch(s, reqwest::Method::PUT, &format!("/experiencias/{id}"), Some(doc)).await;
    }
}