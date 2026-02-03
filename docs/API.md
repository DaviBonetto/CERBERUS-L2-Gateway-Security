# CERBERUS API Reference

## Overview

CERBERUS provides a high-performance API Gateway with authentication and rate limiting.

**Base URL:** `http://localhost:8080`

## Authentication

All secure endpoints require the `x-titan-key` header:

```http
x-titan-key: TITAN-SECRET-KEY
```

## Endpoints

### Public Zone

```http
GET /public
```

**Response:** `200 OK`

```
🌍 Public Zone - Welcome to CERBERUS Gateway
```

### Health Check

```http
GET /health
```

**Response:** `200 OK`

```json
{
  "status": "healthy",
  "service": "cerberus-gateway",
  "version": "1.0.0"
}
```

### Secure Vault

```http
GET /secure
```

**Headers Required:**

- `x-titan-key: TITAN-SECRET-KEY`

**Response:** `200 OK`

```
🛡️ Secure Vault Accessed - Titan Protocol Active
```

**Errors:**

| Code | Reason                           |
| ---- | -------------------------------- |
| 401  | Missing or invalid `x-titan-key` |
| 429  | Rate limit exceeded              |

### API Data

```http
GET /api/v1/data
```

**Headers Required:**

- `x-titan-key: TITAN-SECRET-KEY`

**Response:** `200 OK`

```json
{
  "status": "success",
  "message": "Authenticated and rate-limited response",
  "timestamp": "2026-02-03T15:30:00Z",
  "data": {
    "protocol": "Titan",
    "layer": "L2",
    "security_level": "CERBERUS"
  }
}
```

## Rate Limiting

- **Limit:** 10 requests per 60 seconds
- **Scope:** Per IP address
- **Headers:** `X-RateLimit-Remaining` in response

### Rate Limit Error

```json
{
  "error": "Too Many Requests",
  "message": "Rate limit exceeded. Please slow down.",
  "code": 429,
  "retry_after_seconds": 58,
  "limit": 10,
  "remaining": 0
}
```

## Error Responses

### 401 Unauthorized

```json
{
  "error": "Unauthorized",
  "message": "Missing x-titan-key header",
  "code": 401,
  "hint": "Include header: x-titan-key: TITAN-SECRET-KEY"
}
```

### 429 Too Many Requests

```json
{
  "error": "Too Many Requests",
  "message": "Rate limit exceeded. Please slow down.",
  "code": 429,
  "retry_after_seconds": 58
}
```
