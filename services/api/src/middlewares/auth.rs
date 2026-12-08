use axum::{extract::Request, http::header::AUTHORIZATION, middleware::Next, response::Response};

use crate::error::ApiError;

/// Authenticated caller identity attached to request extensions after JWT verification.
#[derive(Clone, Debug)]
pub struct AuthUser {
    /// Subject identifier from the verified token claims.
    pub user_id: String,
}

/// Validates the `Authorization: Bearer <token>` header and attaches [`AuthUser`].
pub async fn authenticate(mut req: Request, next: Next) -> Result<Response, ApiError> {
    let auth_header = req
        .headers()
        .get(AUTHORIZATION)
        .ok_or_else(|| ApiError::JwtError("missing Authorization header".to_string()))?;

    let auth_header_val = auth_header
        .to_str()
        .map_err(|_| ApiError::JwtError("invalid Authorization header encoding".to_string()))?
        .trim();

    let (scheme, token) = auth_header_val
        .split_once(' ')
        .ok_or_else(|| ApiError::JwtError("malformed Authorization header".to_string()))?;

    let token = token.trim();
    if !scheme.eq_ignore_ascii_case("bearer") || token.is_empty() {
        return Err(ApiError::JwtError(
            "expected Bearer authentication scheme".to_string(),
        ));
    }

    let auth_user = verify_bearer_token(token)?;
    req.extensions_mut().insert(auth_user);

    Ok(next.run(req).await)
}

/// Verifies a raw JWT string and returns the authenticated caller info.
fn verify_bearer_token(token: &str) -> Result<AuthUser, ApiError> {
    // Replace with jsonwebtoken decoding, signature/exp checks, or DB/JWKS lookup.
    let _ = token;
    Err(ApiError::JwtError(
        "token verification not implemented".to_string(),
    ))
}
