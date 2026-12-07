use axum::Json;
use axum::Router;
use axum::routing::get;
use serde::Serialize;

use crate::clusters;
use crate::namespace::namespaces_router;
use crate::pod::pods_router;

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

pub fn main_router() -> Router {
    Router::new()
        .nest("/api/v1/clusters", clusters::cluster_router())
        .nest(
            "/api/v1/clusters/{name}/namespaces/{namespace}/pods",
            pods_router(),
        )
        .nest("/api/v1/clusters/{name}/namespaces", namespaces_router())
        .route("/healthz", get(health))
}
