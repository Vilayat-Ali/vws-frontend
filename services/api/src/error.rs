use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use thiserror::Error;
use validator::ValidationErrors;

use crate::response::ApiResponse;

/// Top-level error type for HTTP handlers and extractors.
/// Converts into a standardized JSON error response.
#[derive(Debug, Error)]
pub enum ApiError {
    /// Failed request payload validation from the `validator` crate.
    #[error("Request Validation Error: {0}")]
    ReqBodyValidationFailure(#[from] ValidationErrors),

    /// Authentication failure caused by an invalid, expired, or malformed JWT.
    #[error("JWT Error: {0}")]
    JwtError(String),

    #[error("Internal Error: {0}")]
    InternalError(String),
}

/// Structured payload detailing field-level validation failures.
#[derive(Debug, Serialize)]
pub struct ValidationErrorDetails {
    /// Machine-readable error identifier for API clients.
    pub code: &'static str,
    /// Per-field validation errors collected during request validation.
    pub fields: ValidationErrors,
}

impl IntoResponse for ApiError {
    /// Maps each [`ApiError`] variant to its HTTP status and JSON error body.
    fn into_response(self) -> Response {
        match self {
            Self::ReqBodyValidationFailure(e) => ApiResponse::error(
                StatusCode::BAD_REQUEST,
                "Request validation failed",
                ValidationErrorDetails {
                    code: "VALIDATION_ERROR",
                    fields: e,
                },
            )
            .into_response(),

            Self::JwtError(e) => ApiResponse::error(
                StatusCode::UNAUTHORIZED,
                "Invalid or malformed jwt. JWT validation failed.",
                e,
            )
            .into_response(),

            Self::InternalError(e) => ApiResponse::error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                e,
            )
            .into_response(),
        }
    }
}
