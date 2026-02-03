# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 1.x.x   | :white_check_mark: |
| < 1.0   | :x:                |

## Reporting a Vulnerability

We take security seriously. If you discover a security vulnerability, please follow these steps:

### Private Disclosure

1. **Do NOT** open a public GitHub issue
2. Email: security@titan.dev
3. Include:
   - Description of the vulnerability
   - Steps to reproduce
   - Potential impact
   - Suggested fix (if any)

### Response Timeline

| Stage              | Timeline  |
| ------------------ | --------- |
| Acknowledgment     | 48 hours  |
| Initial Assessment | 7 days    |
| Fix Development    | 30 days   |
| Public Disclosure  | After fix |

## Security Measures

### Authentication

- API keys validated in constant time
- No timing attacks on key comparison
- Keys never logged

### Rate Limiting

- Redis-backed distributed limiting
- Per-IP tracking
- Automatic key expiration

### Best Practices

- Dependencies regularly audited
- Rust memory safety guarantees
- No unsafe code blocks
- Input validation on all endpoints

## Contact

Security Team: security@titan.dev
