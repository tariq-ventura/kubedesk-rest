use kube::api::LogParams;

pub(in crate::pod) fn build_log_params(container: &str) -> LogParams {
    LogParams {
        container: Some(container.to_string()),
        tail_lines: Some(100),
        limit_bytes: Some(65_536),
        follow: false,
        ..Default::default()
    }
}
