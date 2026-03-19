# AgentLite

Voice-first personal AI agent anyone can use. "The agent your mom can set up in 5 minutes." Desktop app with voice input/output, visual UI, built-in safety, and budget control.

## Project Overview

AgentLite is an open-source desktop AI agent designed for non-technical users. Unlike OpenClaw (CLI, Node.js, Docker, 60min setup), AgentLite is a single desktop app with voice as the primary interface. Users speak to their agent, the agent speaks back, asks for voice confirmation before executing actions, and shows everything visually.

**Core principle:** If a feature requires a terminal, it doesn't ship.

**Activation model:** App lives in the system tray. User presses a global hotkey (Alt+Space) → floating VoiceOrb popup appears instantly, already listening. Speak → get answer → popup auto-hides. Feels always-available without always-listening. Wake word ("Hey Agent") is a V2 opt-in feature.

**Target users:** Non-developers who want a personal AI assistant. The "mom test" — if your mom can't set it up and use it, it's not simple enough.

## Tech Stack

- **Desktop framework:** Tauri 2 (Rust backend + WebView frontend)
- **Frontend:** React 19 + TypeScript (strict)
- **Styling:** Tailwind CSS 4
- **State management:** Zustand
- **Build:** Vite
- **System tray + Global hotkey:** Tauri's tray API + global-shortcut plugin
- **Voice — STT:** Web Speech API (default) / Whisper.cpp sidecar (local) / OpenAI Whisper API (cloud)
- **Voice — TTS:** Web Speech API (default) / OpenAI TTS / Kokoro / Piper (local sidecars)
- **Voice — Wake Word (V2):** Optional "Hey Agent" via Picovoice Porcupine (opt-in only)
- **LLM providers:** Anthropic (Claude), OpenAI (GPT), Ollama (local)
- **Database:** SQLite via rusqlite (conversations, memory, settings, budget, channels)
- **IPC:** Tauri's invoke/event system (Rust ↔ React)
- **Package manager:** pnpm
- **Linting:** Biome
- **Testing:** Vitest (frontend) + Rust unit tests (backend, 19 tests)

## Project Structure

