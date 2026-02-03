# Changelog

All notable changes to CERBERUS will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-02-03

### Added

- Initial release of CERBERUS API Gateway
- Header-based authentication with `x-titan-key`
- Redis-backed distributed rate limiting (10 req/60s)
- `/public` endpoint for open access
- `/secure` endpoint with auth + rate limiting
- `/health` endpoint for load balancer probes
- `/api/v1/data` endpoint for JSON responses
- Structured logging with tracing
- Attack simulation script for testing
- Docker and docker-compose support
- Comprehensive documentation

### Security

- Constant-time API key comparison
- No sensitive data in logs
- Rate limiting prevents DDoS
- Fail-open on Redis failure to avoid DoS

### Performance

- Async Tokio runtime
- Connection pooling for Redis
- Release optimizations (LTO, codegen-units=1)
- Expected: 45k+ req/sec

## [Unreleased]

### Planned

- JWT token support
- OAuth2 integration
- Prometheus metrics
- Kubernetes operator
