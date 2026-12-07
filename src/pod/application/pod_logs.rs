use async_trait::async_trait;
use std::sync::Arc;

use crate::helpers::kubernetes_errors::KubernetesError;
use crate::pod::domain::pod_logs::PodLogs;

#[async_trait]
pub trait PodLogRepository: Send + Sync {
    async fn get(
        &self,
        context: &str,
        namespace: &str,
        pod_name: &str,
        container: &str,
    ) -> Result<PodLogs, KubernetesError>;
}

#[derive(Clone)]
pub struct PodLogService {
    repository: Arc<dyn PodLogRepository>,
}

impl PodLogService {
    pub fn new(repository: Arc<dyn PodLogRepository>) -> Self {
        Self { repository }
    }

    pub async fn get(
        &self,
        context: &str,
        namespace: &str,
        pod_name: &str,
        container: &str,
    ) -> Result<PodLogs, KubernetesError> {
        self.repository
            .get(context, namespace, pod_name, container)
            .await
    }
}
