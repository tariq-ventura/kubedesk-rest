use async_trait::async_trait;
use std::sync::Arc;

use crate::helpers::kubernetes_errors::KubernetesError;
use crate::namespace::domain::namespace::NamespaceSummary;

#[async_trait]
pub(in crate::namespace) trait NamespaceRepository: Send + Sync {
    async fn list(&self, context: &str) -> Result<Vec<NamespaceSummary>, KubernetesError>;
}

#[derive(Clone)]
pub(in crate::namespace) struct NamespaceService {
    repository: Arc<dyn NamespaceRepository>,
}

impl NamespaceService {
    pub(in crate::namespace) fn new(repository: Arc<dyn NamespaceRepository>) -> Self {
        Self { repository }
    }

    pub(in crate::namespace) async fn list(
        &self,
        context: &str,
    ) -> Result<Vec<NamespaceSummary>, KubernetesError> {
        self.repository.list(context).await
    }
}
