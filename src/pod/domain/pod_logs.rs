#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::pod) struct PodLogs {
    pub pod_name: String,
    pub container: String,
    pub content: String,
}
