pub(in crate::namespace) mod list_namespace;

use axum::{Router, routing::get};

use crate::namespace::{
    application::namespace::NamespaceService, presentation::list_namespace::list_namespaces,
};

#[derive(Clone)]
pub(in crate::namespace) struct AppState {
    namespaces: NamespaceService,
}

pub(in crate::namespace) fn namespace_router(namespace_service: NamespaceService) -> Router {
    Router::new()
        .route("/", get(list_namespaces))
        .with_state(AppState {
            namespaces: namespace_service,
        })
}
