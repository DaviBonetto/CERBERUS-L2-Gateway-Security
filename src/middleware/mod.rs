//! Security Middleware Module
//! 
//! This module contains all security-related middleware for the CERBERUS gateway:
//! - Authentication (API key validation)
//! - Rate Limiting (Redis-backed distributed limiter)

pub mod auth;
pub mod limiter;
