#!/bin/bash

# AgentOS Desktop Build Script

set -e

echo "=== AgentOS Desktop Build Script ==="
echo ""

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Check Node.js
if ! command -v node &> /dev/null; then
    echo -e "${RED}Error: Node.js is not installed${NC}"
    exit 1
fi

# Check Rust
if ! command -v cargo &> /dev/null; then
    echo -e "${RED}Error: Rust is not installed${NC}"
    exit 1
fi

echo -e "${GREEN}Node.js: $(node --version)${NC}"
echo -e "${GREEN}Rust: $(rustc --version)${NC}"
echo ""

# Detect OS
OS="$(uname -s)"
case "$OS" in
    Linux*)
        echo -e "${YELLOW}Detected: Linux${NC}"
        # Check for required libraries
        if ! pkg-config --exists glib-2.0 2>/dev/null; then
            echo -e "${YELLOW}Warning: GTK libraries not found${NC}"
            echo "Please install:"
            echo "  sudo apt-get install libgtk-3-dev libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev"
            echo ""
        fi
        ;;
    Darwin*)
        echo -e "${YELLOW}Detected: macOS${NC}"
        ;;
    MINGW*|MSYS*|CYGWIN*)
        echo -e "${YELLOW}Detected: Windows${NC}"
        ;;
esac

echo ""
echo "=== Installing dependencies ==="
pnpm install

echo ""
echo "=== Building frontend ==="
pnpm build

echo ""
echo "=== Building Tauri application ==="
pnpm tauri build

echo ""
echo -e "${GREEN}=== Build complete! ===${NC}"
echo ""
echo "Output locations:"
case "$OS" in
    MINGW*|MSYS*|CYGWIN*)
        echo "  Windows: src-tauri/target/release/bundle/nsis/"
        ;;
    Darwin*)
        echo "  macOS: src-tauri/target/release/bundle/dmg/"
        echo "  macOS: src-tauri/target/release/bundle/app/"
        ;;
    *)
        echo "  Linux: src-tauri/target/release/bundle/deb/"
        echo "  Linux: src-tauri/target/release/bundle/appimage/"
        ;;
esac
