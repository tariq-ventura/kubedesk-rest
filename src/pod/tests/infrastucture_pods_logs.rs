#[cfg(test)]
mod tests {
    use crate::pod::infrastructure::build_logs_params::build_log_params;

    #[test]
    fn build_log_params_container() {
        let container = "container";
        let build = build_log_params(container);

        assert_eq!(build.container, Some(container.to_string()));
    }

    #[test]
    fn build_log_params_limits() {
        let container = "container";
        let build = build_log_params(container);

        assert_eq!(build.tail_lines, Some(100));
        assert_eq!(build.limit_bytes, Some(65_536));
        assert!(!build.follow);
    }
}
