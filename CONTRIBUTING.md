# Contributing to CERBERUS

Thank you for your interest in contributing to CERBERUS! This document provides guidelines for contributions.

## 🔧 Development Setup

```bash
# Clone the repository
git clone https://github.com/DaviBonetto/CERBERUS-L2-Gateway-Security.git
cd CERBERUS-L2-Gateway-Security

# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Redis
sudo apt-get install -y redis-server
sudo service redis-server start

# Build the project
cargo build

# Run tests
cargo test

# Run with logging
RUST_LOG=info cargo run
```

## 📝 Commit Convention

We use conventional commits. Format:

```
<type>(<scope>): <subject>

<body>
```

### Types

- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation
- `style`: Formatting
- `refactor`: Code restructuring
- `perf`: Performance improvement
- `test`: Adding tests
- `build`: Build system changes
- `ci`: CI/CD changes
- `security`: Security fixes

### Examples

```
feat(auth): implement x-titan-key header validation
fix(limiter): resolve race condition in Redis increment
docs(readme): add architecture diagram
perf(middleware): optimize header extraction
```

## 🔀 Pull Request Process

1. Fork the repository
2. Create a feature branch: `git checkout -b feat/amazing-feature`
3. Make your changes
4. Run tests: `cargo test`
5. Run clippy: `cargo clippy -- -D warnings`
6. Run formatter: `cargo fmt`
7. Commit with conventional format
8. Push and create PR

## 🧪 Testing

```bash
# Unit tests
cargo test

# Integration tests
cargo test --test integration

# With coverage
cargo tarpaulin --out Html
```

## 📐 Code Style

- Follow Rust API guidelines
- Use `cargo fmt` before committing
- No warnings from `cargo clippy`
- Document public APIs with `///` comments
- Use meaningful variable names

## 🔒 Security

For security vulnerabilities, please email security@titan.dev instead of opening a public issue.

## 📜 License

By contributing, you agree that your contributions will be licensed under the MIT License.
