//! Rate Limiter Middleware
//! 
//! Redis-backed distributed rate limiter using sliding window algorithm.
//! Limits requests per IP to prevent abuse and DDoS attacks.

use axum::{
    body::Body,
    http::{Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Extension,
};
use redis::AsyncCommands;
use std::sync::Arc;
use tracing::{info, warn};

use crate::AppState;

/// Maximum requests allowed per window
const MAX_REQUESTS: i64 = 10;

/// Window duration in seconds
const WINDOW_SECONDS: i64 = 60;

/// Rate Limiter backed by Redis
/// 
/// Uses a sliding window algorithm with atomic increment/expire operations.
pub struct RateLimiter {
    client: redis::Client,
}

impl RateLimiter {
    /// Create a new rate limiter with Redis connection
    pub async fn new(redis_url: &str) -> Result<Self, redis::RedisError> {
        let client = redis::Client::open(redis_url)?;
        
        // Test the connection
        let mut conn = client.get_multiplexed_async_connection().await?;
        let _: String = redis::cmd("PING").query_async(&mut conn).await?;
        
        Ok(Self { client })
    }

    /// Check if a request is allowed for the given IP
    /// 
    /// Returns `Ok(remaining)` if allowed, `Err(())` if rate limited
    pub async fn check_rate_limit(&self, ip: &str) -> Result<i64, i64> {
        let key = format!("rate_limit:{}", ip);
        
        let mut conn = match self.client.get_multiplexed_async_connection().await {
            Ok(c) => c,
            Err(_) => return Ok(MAX_REQUESTS), // Fail open if Redis is down
        };

        // Atomic increment with expiration
        let count: i64 = match conn.incr(&key, 1i64).await {
            Ok(c) => c,
            Err(_) => return Ok(MAX_REQUESTS),
        };

        // Set expiration only on first request
        if count == 1 {
            let _: () = conn.expire(&key, WINDOW_SECONDS).await.unwrap_or(());
        }

        let remaining = MAX_REQUESTS - count;

        if count > MAX_REQUESTS {
            Err(remaining)
        } else {
            Ok(remaining)
        }
    }

    /// Get the TTL for a rate limit key
    pub async fn get_ttl(&self, ip: &str) -> i64 {
        let key = format!("rate_limit:{}", ip);
        
        let mut conn = match self.client.get_multiplexed_async_connection().await {
            Ok(c) => c,
            Err(_) => return WINDOW_SECONDS,
        };

        conn.ttl(&key).await.unwrap_or(WINDOW_SECONDS)
    }
}

/// Rate limiting middleware
/// 
/// Checks Redis for request count and blocks if over limit.
pub async fn rate_limit_middleware(
    Extension(state): Extension<AppState>,
    request: Request<Body>,
    next: Next,
) -> Result<Response, Response> {
    let client_ip = extract_client_ip(&request);
    
    match state.rate_limiter.check_rate_limit(&client_ip).await {
        Ok(remaining) => {
            info!(
                ip = %client_ip,
                remaining = remaining,
                "✅ Rate limit check passed"
            );

            let mut response = next.run(request).await;
            
            // Add rate limit headers
            let headers = response.headers_mut();
            headers.insert("X-RateLimit-Limit", MAX_REQUESTS.to_string().parse().unwrap());
            headers.insert("X-RateLimit-Remaining", remaining.max(0).to_string().parse().unwrap());
            
            Ok(response)
        }
        Err(remaining) => {
            let ttl = state.rate_limiter.get_ttl(&client_ip).await;
            
            warn!(
                ip = %client_ip,
                "🚫 Rate limit exceeded"
            );

            Err(rate_limited_response(remaining, ttl))
        }
    }
}

/// Create a 429 Too Many Requests response
fn rate_limited_response(remaining: i64, retry_after: i64) -> Response {
    let body = serde_json::json!({
        "error": "Too Many Requests",
        "message": "Rate limit exceeded. Please slow down.",
        "code": 429,
        "retry_after_seconds": retry_after,
        "limit": MAX_REQUESTS,
        "remaining": remaining.max(0)
    });

    (
        StatusCode::TOO_MANY_REQUESTS,
        [
            ("content-type", "application/json"),
            ("retry-after", &retry_after.to_string()),
            ("x-ratelimit-limit", &MAX_REQUESTS.to_string()),
            ("x-ratelimit-remaining", "0"),
        ],
        body.to_string(),
    )
        .into_response()
}

/// Extract client IP from request headers
fn extract_client_ip<B>(request: &Request<B>) -> String {
    // Check X-Forwarded-For header first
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

    // Default - for local testing
    "127.0.0.1".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rate_limit_constants() {
        assert_eq!(MAX_REQUESTS, 10);
        assert_eq!(WINDOW_SECONDS, 60);
    }
}
