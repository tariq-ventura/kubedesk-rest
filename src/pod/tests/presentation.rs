#[cfg(test)]
mod tests {
    use async_trait::async_trait;
    use axum::{Router, body::Body, extract::Request, http::StatusCode};
    use std::sync::Arc;
    use tower::ServiceExt;

    use crate::helpers::kubernetes_errors::KubernetesError;
    use crate::pod::PodService;
    use crate::pod::application::pod::PodRepository;
    use crate::pod::application::pod_logs::PodLogRepository;
    use crate::pod::application::pod_logs::PodLogService;
    use crate::pod::domain::pod::PodSummary;
    use crate::pod::domain::pod_details::ContainerSummary;
    use crate::pod::domain::pod_details::PodDetails;
    use crate::pod::domain::pod_logs::PodLogs;
    use crate::pod::pod_router;

    struct FakePodRepository;
    struct FakePodLogsRepository;

    #[async_trait]
    impl PodRepository for FakePodRepository {
        async fn list(
            &self,
            context: &str,
            namespace: &str,
        ) -> Result<Vec<PodSummary>, KubernetesError> {
            if context == "forbidden-context" {
                return Err(KubernetesError::Forbidden("Acceso denegado".to_string()));
            }

            if context != "gke-development" {
                return Err(KubernetesError::ContextNotFound(context.to_string()));
            }

            Ok(vec![
                PodSummary {
                    name: "pod-1".to_string(),
                    namespace: namespace.to_string(),
                    phase: "Running".to_string(),
                    ready_containers: 1,
                    total_containers: 1,
                    restarts: 0,
                },
                PodSummary {
                    name: "pod-2".to_string(),
                    namespace: namespace.to_string(),
                    phase: "Pending".to_string(),
                    ready_containers: 0,
                    total_containers: 1,
                    restarts: 0,
                },
            ])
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

            if pod_name == "no-existe" {
                return Err(KubernetesError::NotFound(
                    "Recurso no encontrado".to_string(),
                ));
            }

            Ok(PodDetails {
                name: pod_name.to_string(),
                namespace: namespace.to_string(),
                phase: "Running".to_string(),
                node_name: Some(context.to_string()),
                pod_ip: Some("10.10.10.10".to_string()),
                containers: vec![ContainerSummary {
                    name: "nginx".to_string(),
                    image: "nginx:latest".to_string(),
                    ready: true,
                    restart_count: 0,
                }],
            })
        }
    }

    #[async_trait]
    impl PodLogRepository for FakePodLogsRepository {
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

