use axum::Json;
use axum::extract::{Path, Query, State};
use serde::{Deserialize, Serialize};

use crate::helpers::map_kubernetes_error::ApiError;
use crate::helpers::map_kubernetes_error::map_kubernetes_error;
use crate::pod::domain::pod_logs::PodLogs;
use crate::pod::presentation::AppState;

#[derive(Deserialize)]
pub(in crate::pod::presentation) struct PodLogsQuery {
    container: String,
}

#[derive(Serialize)]
pub(in crate::pod::presentation) struct PodLogsResponse {
    pod_name: String,
    container: String,
    content: String,
}

impl From<PodLogs> for PodLogsResponse {
    fn from(value: PodLogs) -> Self {
        Self {
            pod_name: value.pod_name,
            container: value.container,
            content: value.content,
        }
    }
}

pub(in crate::pod::presentation) async fn get_pod_logs(
    Path((context, namespace, pod_name)): Path<(String, String, String)>,
    Query(query): Query<PodLogsQuery>,
    State(state): State<AppState>,
) -> Result<Json<PodLogsResponse>, ApiError> {
    let logs = state
        .pods_logs
        .get(&context, &namespace, &pod_name, &query.container)
        .await
        .map_err(map_kubernetes_error)?;

    Ok(Json(PodLogsResponse::from(logs)))
}
