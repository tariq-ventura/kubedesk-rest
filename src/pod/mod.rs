pub(in crate::pod) mod application;
pub(in crate::pod) mod domain;
pub(in crate::pod) mod infrastructure;
pub(in crate::pod) mod presentation;
mod tests;

use axum::Router;
use std::sync::Arc;

use crate::pod::application::pod::PodService;
use crate::pod::application::pod_logs::PodLogService;
use crate::pod::infrastructure::pod::KubernetesPodRepository;
use crate::pod::infrastructure::pod_logs::KubernetesPodLogRepository;
use crate::pod::presentation::pod_router;

pub fn pods_router() -> Router {
    let pod_service = PodService::new(Arc::new(KubernetesPodRepository));
    let pod_logs_service = PodLogService::new(Arc::new(KubernetesPodLogRepository));
    Router::new().merge(pod_router(pod_service, pod_logs_service))
}
