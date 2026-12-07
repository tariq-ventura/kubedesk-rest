#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KubernetesError {
    ContextNotFound(String),
    Forbidden(String),
    NotFound(String),
    ConnectionFailed(String),
    BadRequest(String),
    Internal(String),
}
