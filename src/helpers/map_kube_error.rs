use crate::helpers::kubernetes_errors::KubernetesError;

pub fn map_kube_error(error: kube::Error) -> KubernetesError {
    match error {
        kube::Error::Api(response) => match response.code {
            403 => KubernetesError::Forbidden(response.message),
            404 => KubernetesError::NotFound(response.message),
            400 => KubernetesError::BadRequest(response.message),
            _ => KubernetesError::Internal(response.message),
        },
        other => KubernetesError::ConnectionFailed(other.to_string()),
    }
}