            if pod_name == "pod_forbidden" {
                return Err(KubernetesError::Forbidden(format!(
                    "No cuenta con permisos para acceder a logs del pod {pod_name}"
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

    fn test_router() -> Router {
        pod_router(
            PodService::new(Arc::new(FakePodRepository)),
            PodLogService::new(Arc::new(FakePodLogsRepository)),
        )
    }

    #[tokio::test]
    async fn http_list_pods_success() {
        let app = Router::new().nest(
            "/api/v1/clusters/{name}/namespaces/{namespace}/pods",
            test_router(),
        );

        let request = Request::builder()
            .uri("/api/v1/clusters/gke-development/namespaces/wordpress/pods")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();

        let pods: serde_json::Value = serde_json::from_slice(&bytes).unwrap();

        assert_eq!(pods.as_array().unwrap().len(), 2);
        assert_eq!(pods[0]["name"], "pod-1");
        assert_eq!(pods[0]["namespace"], "wordpress");
    }

    #[tokio::test]
    async fn http_list_pods_repository_error() {
        let app = Router::new().nest(
            "/api/v1/clusters/{name}/namespaces/{namespace}/pods",
            test_router(),
        );

        let request = Request::builder()
            .uri("/api/v1/clusters/contexto-invalido/namespaces/wordpress/pods")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();

        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();

        assert_eq!(body["error"], "Contexto no encontrado");
    }

    #[tokio::test]
    async fn http_list_pods_forbidden() {
        let app = Router::new().nest(
            "/api/v1/clusters/{name}/namespaces/{namespace}/pods",
            test_router(),
        );

        let request = Request::builder()
            .uri("/api/v1/clusters/forbidden-context/namespaces/wordpress/pods")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();

        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();

        assert_eq!(
            body["error"],
            "No posee autorizacion para acceder a este recurso"
        );
    }

    #[tokio::test]
    async fn http_get_pod_success() {
        let app = Router::new().nest(
            "/api/v1/clusters/{name}/namespaces/{namespace}/pods",
            test_router(),
        );

        let request = Request::builder()
            .uri("/api/v1/clusters/gke-development/namespaces/wordpress/pods/pod-1")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();

        let pod: serde_json::Value = serde_json::from_slice(&bytes).unwrap();

        assert_eq!(pod["name"], "pod-1");
        assert_eq!(pod["namespace"], "wordpress");
        assert_eq!(pod["phase"], "Running");
        assert_eq!(pod["node_name"], "gke-development");
        assert_eq!(pod["pod_ip"], "10.10.10.10");
        assert_eq!(pod["containers"].as_array().unwrap().len(), 1);
        assert_eq!(pod["containers"][0]["name"], "nginx");
        assert_eq!(pod["containers"][0]["image"], "nginx:latest");
        assert_eq!(pod["containers"][0]["ready"], true);
        assert_eq!(pod["containers"][0]["restart_count"], 0);
    }

    #[tokio::test]
    async fn http_get_pod_not_found() {
        let app = Router::new().nest(
            "/api/v1/clusters/{name}/namespaces/{namespace}/pods",
            test_router(),
        );

        let request = Request::builder()
            .uri("/api/v1/clusters/gke-development/namespaces/wordpress/pods/no-existe")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();

        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();

        assert_eq!(body["error"], "Recurso no encontrado");
    }

    #[tokio::test]
    async fn http_get_pod_logs_success() {
        let app = Router::new().nest(
            "/api/v1/clusters/{name}/namespaces/{namespace}/pods",
            test_router(),
        );

        let request = Request::builder()
            .uri("/api/v1/clusters/gke-development/namespaces/wordpress/pods/wp-01/logs?container=wp")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();

        let pod: serde_json::Value = serde_json::from_slice(&bytes).unwrap();

        assert_eq!(pod["pod_name"], "wp-01");
        assert_eq!(pod["container"], "wp");
        assert_eq!(
            pod["content"],
            "Starting PHP-FPM\nReady to handle connections"
        );
    }

    #[tokio::test]
    async fn http_get_pod_logs_not_found() {
        let app = Router::new().nest(
            "/api/v1/clusters/{name}/namespaces/{namespace}/pods",
            test_router(),
        );

        let request = Request::builder()
            .uri("/api/v1/clusters/gke-development/namespaces/wordpress/pods/pod-inexistente/logs?container=wp")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();

        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();

        assert_eq!(body["error"], "Recurso no encontrado");
    }

    #[tokio::test]
    async fn http_get_pod_logs_forbidden() {
        let app = Router::new().nest(
            "/api/v1/clusters/{name}/namespaces/{namespace}/pods",
            test_router(),
        );

        let request = Request::builder()
            .uri("/api/v1/clusters/gke-development/namespaces/wordpress/pods/pod_forbidden/logs?container=wp")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::FORBIDDEN);

        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();

        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();

        assert_eq!(
            body["error"],
            "No posee autorizacion para acceder a este recurso"
        );
    }

    #[tokio::test]
    async fn http_get_pod_logs_missing_container() {
        let app = Router::new().nest(
            "/api/v1/clusters/{name}/namespaces/{namespace}/pods",
            test_router(),
        );

        let request = Request::builder()
            .uri(
                "/api/v1/clusters/gke-development/\
            namespaces/wordpress/pods/wp-01/logs",
            )
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
}
