pub(in crate::pod) mod get_pod;
pub(in crate::pod) mod get_pod_logs;
pub(in crate::pod) mod list_pods;

use axum::{Router, routing::get};

use crate::pod::application::pod::PodService;
use crate::pod::application::pod_logs::PodLogService;
use crate::pod::presentation::get_pod::get_pod;
use crate::pod::presentation::get_pod_logs::get_pod_logs;
use crate::pod::presentation::list_pods::list_pods;

#[derive(Clone)]
pub(in crate::pod) struct AppState {
    pods: PodService,
    pods_logs: PodLogService,
}

pub(in crate::pod) fn pod_router(
    pod_service: PodService,
    pod_logs_service: PodLogService,
) -> Router {
    Router::new()
        .route("/", get(list_pods))
        .route("/{pod_name}", get(get_pod))
        .route("/{pod_name}/logs", get(get_pod_logs))
        .with_state(AppState {
            pods: pod_service,
            pods_logs: pod_logs_service,
        })
}
