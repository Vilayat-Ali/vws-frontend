use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

/// Convenience alias defaulting message text to `String`.
pub type AppResponse<D = (), E = ()> = ApiResponse<String, D, E>;

/// Standardized JSON response envelope for Axum handlers.
#[derive(Debug, Serialize)]
pub struct ApiResponse<S = String, D = (), E = ()>
where
    S: AsRef<str> + Serialize,
    D: Serialize,
    E: Serialize,
{
    /// HTTP status code serialized in the response body.
    pub status_code: u16,
    /// Human-readable status or error message.
    pub message: S,
    /// Optional payload returned on successful responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<D>,
    /// Optional error details returned on failed responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<E>,
}

impl<D> ApiResponse<String, D, ()>
where
    D: Serialize,
{
    /// Builds a `200 OK` response with a data payload.
    pub fn ok(message: impl Into<String>, data: D) -> Self {
        Self {
            status_code: StatusCode::OK.as_u16(),
            message: message.into(),
            data: Some(data),
            error: None,
        }
    }

    /// Builds a `201 Created` response with a data payload.
    pub fn created(message: impl Into<String>, data: D) -> Self {
        Self {
            status_code: StatusCode::CREATED.as_u16(),
            message: message.into(),
            data: Some(data),
            error: None,
        }
    }
}

impl<E> ApiResponse<String, (), E>
where
    E: Serialize,
{
    /// Builds an error response with an explicit HTTP status code.
    pub fn error(status: StatusCode, message: impl Into<String>, error: E) -> Self {
        Self {
            status_code: status.as_u16(),
            message: message.into(),
            data: None,
            error: Some(error),
        }
    }
}

/// Builder for constructing validated [`ApiResponse`] instances.
#[derive(Debug)]
pub struct ApiResponseBuilder<S = String, D = (), E = ()> {
    status_code: StatusCode,
    message: Option<S>,
    data: Option<D>,
    error: Option<E>,
}

impl<S, D, E> Default for ApiResponseBuilder<S, D, E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S, D, E> ApiResponseBuilder<S, D, E> {
    /// Creates a new builder defaulting to `200 OK` with no payload.
    #[must_use]
    pub fn new() -> Self {
        Self {
            status_code: StatusCode::OK,
            message: None,
            data: None,
            error: None,
        }
    }

    pub fn set_status_code(&mut self, code: StatusCode) -> &mut Self {
        self.status_code = code;
        self
    }

    pub fn set_message(&mut self, message: S) -> &mut Self {
        self.message = Some(message);
        self
    }

    pub fn set_data(&mut self, data: D) -> &mut Self {
        self.data = Some(data);
        self
    }

    pub fn set_error(&mut self, error: E) -> &mut Self {
        self.error = Some(error);
        self
    }
}

impl<S, D, E> ApiResponseBuilder<S, D, E>
where
    S: AsRef<str> + Serialize,
    D: Serialize,
    E: Serialize,
{
    /// Validates fields and builds an [`ApiResponse`].
    /// Returns an error if message is missing/blank or both data and error are set.
    pub fn build(mut self) -> Result<ApiResponse<S, D, E>, &'static str> {
        if self.data.is_some() && self.error.is_some() {
            return Err("both `data` and `error` cannot be set at the same time");
        }

        let Some(message) = self.message.take() else {
            return Err("`message` is required");
        };

        if message.as_ref().trim().is_empty() {
            return Err("`message` cannot be empty");
        }

        Ok(ApiResponse {
            status_code: self.status_code.as_u16(),
            message,
            data: self.data.take(),
            error: self.error.take(),
        })
    }
}

impl<S, D, E> IntoResponse for ApiResponse<S, D, E>
where
    S: AsRef<str> + Serialize,
    D: Serialize,
    E: Serialize,
{
    fn into_response(self) -> Response {
        let status =
            StatusCode::from_u16(self.status_code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);

        (status, Json(self)).into_response()
    }
}
