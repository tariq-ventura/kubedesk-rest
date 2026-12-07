#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::namespace) struct NamespaceSummary {
    pub name: String,
    pub status: String,
}
