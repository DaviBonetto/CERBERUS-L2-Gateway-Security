#!/bin/bash
# =============================================================================
# CERBERUS - High Performance API Gateway Setup Script
# System 09/300 | Senior Security Engineer (Rust Specialist)
# =============================================================================

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
CYAN='\033[0;36m'
NC='\033[0m'

log() { echo -e "${CYAN}[CERBERUS]${NC} $1"; }
success() { echo -e "${GREEN}[✓]${NC} $1"; }
warn() { echo -e "${YELLOW}[!]${NC} $1"; }
error() { echo -e "${RED}[✗]${NC} $1"; }

echo ""
echo "╔═══════════════════════════════════════════════════════════════╗"
echo "║                                                               ║"
echo "║       ██████╗███████╗██████╗ ██████╗ ███████╗██████╗ ██╗   ██╗║"
echo "║      ██╔════╝██╔════╝██╔══██╗██╔══██╗██╔════╝██╔══██╗██║   ██║║"
echo "║      ██║     █████╗  ██████╔╝██████╔╝█████╗  ██████╔╝██║   ██║║"
echo "║      ██║     ██╔══╝  ██╔══██╗██╔══██╗██╔══╝  ██╔══██╗██║   ██║║"
echo "║      ╚██████╗███████╗██║  ██║██████╔╝███████╗██║  ██║╚██████╔╝║"
echo "║       ╚═════╝╚══════╝╚═╝  ╚═╝╚═════╝ ╚══════╝╚═╝  ╚═╝ ╚═════╝ ║"
echo "║                                                               ║"
echo "║              L2 GATEWAY SECURITY | TITAN PROTOCOL             ║"
echo "╚═══════════════════════════════════════════════════════════════╝"
echo ""

# =============================================================================
# PHASE 1: Redis Infrastructure
# =============================================================================
log "Phase 1: Setting up Redis infrastructure..."

if ! command -v redis-cli &> /dev/null; then
    log "Installing Redis server..."
    sudo apt-get update -qq
    sudo apt-get install -y redis-server
    success "Redis installed"
else
    success "Redis already installed"
fi

log "Starting Redis service..."
sudo service redis-server start 2>/dev/null || true
sleep 1

log "Verifying Redis connection..."
PONG=$(redis-cli ping 2>/dev/null || echo "FAIL")
if [ "$PONG" == "PONG" ]; then
    success "Redis is running: $PONG"
else
    error "Redis failed to start. Attempting restart..."
    sudo service redis-server restart
    sleep 2
    PONG=$(redis-cli ping 2>/dev/null || echo "FAIL")
    if [ "$PONG" == "PONG" ]; then
        success "Redis is now running: $PONG"
    else
        error "Redis could not be started. Please check manually."
        exit 1
    fi
fi

# =============================================================================
# PHASE 2: Rust Toolchain
# =============================================================================
log "Phase 2: Setting up Rust toolchain..."

if ! command -v cargo &> /dev/null; then
    log "Installing Rust via rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
    success "Rust installed: $(rustc --version)"
else
    success "Rust already installed: $(rustc --version)"
fi

# =============================================================================
# PHASE 3: Project Setup
# =============================================================================
log "Phase 3: Setting up CERBERUS project..."

PROJECT_DIR="$HOME/CERBERUS-L2-Gateway-Security"

if [ ! -d "$PROJECT_DIR" ]; then
    log "Cloning repository..."
    cd ~
    git clone https://github.com/DaviBonetto/CERBERUS-L2-Gateway-Security.git
fi

cd "$PROJECT_DIR"

if [ ! -f "Cargo.toml" ]; then
    log "Initializing Rust project..."
    cargo init --bin
    success "Cargo project initialized"
fi

# =============================================================================
# PHASE 4: Build Project
# =============================================================================
log "Phase 4: Building CERBERUS..."

cargo build --release 2>&1 | tail -20

if [ $? -eq 0 ]; then
    success "Build successful!"
else
    error "Build failed. Check error messages above."
    exit 1
fi

# =============================================================================
# PHASE 5: Final Verification
# =============================================================================
log "Phase 5: Final verification..."

echo ""
echo "══════════════════════════════════════════════════════════════════"
echo "                    CERBERUS SETUP COMPLETE"
echo "══════════════════════════════════════════════════════════════════"
echo ""
echo "  Redis:    $(redis-cli ping 2>/dev/null || echo 'NOT RUNNING')"
echo "  Rust:     $(rustc --version)"
echo "  Cargo:    $(cargo --version)"
echo "  Binary:   target/release/cerberus-l2-gateway-security"
echo ""
echo "  To run the server:"
echo "    cd $PROJECT_DIR"
echo "    cargo run --release"
echo ""
echo "  To test rate limiting:"
echo "    ./scripts/attack_test.sh"
echo ""
echo "══════════════════════════════════════════════════════════════════"
