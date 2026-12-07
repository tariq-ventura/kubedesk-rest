use async_trait::async_trait;
use k8s_openapi::api::core::v1::Pod;
use kube::{Api, Client};

use crate::helpers::create_client::create_client;
use crate::helpers::kubernetes_errors::KubernetesError;
use crate::helpers::map_kube_error::map_kube_error;
use crate::pod::application::pod_logs::PodLogRepository;
use crate::pod::domain::pod_logs::PodLogs;
use crate::pod::infrastructure::build_logs_params::build_log_params;

pub struct KubernetesPodLogRepository;

#[async_trait]
impl PodLogRepository for KubernetesPodLogRepository {
    async fn get(
        &self,
        context: &str,
        namespace: &str,
        pod_name: &str,
        container: &str,
    ) -> Result<PodLogs, KubernetesError> {
        let client: Client = create_client(context)
            .await
            .map_err(|e| KubernetesError::Internal(e.to_string()))?;

        let pods: Api<Pod> = Api::namespaced(client, namespace);

        let params = build_log_params(container);

        let content = pods.logs(pod_name, &params).await.map_err(map_kube_error)?;

        Ok(PodLogs {
            container: container.to_string(),
            pod_name: pod_name.to_string(),
            content,
        })
    }
}
