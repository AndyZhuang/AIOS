# Agent OS

A desktop AI Agent Operating System built with Tauri 2.0, featuring 7 autonomous AI agents with comprehensive LLM provider support.

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-blue" alt="Platform">
  <img src="https://img.shields.io/github/stars/aios-project/agent-os" alt="Stars">
  <img src="https://img.shields.io/github/license/aios-project/agent-os" alt="License">
  <img src="https://img.shields.io/badge/Rust-1.75+-orange" alt="Rust">
  <img src="https://img.shields.io/badge/React-18+-blue" alt="React">
</p>

## Features

### 🤖 7 Autonomous Agents (Hands)

| Agent | Icon | Description |
|-------|------|-------------|
| **Researcher** | 🔍 | Deep autonomous research with source citation |
| **Collector** | 📡 | OSINT monitoring and change detection |
| **Lead** | 🎯 | Prospect discovery and scoring |
| **Clip** | ✂️ | Video content processing |
| **Browser** | 🌐 | Web automation with approval gates |
| **Predictor** | 📊 | Forecasting with confidence intervals |
| **Twitter** | 🐦 | Social media management |

### 🔌 20+ LLM Providers (100+ Models)

- **OpenAI**: GPT-4o, o1, o3, GPT-4 Turbo
- **Anthropic**: Claude 4.5 Sonnet, Claude 3.5 Haiku
- **Google**: Gemini 2.0 Flash, Gemini 1.5 Pro
- **Ollama**: Llama 3.3, Mistral, Qwen 2.5 (Local)
- **DeepSeek**: Chat, Coder, Reasoner
- **Groq**: Llama 3.3 70B, Mixtral
- **Mistral AI**: Mistral Large, Codestral
- **Cohere**: Command R+
- **Meta Llama**: 3.1 405B, 3.2 Vision
- **Fireworks AI**: Llama 3.3 405B
- **Perplexity**: Sonar Large/Small
- **Together AI**: Llama 3.3 70B
- **Azure OpenAI**: GPT-4o, GPT-3.5 Turbo
- **AWS Bedrock**: Claude 3.5 Sonnet, Llama 3.1
- **xAI**: Grok 2, Grok 2 Vision
- **MiniMax**: M2.1, Abab 6.5S
- **Moonshot**: V1 8K/32K/128K

### 📦 Built with

- **Frontend**: React 18 + TypeScript + Vite
- **Backend**: Rust + Tauri 2.0
- **State**: Zustand with persistence
- **UI**: Lucide React icons, custom CSS

## Screenshots

```
┌─────────────────────────────────────────────────────┐
│ AgentOS                                             │
├────────┬────────────────────────────────────────────┤
│        │  Dashboard                                  │
│ 📊    │  ┌─────┐ ┌─────┐ ┌─────┐ ┌─────┐         │
│ Dash   │  │  2  │ │  0  │ │  7  │ │  0  │         │
│        │  │Active│ │Tasks│ │Agents│ │Pend │         │
│ 🤖    │  └─────┘ └─────┘ └─────┘ └─────┘         │
│ Agents │                                            │
│        │  Agents Overview    │  Recent Activity     │
│ 💬    │  ┌──────────────┐  │  ┌──────────────┐   │
│ Chat   │  │ 🔍 Researcher│  │  │ ✓ Agent     │   │
│        │  │ 📡 Collector│  │  │   started   │   │
│ ⚙️    │  │ 🎯 Lead      │  │  └──────────────┘   │
│ Set   │  └──────────────┘  │                      │
└────────┴────────────────────────────────────────────┘
```

## Installation

### Pre-built Releases

Download the latest release for your platform from [Releases](https://github.com/aios-project/agent-os/releases):

**Windows:**
- Download `AgentOS_0.1.0_x64-setup.exe`
- Run the installer

**macOS:**
- Download `AgentOS_0.1.0_aarch64.dmg`
- Drag to Applications

### Build from Source

#### Prerequisites

- [Rust](https://rustup.rs/) 1.75+
- [Node.js](https://nodejs.org/) 18+
- [npm](https://npmjs.com/)

#### Build Steps

```bash
# Clone repository
git clone https://github.com/aios-project/agent-os.git
cd agent-os

# Install dependencies
npm install

# Build frontend
npm run build

# Build Tauri app
npm run tauri build

# Output: src-tauri/target/release/bundle/
```

#### Windows Build Output

After building, the exe installer will be at:
```
src-tauri/target/release/bundle/nsis/AgentOS_0.1.0_x64-setup.exe
```

The portable executable is at:
```
src-tauri/target/release/AgentOS.exe
```

## Configuration

### Setting up LLM Provider

1. Open Settings (⚙️)
2. Select your preferred provider
3. Choose a model
4. Enter your API key
5. Click Save

## Project Structure

```
agent-os/
├── src/                    # React frontend
│   ├── components/         # UI components
│   ├── pages/             # Dashboard, Agents, Chat, Settings
│   ├── stores/            # Zustand state management
│   ├── hooks/             # Custom React hooks
│   └── styles/            # Global CSS
├── src-tauri/             # Rust backend
│   ├── src/
│   │   ├── agents/        # 7 agent implementations
│   │   ├── llm/           # LLM provider integrations (100+ models)
│   │   ├── memory/        # SQLite storage
│   │   ├── tools/         # Agent tools
│   │   ├── scheduler/     # Task scheduling
│   │   └── security/      # Security layers
│   └── Cargo.toml
├── SPEC.md                # Detailed specification
└── README.md
```

## Development

```bash
# Development mode
npm run tauri dev

# Run frontend only
npm run dev

# Check for Rust errors
cd src-tauri && cargo check
```

## Security

- API keys stored locally, never sent to external servers
- SQLite database for local memory storage
- Input validation and sanitization
- Secure IPC between frontend and backend

## License

MIT License - see [LICENSE](LICENSE) for details.

## Acknowledgments

Inspired by [OpenFang](https://github.com/SyLastTech/OpenFang) - Open-source Agent Operating System in Rust.

---

<p align="center">Built with ❤️ using Tauri + React + Rust</p>
