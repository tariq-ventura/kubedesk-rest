use axum::extract::Path;
use axum::{Json, extract::State};
use serde::Serialize;

use crate::helpers::map_kubernetes_error::ApiError;
use crate::helpers::map_kubernetes_error::map_kubernetes_error;
use crate::namespace::domain::namespace::NamespaceSummary;
use crate::namespace::presentation::AppState;

#[derive(Serialize)]
pub(in crate::namespace) struct NamespaceResponse {
    name: String,
    status: String,
}

impl From<NamespaceSummary> for NamespaceResponse {
    fn from(ns: NamespaceSummary) -> Self {
        Self {
            name: ns.name,
            status: ns.status,
        }
    }
}

pub(in crate::namespace) async fn list_namespaces(
    Path(context): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<Vec<NamespaceResponse>>, ApiError> {
    let result = state
        .namespaces
        .list(&context)
        .await
        .map_err(map_kubernetes_error)?;

    let response = result.into_iter().map(NamespaceResponse::from).collect();

    Ok(Json(response))
}
