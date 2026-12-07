use async_trait::async_trait;
use k8s_openapi::api::core::v1::Namespace;
use kube::{Api, api::ListParams};

use crate::helpers::create_client::create_client;
use crate::helpers::kubernetes_errors::KubernetesError;
use crate::namespace::application::namespace::NamespaceRepository;
use crate::namespace::domain::namespace::NamespaceSummary;
use crate::namespace::infrastructure::map_namespace::map_namespace;

pub(in crate::namespace) struct KubernetesNamespaceRepository;

#[async_trait]
impl NamespaceRepository for KubernetesNamespaceRepository {
    async fn list(&self, context: &str) -> Result<Vec<NamespaceSummary>, KubernetesError> {
        // TODO 1: Crear un cliente Kubernetes
        // utilizando create_client(context).
        let client = match create_client(context).await {
            Ok(c) => c,
            Err(e) => {
                println!("Error al crear el cliente: {}", e);
                return Err(KubernetesError::Internal(e.to_string()));
            }
        };

        // TODO 2: Crear Api<Namespace>.
        let namespace: Api<Namespace> = Api::all(client);

        // TODO 3: Consultar todos los namespaces.
        let result = namespace
            .list(&ListParams::default())
            .await
            .map_err(|error| match error {
                kube::Error::Api(response) => match response.code {
                    403 => KubernetesError::Forbidden(response.message),
                    404 => KubernetesError::NotFound(response.message),
                    _ => KubernetesError::Internal(response.message),
                },
                other => KubernetesError::ConnectionFailed(other.to_string()),
            })?;

        // TODO 4: Transformarlos a Vec<NamespaceSummary>.
        let summaries = result.items.iter().map(map_namespace).collect();

        Ok(summaries)
    }
}