```
agentlite/
├── src-tauri/                    # Rust backend (Tauri)
│   ├── src/
│   │   ├── main.rs              # Binary entry point
│   │   ├── lib.rs               # Tauri app setup: tray, hotkey, plugins, window events
│   │   ├── config.rs            # AppConfig TOML load/save
│   │   ├── db.rs                # SQLite schema init (7 tables)
│   │   ├── commands/            # Tauri IPC commands
│   │   │   ├── agent.rs         # send_message, approve/deny actions, clear history
│   │   │   ├── voice.rs         # STT, TTS, wake word commands
│   │   │   ├── settings.rs      # Settings CRUD + autostart toggle
│   │   │   ├── budget.rs        # Budget summary query
│   │   │   ├── memory.rs        # Memory facts CRUD + forget all
│   │   │   ├── channels.rs      # Telegram connect/disconnect, channel messages
│   │   │   └── window.rs        # Floating orb show/hide/toggle, main window
│   │   ├── agent/               # Agent runtime
│   │   │   ├── runtime.rs       # Message processing: LLM call + tool handling + memory
│   │   │   ├── providers.rs     # Anthropic/OpenAI/Ollama API clients + model resolver
│   │   │   ├── tools.rs         # 7 tools: calculator, weather, search, notes, reminders, timer
│   │   │   └── memory.rs        # Fact extraction, SQLite CRUD, system prompt injection
│   │   ├── voice/               # Voice pipeline
│   │   │   ├── stt.rs           # Whisper.cpp sidecar management
│   │   │   ├── tts.rs           # OpenAI TTS + local sidecar (Kokoro/Piper) + sentence splitter
│   │   │   ├── vad.rs           # Energy-based Voice Activity Detection
│   │   │   └── wakeword.rs      # Picovoice Porcupine wake word detector
│   │   ├── budget/              # Cost tracking
│   │   │   ├── tracker.rs       # Token estimation, cost calc, SQLite recording
│   │   │   └── limiter.rs       # Budget check (5 levels) + warning messages
│   │   └── channels/            # Messaging platform adapters
│   │       ├── manager.rs       # Channel CRUD, message routing, Telegram polling loop
│   │       ├── telegram.rs      # Telegram Bot API client (full implementation)
│   │       └── whatsapp.rs      # WhatsApp Web bridge scaffold (sidecar architecture)
│   ├── capabilities/default.json # Tauri permission capabilities
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/                          # React frontend
│   ├── App.tsx                   # Root: loading → onboarding → main/floating routing
│   ├── main.tsx                  # Entry point
│   ├── windows/
│   │   ├── MainWindow.tsx       # Full app: sidebar (Chat/Dashboard/Settings) + content
│   │   └── FloatingOrb.tsx      # Floating popup: voice orb + transcription + actions + budget
│   ├── pages/
│   │   ├── Onboarding.tsx       # 4-step setup wizard (voice/provider/budget/activation)
│   │   ├── Chat.tsx             # Chat view with voice toggle + TTS + action cards
│   │   ├── Settings.tsx         # All settings: AI, voice, budget, persona, memory, channels, wake word
│   │   └── Dashboard.tsx        # Budget meter + cost-by-model + recent activity
│   ├── components/
│   │   ├── VoiceOrb.tsx         # Animated orb (5 states, audio-reactive, click-to-toggle)
│   │   ├── ActionCard.tsx       # Pending action approval (compact + full, voice yes/no)
│   │   ├── ChatBubble.tsx       # Message bubble (user/assistant)
│   │   ├── BudgetMeter.tsx      # Budget gauge (full + compact, color-coded)
│   │   ├── TextInput.tsx        # Text input bar with send button
│   │   └── ChannelConnect.tsx   # Telegram/WhatsApp connection UI + message feed
│   ├── hooks/
│   │   ├── useVoice.ts          # Web Speech API: listen, interim/final results, audio level
│   │   ├── useTTS.ts            # TTS queue: Web Speech / backend, interruption, sentence split
│   │   ├── useAutoHide.ts       # Floating window auto-hide timer
│   │   └── useBudget.ts         # Budget summary fetch
│   ├── stores/
│   │   ├── agent.ts             # Messages, pending actions, send/approve/deny
│   │   ├── settings.ts          # All config with backend persistence
│   │   ├── voice.ts             # Voice state
│   │   └── window.ts            # Window mode (floating vs main)
│   ├── lib/
│   │   ├── tauri.ts             # Typed Tauri invoke wrappers
│   │   ├── audio.ts             # MediaRecorder + WAV utilities
│   │   └── format.ts            # Timestamp/text formatting
│   └── styles/
│       └── globals.css          # Tailwind + orb animations + glassmorphism + transitions
├── docs/
│   ├── PRD.md                   # Product Requirements Document
│   └── TASKS.md                 # Phased implementation plan (10 phases)
├── package.json
├── tsconfig.json
├── tsconfig.node.json
├── vite.config.ts
├── vitest.config.ts
├── biome.json
├── LICENSE                       # Apache 2.0
├── README.md
├── CHANGELOG.md
└── CLAUDE.md                     # This file
```

## Commands

```bash
# Development — requires Rust (cargo) in PATH
export PATH="$HOME/.cargo/bin:$PATH"  # If cargo not in PATH
pnpm install                          # Install frontend deps
pnpm tauri dev                        # Run app in dev mode (hot reload)
pnpm tauri build                      # Build distributable (.dmg, .msi, .AppImage)

# Frontend only
pnpm dev                     # Vite dev server (frontend only, no Tauri)
pnpm build                   # Build frontend
pnpm test                    # Run Vitest
pnpm lint                    # Biome check
pnpm lint:fix                # Biome auto-fix
pnpm typecheck               # tsc --noEmit

# Rust backend
cd src-tauri && cargo test --lib  # Run all 19 Rust tests
cd src-tauri && cargo check       # Type check without building
cd src-tauri && cargo clippy      # Rust linter
```

## Coding Rules

