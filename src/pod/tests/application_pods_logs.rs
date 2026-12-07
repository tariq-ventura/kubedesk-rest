#[cfg(test)]
mod tests {
    use async_trait::async_trait;
    use std::sync::Arc;

    use crate::helpers::kubernetes_errors::KubernetesError;
    use crate::pod::application::pod_logs::PodLogRepository;
    use crate::pod::application::pod_logs::PodLogService;
    use crate::pod::domain::pod_logs::PodLogs;

    struct FakePodLogRepository;

    #[async_trait]
    impl PodLogRepository for FakePodLogRepository {
        async fn get(
            &self,
            context: &str,
            _namespace: &str,
            pod_name: &str,
            container: &str,
        ) -> Result<PodLogs, KubernetesError> {
            if context == "forbidden-context" {
                return Err(KubernetesError::Forbidden(
                    "contexto no autorizado".to_string(),
                ));
            }

            if pod_name == "pod-inexistente" {
                return Err(KubernetesError::NotFound(format!(
                    "Pod {pod_name} no encontrado"
                )));
            }

            let content = "Starting PHP-FPM\nReady to handle connections";

            Ok(PodLogs {
                container: container.to_string(),
                pod_name: pod_name.to_string(),
                content: content.to_string(),
            })
        }
    }

    #[tokio::test]
    async fn get_logs_success() {
        let repository = Arc::new(FakePodLogRepository);
        let service = PodLogService::new(repository);

        let result = service
            .get("gke-development", "wordpress", "wp-01", "wp")
            .await
            .expect("Se esperaban logs");

        assert_eq!(result.pod_name, "wp-01");
        assert_eq!(result.container, "wp");
        assert_eq!(
            result.content,
            "Starting PHP-FPM\nReady to handle connections"
        )
    }

    #[tokio::test]
    async fn get_logs_pod_not_found() {
        let repository = Arc::new(FakePodLogRepository);
        let service = PodLogService::new(repository);

        let result = service
            .get("gke-development", "wordpress", "pod-inexistente", "wp-02")
            .await
            .expect_err("Se esperaba Pod NotFound");

        assert_eq!(
            result,
            KubernetesError::NotFound("Pod pod-inexistente no encontrado".to_string())
        )
    }

    #[tokio::test]
    async fn get_logs_forbidden() {
        let repository = Arc::new(FakePodLogRepository);
        let service = PodLogService::new(repository);

        let result = service
            .get("forbidden-context", "wordpress", "wp-01", "wp-02")
            .await
            .expect_err("Se esperaba error Forbidden");

        assert_eq!(
            result,
            KubernetesError::Forbidden("contexto no autorizado".to_string())
        )
    }
}
