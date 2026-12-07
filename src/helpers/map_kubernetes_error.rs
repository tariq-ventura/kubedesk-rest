use axum::{Json, http::StatusCode};
use serde::Serialize;

use crate::helpers::kubernetes_errors::KubernetesError;

#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: &'static str,
}

pub type ApiError = (StatusCode, Json<ErrorResponse>);

pub fn map_kubernetes_error(error: KubernetesError) -> ApiError {
    match error {
        KubernetesError::ContextNotFound(_) => (
            StatusCode::NOT_FOUND,
            axum::Json(ErrorResponse {
                error: "Contexto no encontrado",
            }),
        ),

        KubernetesError::Forbidden(_) => (
            
            StatusCode::FORBIDDEN,
            axum::Json(ErrorResponse {
                error: "No posee autorizacion para acceder a este recurso",
            }),
        ),

        KubernetesError::NotFound(_) => {
            // TODO: devolver 404
            (
                StatusCode::NOT_FOUND,
                axum::Json(ErrorResponse {
                    error: "Recurso no encontrado",
                }),
            )
        }

        KubernetesError::ConnectionFailed(_) => {
            // TODO: devolver 503
            (
                StatusCode::SERVICE_UNAVAILABLE,
                axum::Json(ErrorResponse {
                    error: "Fallo de conexion",
                }),
            )
        }

        KubernetesError::BadRequest(_) => (
            StatusCode::BAD_REQUEST,
            axum::Json(ErrorResponse {
                error: "Peticion invalida",
            }),
        ),

        KubernetesError::Internal(_) => {
            // TODO: devolver 500
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                axum::Json(ErrorResponse {
                    error: "Ocurrio un error interno",
                }),
            )
        }
    }
}
