//! Authentication Middleware
//! 
//! Validates the `x-titan-key` header for secure endpoints.
//! Returns 401 Unauthorized if the key is missing or invalid.

use axum::{
    body::Body,
    http::{Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use tracing::{info, warn};

/// The secret key required for authenticated endpoints
const TITAN_SECRET_KEY: &str = "TITAN-SECRET-KEY";

/// Header name for the API key
const AUTH_HEADER: &str = "x-titan-key";

/// Authentication middleware that validates the x-titan-key header
/// 
/// # Security Flow
/// 
/// ```text
/// Request → Check Header → Valid? → Continue
///                           ↓ No
///                        401 Unauthorized
/// ```
pub async fn auth_middleware(
    request: Request<Body>,
    next: Next,
) -> Result<Response, Response> {
    let client_ip = extract_client_ip(&request);
    
    // Extract the auth header
    let auth_header = request
        .headers()
        .get(AUTH_HEADER)
        .and_then(|value| value.to_str().ok());

    match auth_header {
        Some(key) if key == TITAN_SECRET_KEY => {
            info!(
                ip = %client_ip,
                "🔓 Authentication successful"
            );
            Ok(next.run(request).await)
        }
        Some(key) => {
            warn!(
                ip = %client_ip,
                provided_key = %key,
                "🚫 Invalid API key provided"
            );
            Err(unauthorized_response("Invalid API key"))
        }
        None => {
            warn!(
                ip = %client_ip,
                "🚫 Missing x-titan-key header"
            );
            Err(unauthorized_response("Missing x-titan-key header"))
        }
    }
}

/// Create a 401 Unauthorized response
fn unauthorized_response(message: &str) -> Response {
    let body = serde_json::json!({
        "error": "Unauthorized",
        "message": message,
        "code": 401,
        "hint": "Include header: x-titan-key: TITAN-SECRET-KEY"
    });

    (
        StatusCode::UNAUTHORIZED,
        [("content-type", "application/json")],
        body.to_string(),
    )
        .into_response()
}

/// Extract client IP from request headers or connection
fn extract_client_ip<B>(request: &Request<B>) -> String {
    // Check X-Forwarded-For header first (for proxied requests)
    if let Some(forwarded) = request.headers().get("x-forwarded-for") {
        if let Ok(value) = forwarded.to_str() {
            if let Some(ip) = value.split(',').next() {
                return ip.trim().to_string();
            }
        }
    }

    // Check X-Real-IP header
    if let Some(real_ip) = request.headers().get("x-real-ip") {
        if let Ok(value) = real_ip.to_str() {
            return value.to_string();
        }
    }

    // Default to unknown
    "unknown".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_titan_secret_key_value() {
        assert_eq!(TITAN_SECRET_KEY, "TITAN-SECRET-KEY");
    }

    #[test]
    fn test_auth_header_name() {
        assert_eq!(AUTH_HEADER, "x-titan-key");
    }
}
