# =============================================================================
# CERBERUS Multi-Stage Dockerfile
# Optimized for minimal image size and maximum security
# =============================================================================

# Stage 1: Build
FROM rust:1.75-slim-bookworm AS builder

WORKDIR /app

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy manifests first for layer caching
COPY Cargo.toml Cargo.lock ./

# Create dummy main for dependency caching
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release
RUN rm -rf src

# Copy actual source
COPY src ./src

# Build for release (touch to invalidate cache)
RUN touch src/main.rs
RUN cargo build --release

# Verify binary exists
RUN ls -la target/release/

# Stage 2: Runtime
FROM debian:bookworm-slim

WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Create non-root user
RUN groupadd -r cerberus && useradd -r -g cerberus cerberus

# Copy binary from builder
COPY --from=builder /app/target/release/cerberus-l2-gateway-security /app/cerberus

# Set ownership
RUN chown -R cerberus:cerberus /app

# Switch to non-root user
USER cerberus

# Environment
ENV RUST_LOG=info
ENV PORT=8080

# Expose port
EXPOSE 8080

# Health check
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:8080/health || exit 1

# Run
CMD ["./cerberus"]
