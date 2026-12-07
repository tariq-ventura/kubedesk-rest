#[cfg(test)]
mod tests {
    use crate::helpers::kubernetes_errors::KubernetesError;
    use crate::pod::application::pod::PodRepository;
    use crate::pod::application::pod::PodService;
    use crate::pod::domain::pod::PodSummary;
    use crate::pod::domain::pod_details::ContainerSummary;
    use crate::pod::domain::pod_details::PodDetails;
    use async_trait::async_trait;
    use std::sync::Arc;

    struct FakePodRepository;

    #[async_trait]
    impl PodRepository for FakePodRepository {
        async fn list(
            &self,
            context: &str,
            namespace: &str,
        ) -> Result<Vec<PodSummary>, KubernetesError> {
            if context != "gke-development" {
                return Err(KubernetesError::ContextNotFound(context.to_string()));
            }

            let pods: Vec<PodSummary> = vec![
                PodSummary {
                    name: String::from("pod1"),
                    namespace: namespace.to_string(),
                    phase: String::from("running"),
                    ready_containers: 2,
                    total_containers: 2,
                    restarts: 0,
                },
                PodSummary {
                    name: String::from("pod2"),
                    namespace: namespace.to_string(),
                    phase: String::from("running"),
                    ready_containers: 2,
                    total_containers: 2,
                    restarts: 0,
                },
            ];

            Ok(pods)
        }

        async fn get(
            &self,
            context: &str,
            namespace: &str,
            pod_name: &str,
        ) -> Result<PodDetails, KubernetesError> {
            if context != "gke-development" {
                return Err(KubernetesError::ContextNotFound(context.to_string()));
            }

            if pod_name != "pod-01" {
                return Err(KubernetesError::NotFound(format!(
                    "pod {} no encontrado en namespace {}",
                    pod_name, namespace
                )));
            }

            let pod: PodDetails = PodDetails {
                name: pod_name.to_string(),
                containers: vec![ContainerSummary {
                    image: "nginx".to_string(),
                    name: "nginx".to_string(),
                    ready: true,
                    restart_count: 0,
                }],
                namespace: namespace.to_string(),
                node_name: Some("node-01".to_string()),
                phase: "Running".to_string(),
                pod_ip: Some("10.10.10.10".to_string()),
            };

            Ok(pod)
        }
    }

    #[tokio::test]
    async fn list_pods_success() {
        let repository = Arc::new(FakePodRepository);
        let service = PodService::new(repository);
        let namespace = "ns";
        let result = service
            .list("gke-development", namespace)
            .await
            .expect("se esperaban 2 pods");

        assert_eq!(result.len(), 2);
        assert!(result.iter().all(|pod| pod.namespace == namespace));
    }

    #[tokio::test]
    async fn list_pods_invalid_context() {
        let repository = Arc::new(FakePodRepository);
        let service = PodService::new(repository);
        let result = service
            .list("contexto-invalido", "ns")
            .await
            .expect_err("se esperaba un error");

        assert_eq!(
            result,
            KubernetesError::ContextNotFound("contexto-invalido".to_string())
        );
    }

    #[tokio::test]
    async fn get_pod_success() {
        let repository = Arc::new(FakePodRepository);
        let service = PodService::new(repository);

        let result = service
            .get("gke-development", "ns", "pod-01")
            .await
            .expect("Se esperaba encontrar el pod");

        assert_eq!(result.name, "pod-01");
        assert_eq!(result.namespace, "ns");
        assert_eq!(result.phase, "Running");
        assert_eq!(result.containers.len(), 1);
        assert_eq!(result.containers[0].name, "nginx");
        assert_eq!(result.node_name.as_deref(), Some("node-01"));
        assert_eq!(result.pod_ip.as_deref(), Some("10.10.10.10"));
    }

    #[tokio::test]
    async fn get_pod_not_found() {
        let repository = Arc::new(FakePodRepository);
        let service = PodService::new(repository);
        let namespace = "ns";
        let result = service
            .get("gke-development", namespace, "pod-notfound")
            .await
            .expect_err("se esperaba error notfound");

        assert_eq!(
            result,
            KubernetesError::NotFound(format!(
                "pod pod-notfound no encontrado en namespace {}",
                namespace
            ))
        );
    }

    #[tokio::test]
    async fn get_pod_invalid_context() {
        let repository = Arc::new(FakePodRepository);
        let service = PodService::new(repository);
        let namespace = "ns";
        let result = service
            .get("contexto-invalido", namespace, "pod-01")
            .await
            .expect_err("se esperaba error ContextNotFound");

        assert_eq!(
            result,
            KubernetesError::ContextNotFound("contexto-invalido".to_string())
        );
    }
}
