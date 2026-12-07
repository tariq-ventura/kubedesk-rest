use k8s_openapi::api::core::v1::Namespace;
use kube::ResourceExt;

use crate::namespace::domain::namespace::NamespaceSummary;

pub(in crate::namespace::infrastructure) fn map_namespace(
    namespace: &Namespace,
) -> NamespaceSummary {
    let status = namespace
        .status
        .as_ref()
        .and_then(|s| s.phase.as_deref())
        .unwrap_or("Unknown")
        .to_string();

    NamespaceSummary {
        name: namespace.name_any(),
        status: status,
    }
}
