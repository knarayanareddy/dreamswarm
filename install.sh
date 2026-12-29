#!/usr/bin/env bash
set -euo pipefail

LATEST_VERSION="0.1.0"
REPO="knarayanareddy/dreamswarm"
BINARY_NAME="dreamswarm"
INSTALL_DIR="${DREAMSWARM_INSTALL_DIR:-$HOME/.local/bin}"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

info() { echo -e "${GREEN}▸${NC} $1"; }
warn() { echo -e "${YELLOW}▸${NC} $1"; }
error() { echo -e "${RED}▸${NC} $1" >&2; }

# Detect platform
detect_platform() {
    local os arch
    case "$(uname -s)" in
        Linux*) os="linux" ;;
        Darwin*) os="darwin" ;;
        *) error "Unsupported OS: $(uname -s)"; exit 1 ;;
    esac
    case "$(uname -m)" in
        x86_64|amd64) arch="x86_64" ;;
        aarch64|arm64) arch="aarch64" ;;
        *) error "Unsupported architecture: $(uname -m)"; exit 1 ;;
    esac
    echo "${os}-${arch}"
}

# Resolve the newest release tag from GitHub. Falls back to the pinned version
# when the API is unreachable or rate limited.
resolve_version() {
    local api="https://api.github.com/repos/${REPO}/releases/latest"
    local tag
    tag=$(curl -fsSL "$api" 2>/dev/null | sed -n 's/^[[:space:]]*"tag_name":[[:space:]]*"v\{0,1\}\([^"]*\)".*/\1/p' | head -n 1 || true)
    if [ -n "$tag" ]; then
        echo "$tag"
    else
        echo "$LATEST_VERSION"
    fi
}

main() {
    echo ""
    echo "  DreamSwarm Installer"
    echo "  ────────────────────────────────"
    echo ""

    local platform
    platform=$(detect_platform)
    info "Detected platform: ${platform}"

    # Build from source when run inside a checkout.
    if [ -f "Cargo.toml" ] && [ -f "src/main.rs" ]; then
        info "Local source detected. Building for release..."
        cargo build --release --locked
        mkdir -p "$INSTALL_DIR"
        cp target/release/${BINARY_NAME} "$INSTALL_DIR/"
        chmod +x "$INSTALL_DIR/$BINARY_NAME"
    else
        local version
        version=$(resolve_version)
        info "Installing DreamSwarm v${version}..."
        local asset="${BINARY_NAME}-${platform}.tar.gz"
        local url="https://github.com/${REPO}/releases/download/v${version}/${asset}"
        local checksum_url="${url}.sha256"

        # Create temp directory
        local tmpdir
        tmpdir=$(mktemp -d)
        trap 'rm -rf "$tmpdir"' EXIT

        # Download (keep the release asset name so the checksum file matches)
        info "Downloading DreamSwarm v${version}..."
        curl -fsSL "$url" -o "${tmpdir}/${asset}"
        if curl -fsSL "$checksum_url" -o "${tmpdir}/${asset}.sha256"; then
            # Verify checksum
            info "Verifying checksum..."
            (cd "$tmpdir" && if command -v sha256sum &>/dev/null; then
                sha256sum -c "${asset}.sha256"
            elif command -v shasum &>/dev/null; then
                shasum -a 256 -c "${asset}.sha256"
            else
                warn "Cannot verify checksum (sha256sum/shasum not found)"
            fi)
        else
            error "Missing checksum file ${checksum_url}; refusing to install unverified binary."
            exit 1
        fi

        # Extract
        info "Extracting..."
        tar xzf "${tmpdir}/${asset}" -C "$tmpdir"

        # Install
        mkdir -p "$INSTALL_DIR"
        mv "${tmpdir}/${BINARY_NAME}" "$INSTALL_DIR/"
        chmod +x "$INSTALL_DIR/$BINARY_NAME"
    fi

    info "Installed to ${INSTALL_DIR}/${BINARY_NAME}"

    # Check PATH
    if ! echo "$PATH" | tr ':' '\n' | grep -q "^${INSTALL_DIR}$"; then
        warn "Add to your PATH:"
        echo ""
        echo "  export PATH=\"${INSTALL_DIR}:\$PATH\""
        echo ""
    fi

    # Verify
    if command -v "$BINARY_NAME" &>/dev/null; then
        info "Installation complete!"
        echo ""
        "$BINARY_NAME" --version
    else
        info "Installation complete. Restart your shell or add ${INSTALL_DIR} to PATH."
    fi

    echo ""
    echo "  Get started:"
    echo "  export ANTHROPIC_API_KEY=sk-ant-..."
    echo "  dreamswarm"
    echo ""
}

main "$@"
