//! CERBERUS - L2 Gateway Security
//! 
//! High-Performance API Gateway with Rate Limiting and Authentication
//! System 09/300 | Titan Protocol Ecosystem
//! 
//! ## Architecture
//! 
//! ```text
//! ┌─────────────┐    ┌──────────────┐    ┌──────────────┐    ┌──────────┐
//! │   Client    │───▶│  Auth Check  │───▶│ Rate Limiter │───▶│ Handler  │
//! └─────────────┘    └──────────────┘    └──────────────┘    └──────────┘
//!                           │                    │
//!                           ▼                    ▼
//!                    [x-titan-key]         [Redis Store]
//! ```

mod middleware;

use axum::{
    routing::get,
    Router,
    response::IntoResponse,
    http::StatusCode,
    Extension,
    middleware as axum_middleware,
};
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

use middleware::auth::auth_middleware;
use middleware::limiter::{RateLimiter, rate_limit_middleware};

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    pub rate_limiter: Arc<RateLimiter>,
}

/// Entry point for CERBERUS Gateway
#[tokio::main]
async fn main() {
    // Initialize tracing
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .with_target(false)
        .with_thread_ids(true)
        .with_file(true)
        .with_line_number(true)
        .finish();
    
    tracing::subscriber::set_global_default(subscriber)
        .expect("Failed to set tracing subscriber");

    print_banner();

    // Initialize Redis-backed rate limiter
    let rate_limiter = match RateLimiter::new("redis://127.0.0.1:6379").await {
        Ok(limiter) => {
            info!("✅ Redis connection established");
            Arc::new(limiter)
        }
        Err(e) => {
            tracing::error!("❌ Failed to connect to Redis: {}", e);
            tracing::error!("   Make sure Redis is running: sudo service redis-server start");
            std::process::exit(1);
        }
    };

    let state = AppState { rate_limiter };

    // Build router with layered middleware
    let app = Router::new()
        // Public route - no auth, no rate limit
        .route("/public", get(public_handler))
        // Health check
        .route("/health", get(health_handler))
        // Secure routes - require auth + rate limiting
        .route("/secure", get(secure_handler)
            .layer(axum_middleware::from_fn(rate_limit_middleware))
            .layer(axum_middleware::from_fn(auth_middleware))
        )
        .route("/api/v1/data", get(api_data_handler)
            .layer(axum_middleware::from_fn(rate_limit_middleware))
            .layer(axum_middleware::from_fn(auth_middleware))
        )
        .layer(Extension(state));

    // Bind to port 8080
    let addr = "0.0.0.0:8080";
    let listener = TcpListener::bind(addr).await.unwrap();
    
    info!("🛡️  CERBERUS Gateway listening on http://{}", addr);
    info!("📍 Public endpoint: http://{}/public", addr);
    info!("🔒 Secure endpoint: http://{}/secure (requires x-titan-key header)", addr);

    axum::serve(listener, app).await.unwrap();
}

/// Public handler - accessible without authentication
async fn public_handler() -> impl IntoResponse {
    info!("🌍 Public zone accessed");
    (StatusCode::OK, "🌍 Public Zone - Welcome to CERBERUS Gateway")
}

/// Health check endpoint
async fn health_handler() -> impl IntoResponse {
    (StatusCode::OK, serde_json::json!({
        "status": "healthy",
        "service": "cerberus-gateway",
        "version": "1.0.0"
    }).to_string())
}

/// Secure handler - requires auth + rate limiting
async fn secure_handler() -> impl IntoResponse {
    info!("🛡️  Secure vault accessed");
    (StatusCode::OK, "🛡️ Secure Vault Accessed - Titan Protocol Active")
}

/// API data handler - demonstrates JSON response
async fn api_data_handler() -> impl IntoResponse {
    let response = serde_json::json!({
        "status": "success",
        "message": "Authenticated and rate-limited response",
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "data": {
            "protocol": "Titan",
            "layer": "L2",
            "security_level": "CERBERUS"
        }
    });
    
    (StatusCode::OK, response.to_string())
}

/// Print ASCII banner on startup
fn print_banner() {
    println!();
    println!("╔═══════════════════════════════════════════════════════════════╗");
    println!("║                                                               ║");
    println!("║       ██████╗███████╗██████╗ ██████╗ ███████╗██████╗ ██╗   ██╗║");
    println!("║      ██╔════╝██╔════╝██╔══██╗██╔══██╗██╔════╝██╔══██╗██║   ██║║");
    println!("║      ██║     █████╗  ██████╔╝██████╔╝█████╗  ██████╔╝██║   ██║║");
    println!("║      ██║     ██╔══╝  ██╔══██╗██╔══██╗██╔══╝  ██╔══██╗██║   ██║║");
    println!("║      ╚██████╗███████╗██║  ██║██████╔╝███████╗██║  ██║╚██████╔╝║");
    println!("║       ╚═════╝╚══════╝╚═╝  ╚═╝╚═════╝ ╚══════╝╚═╝  ╚═╝ ╚═════╝ ║");
    println!("║                                                               ║");
    println!("║              L2 GATEWAY SECURITY | TITAN PROTOCOL             ║");
    println!("╚═══════════════════════════════════════════════════════════════╝");
    println!();
}