### TypeScript (Frontend)
- Strict TypeScript: no `any`, no `@ts-ignore`, no `as` casts unless absolutely necessary
- React: functional components only, hooks for all state
- Use Zustand for global state, React state for local UI state
- All Tauri IPC calls go through typed wrappers in `src/lib/tauri.ts`
- Tailwind for all styling — no CSS files except globals.css
- Accessible: every interactive element needs aria labels, keyboard navigation
- Use refs for mount-only effects to satisfy Biome exhaustive-deps

### Rust (Backend)
- Use `thiserror` for custom error types, never `unwrap()` in production code
- Use `serde` for all serialization
- All Tauri commands return `Result<T, String>` for proper error handling to frontend
- Use `tokio` for async operations
- SQLite operations use `rusqlite` with prepared statements (no string interpolation)
- Use `#[allow(dead_code)]` for intentionally unused placeholder code (e.g., WhatsApp scaffold)

### Activation & Window Model
- IMPORTANT: The app has TWO window modes:
  1. **Floating VoiceOrb** — glassmorphism popup (~400x500px), appears on global hotkey, always-on-top, transparent background, shows VoiceOrb + live transcription + action cards + compact budget. Auto-hides after 8s of inactivity.
  2. **Main Window** — full app window with Chat, Dashboard, Settings. Opens from tray. Close button hides to tray.
- The global hotkey (default: Alt+Space, fallback: Ctrl+Shift+A) registered via `tauri-plugin-global-shortcut`
- On hotkey press: if floating window hidden → show + start listening. If visible → hide.
- Floating window created dynamically on first use (not in tauri.conf.json)
- System tray: right-click menu (Open, Quick Voice, Settings, Quit), left-click opens main window

### Voice Pipeline
- Voice is the PRIMARY interface. Text input is the fallback.
- Voice auto-starts when floating VoiceOrb appears (no button press required)
- 2s silence → auto-finalize → send to agent
- TTS speaks every response, then resumes listening for next turn
- User speaking interrupts TTS playback
- Voice confirmation: pending actions detected via "yes/no/yeah/nope/cancel" patterns
- In floating mode: voice/keyboard toggle via bottom bar

### Agent Architecture
- `send_message` flow: budget check → add to history → LLM call → parse tool calls → execute/confirm → record budget → append warnings → return
- LLM providers auto-resolve model names (e.g., OpenAI provider won't use "claude-sonnet-4-6")
- Tool calls parsed from ```tool JSON blocks in LLM response
- Memory facts extracted heuristically after each user message, injected into system prompt
- Telegram messages routed through the same agent runtime as desktop messages

### UX Principles
- NEVER show a terminal, command line, or code to the user
- Error messages must be human-readable
- Every action the agent takes must be visible in the UI with an undo option
- Budget warnings must be proactive (50%, 75%, 90%, 100%)
- Floating mode = quick interactions. Full window = extended conversations.
- Onboarding runs once on first launch, then app starts minimized to tray

## Architecture Decisions

- **Two-window model** inspired by Spotlight (macOS) / Raycast / PowerToys Run
- **Tauri over Electron:** 10-20x smaller binary, Rust security, better performance
- **Global shortcut with fallback:** Alt+Space preferred, Ctrl+Shift+A if Alt+Space taken
- **Web Speech API as default STT/TTS:** Zero setup, works immediately. Whisper/Kokoro/Piper as upgrades.
- **Budget tracking in Rust backend:** Every LLM call tracked with token estimation and per-model pricing
- **Heuristic memory extraction:** No LLM call needed to extract facts — pattern matching on user messages
- **Tagged enum responses:** `FrontendResponse` with `#[serde(tag = "type")]` for Text/ToolResult/PendingAction
- **Channel messages through agent runtime:** Telegram/WhatsApp messages get the same AI + tools + memory as desktop

## Important Context

- Read `docs/PRD.md` for full product requirements, voice UX flows, and onboarding design
- Read `docs/TASKS.md` for the phased implementation plan (all 10 phases complete)
- This app targets NON-DEVELOPERS. Every UX decision must pass the "mom test"
- Privacy-first: default to local STT/TTS. Cloud APIs are opt-in. NO always-listening.
- The VoiceOrb floating popup is the hero of the product
