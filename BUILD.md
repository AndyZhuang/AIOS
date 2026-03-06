# AgentOS Desktop - Build Instructions

## Quick Start

### Prerequisites

**Windows:**
```powershell
# Install Node.js from https://nodejs.org/
# Install Rust from https://rustup.rs/
# Install Visual Studio Build Tools with C++ workload
```

**macOS:**
```bash
# Install Node.js
brew install node

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Xcode Command Line Tools
xcode-select --install
```

**Linux (Ubuntu/Debian):**
```bash
sudo apt-get update
sudo apt-get install -y \
  libgtk-3-dev \
  libwebkit2gtk-4.1-dev \
  libappindicator3-dev \
  librsvg2-dev \
  patchelf \
  build-essential \
  curl \
  wget \
  file
```

## Build Commands

```bash
# Navigate to project
cd agent-os

# Install dependencies
pnpm install

# Build for current platform
pnpm tauri build

# Or use the build script
chmod +x scripts/build.sh
./scripts/build.sh
```

## Platform-Specific Outputs

After successful build:

- **Windows**: `src-tauri/target/release/bundle/nsis/AgentOS Desktop_0.1.0_x64-setup.exe`
- **macOS**: 
  - `src-tauri/target/release/bundle/dmg/AgentOS Desktop_0.1.0_aarch64.dmg`
  - `src-tauri/target/release/bundle/app/AgentOS Desktop.app`
- **Linux**: 
  - `src-tauri/target/release/bundle/deb/agent-os_0.1.0_amd64.deb`
  - `src-tauri/target/release/bundle/appimage/agent-os_0.1.0_amd64.AppImage`

## Troubleshooting

### Windows
- **WebView2 not found**: Install Microsoft Edge WebView2 Runtime
- **Visual Studio errors**: Ensure "Desktop development with C++" workload is installed

### macOS
- **Code signing errors**: Disable code signing for development:
  ```bash
  export CODE_SIGN_IDENTITY=""
  export CODE_SIGNING_REQUIRED=NO
  ```

### Linux
- **pkg-config errors**: Install development libraries
- **WebKit errors**: Ensure webkit2gtk-4.1-dev is installed

## Development

```bash
# Run in development mode
pnpm tauri dev

# Run frontend only
pnpm dev

# Build frontend only
pnpm build
```

## Testing

```bash
# Test frontend
pnpm test

# Lint
pnpm lint

# Type check
pnpm typecheck
```
