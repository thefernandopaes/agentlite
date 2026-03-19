# AgentLite — Implementation Tasks

Execute phases in order. Each phase results in a working, testable app.

## Phase 1: Tauri Shell + Tray + Hotkey (Days 1-3)

### Day 1: Project Scaffold
- [x] Initialize Tauri 2 project: `pnpm create tauri-app agentlite`
  - Frontend: React + TypeScript + Vite
  - Rust backend: default Tauri setup
- [x] Configure TypeScript strict mode
- [x] Install + configure: Tailwind CSS 4, Zustand, Biome
- [x] Configure Vitest
- [x] Create project structure as defined in CLAUDE.md
- [x] Install Tauri plugins:
  - `tauri-plugin-global-shortcut` (global hotkey)
  - `tauri-plugin-shell` (sidecar management)
  - `tauri-plugin-notification` (reminders)
  - `tauri-plugin-autostart` (launch on boot)
- [x] Verify: `pnpm tauri dev` opens a window

### Day 2: System Tray + Two-Window Model
- [x] Create system tray (in lib.rs):
  - System tray icon with default icon
  - Right-click menu: "Open AgentLite", "Quick Voice", "Settings", "Quit"
  - Left-click: open main window
  - Tray icon state management: idle (blue) — active/warning states pending
- [x] Create `src-tauri/src/commands/window.rs`:
  - `show_floating_orb()` — creates/shows floating window
  - `hide_floating_orb()` — hides floating window
  - `show_main_window()` — shows full app window
  - `toggle_floating_orb()` — toggle for hotkey
- [x] Configure Tauri for two windows in `tauri.conf.json`:
  - Main window: `"main"` — standard window
  - Floating window: `"floating"` — borderless, transparent, always-on-top, initially hidden, no taskbar entry (created dynamically)
- [x] Register global shortcut (Alt+Space) via `tauri-plugin-global-shortcut`:
  - On press → invoke `toggle_floating_orb`
  - Handle conflicts: falls back to Ctrl+Shift+A if Alt+Space taken
- [x] Frontend: Create `src/windows/FloatingOrb.tsx`:
  - VoiceOrb component + text input
  - Transparent/borderless styling
  - Escape key → hide window
- [x] Frontend: Create `src/windows/MainWindow.tsx`:
  - Shell with sidebar: Chat, Dashboard, Settings
  - [ ] On window close (X button) → hide to tray instead of quit (pending)
  - [ ] Show tooltip on first close (pending)
- [x] Verify: app starts → appears in tray → hotkey shows floating popup → Escape hides it → click tray opens main window

### Day 3: Basic Chat (Text Only)
- [x] Create `src-tauri/src/agent/providers.rs`:
  - Implement AnthropicProvider (Claude API via reqwest)
  - Implement OpenAIProvider (GPT API via reqwest)
  - Implement OllamaProvider (local Ollama API)
  - [ ] Streaming support (pending — currently non-streaming)
- [x] Create `src-tauri/src/agent/runtime.rs`:
  - Agent loop: receive message → build prompt → call LLM → return response
  - System prompt with 3 persona options (friendly/professional/minimal)
  - Conversation history (in-memory Vec)
- [x] Create `src-tauri/src/commands/agent.rs`:
  - Tauri command `send_message(text) -> String`
  - Tauri command `clear_history()`
  - [ ] Tauri event `agent:stream` for streaming chunks (pending)
- [x] Create `src-tauri/src/config.rs`:
  - Load/save config from app data dir as TOML
  - Fields: provider, api_key, model, persona, hotkey, auto_start, auto_hide_seconds
- [x] Create `src-tauri/src/db.rs`: SQLite setup
  - Tables: conversations, messages, settings, budget_entries, memory_facts
- [x] Frontend — Floating window: text input at bottom of FloatingOrb
  - Type message → send to agent → show response below orb
  - [ ] Auto-hide after 8s of no interaction (pending)
- [x] Frontend — Main window: full Chat page
  - Text input at bottom, message list, ChatBubble component
  - [ ] Streaming display (pending)
- [x] Both windows share the same agent backend (messages sync via Zustand)
- [ ] Verify: Alt+Space → type question in floating → get answer. Open main window → see same conversation history.

## Phase 2: Voice Pipeline — STT (Days 4-6)

### Day 4: Web Speech API (Quick Win)
- [x] Create `src/hooks/useVoice.ts`:
  - Browser `SpeechRecognition` API
  - Methods: startListening(), stopListening()
  - Events: onFinalResult, onInterimResult, onEnd, onError
  - Audio level monitoring via AnalyserNode (0-1 range)
  - Silence detection: 2s timeout → auto-finalize
- [x] Create `src/components/VoiceOrb.tsx`:
  - Animated orb with CSS keyframe animations
  - States: idle (breathing pulse), listening (fast pulse + audio-reactive scale), thinking (rotating ring), speaking (expanding wave rings), error (red flash)
  - Props: state, audioLevel (0-1), size ('small' | 'large'), onClick
- [x] Integrate into FloatingOrb window:
  - On window show → auto-start listening (no click needed)
  - VoiceOrb shows listening state with audio-reactive scaling
  - Interim transcription appears below orb in real-time
  - On 2s silence → finalize → send to agent → show response
  - On window hide → stop listening, release mic
  - Keyboard/voice toggle via ⌨/🎤 button
- [x] Integrate into Main window Chat page:
  - VoiceOrb in header, smaller size, click to toggle voice on/off
  - Interim transcript shown inline as italic message
  - Text input always visible below as fallback
- [x] TextInput toggle in floating window:
  - ⌨ Type / 🎤 Voice toggle at bottom
  - Click → shows text field, stops voice. Click again → resumes voice
  - In main window: text input always visible below chat

### Day 5: Whisper.cpp Sidecar (Local STT)
- [ ] Download whisper.cpp pre-built binary per platform
- [x] Create `src-tauri/src/voice/stt.rs`:
  - Manage whisper.cpp as Tauri sidecar process
  - Audio file → whisper binary → text via stdout
  - Model management: auto-download from Hugging Face to app data dir
  - Model selection: whisper-base (small/fast) or whisper-large-v3-turbo (accurate)
- [x] Create `src-tauri/src/voice/vad.rs`:
  - Energy-based Voice Activity Detection
  - Detect speech start (energy > threshold) → begin recording
  - Detect 2s silence → stop → signal speech end
  - 3 passing unit tests
- [x] Create `src-tauri/src/commands/voice.rs`:
  - `transcribe_audio` — send WAV bytes to Whisper, get text
  - `is_whisper_available` — check if model exists locally
  - `download_whisper_model` — download model from Hugging Face
- [x] Frontend: `src/lib/audio.ts` — MediaRecorder + WAV conversion utilities
- [x] Settings: STT engine selector (Auto / Web Speech API / Whisper Local / OpenAI Cloud)
- [ ] Verify: speak → Whisper transcribes locally → response appears (needs whisper binary)

### Day 6: Streaming STT + Auto-Hide Polish
- [ ] Streaming transcription: record in 500ms chunks, partial results
- [x] Audio level visualization: AnalyserNode → amplitude → pass to VoiceOrb
- [x] Auto-hide logic for floating window (`useAutoHide` hook):
  - Timer starts after agent finishes responding
  - Resets on any user interaction (keydown, mousedown, mousemove)
  - Default 8s (configurable in settings: 5s/8s/15s/never)
  - [ ] Fade-out animation (CSS defined, not yet triggered)
  - [ ] "stay open" voice command → expand to main window
- [x] CSS animations: fade-out, slide-up-fade for transcript
- [ ] Handle edge cases:
  - [x] Mic permission denied → show error in floating orb
  - [ ] No Whisper model → progress bar download
  - [ ] Audio too quiet → "Could you speak louder?"
  - [x] Hotkey conflict → falls back to Ctrl+Shift+A

## Phase 3: Voice Pipeline — TTS (Days 7-9)

### Day 7: Cloud TTS (Quick Win)
- [x] Create `src-tauri/src/voice/tts.rs`:
  - `synthesize_openai()`: OpenAI TTS API → MP3 audio bytes
  - `synthesize_local()`: Kokoro/Piper sidecar → WAV audio bytes
  - `split_into_sentences()`: text splitting for streaming TTS (3 tests)
- [x] Create `src/hooks/useTTS.ts`:
  - Web Speech API (browser SpeechSynthesis) as default engine
  - OpenAI/Kokoro/Piper via Rust backend as alternatives
  - Queue system: sentences processed sequentially
  - Interruption: `stop()` cancels queue + current utterance
  - Fallback: if backend TTS fails, falls back to Web Speech API
- [x] Agent speaks every response:
  - Response text → split into sentences → TTS queue → play audio
  - VoiceOrb transitions to "speaking" state with wave animations
  - Both floating and main windows support TTS
- [x] TTS muting: auto-muted when user switches to text input in floating mode

### Day 8: Local TTS (Kokoro/Piper)
- [x] Rust sidecar plumbing for Kokoro and Piper TTS:
  - `synthesize_local()` runs binary with --text, --voice, --output, --speed args
  - Model/binary lookup in resource directory
  - [ ] Download Kokoro/Piper binaries per platform (needs external binaries)
- [x] Sentence splitting for streaming TTS behavior
- [x] Settings: TTS engine selector, speed slider (0.5x-2.0x), enable/disable toggle
- [x] TTS muting: automatically muted when user uses text input

### Day 9: Full Voice Loop + Floating UX
- [x] Complete voice loop:
  1. Alt+Space → floating appears → auto-listen
  2. User speaks → orb listening state → transcription
  3. Silence → orb thinking → LLM processes
  4. Response → orb speaking → TTS plays + text shows
  5. TTS done → resume listening for next turn
  6. If silence → auto-hide (configurable timer)
- [x] Interruption: user speaks while TTS playing → stop TTS → listen
- [x] Keyboard: Escape = stop TTS + hide floating window
- [x] Click orb during speech → stop TTS
- [ ] Multi-turn counter: suggest "stay open" after 3 turns
- [ ] Space key to pause/resume TTS

## Phase 4: Voice Confirmation + Tools (Days 10-14)

### Day 10: Tool Framework
- [x] Create `src-tauri/src/agent/tools.rs`:
  - Tool definitions with name, args schema, requires_confirmation flag
  - Tool registry with 7 tools: calculator, weather, web_search, note_save, note_list, reminder, timer
  - Tool call parser (extracts ```tool JSON blocks from LLM responses)
  - Built-in math evaluator (+, -, *, /, parentheses, negation) with 2 tests
  - `describe_action()` for human-readable confirmation messages
- [x] Implement MVP tools:
  - `calculator`: built-in recursive descent math evaluator
  - `weather`: Open-Meteo free API (geocoding + weather, no key needed)
  - `web_search`: DuckDuckGo instant answer API (free, no key)
  - `note_save`: save notes (placeholder — SQLite integration pending)
  - `note_list`: list notes (placeholder)
  - `reminder`: set reminders (placeholder — notification integration pending)
  - `timer`: start timers (placeholder)
- [x] Wire tools into LLM system prompt (tool definitions injected into persona prompt)
- [x] Agent runtime handles tool calls: parse → confirm if needed → execute → return result

### Day 11-12: Voice Confirmation Protocol
- [x] Confirmation system in `commands/agent.rs`:
  - `FrontendResponse` enum: Text | ToolResult | PendingAction
  - `pending_action` stored in AgentState mutex
  - `approve_action` command executes stored tool call
  - `deny_action` command clears pending action
- [x] Create `src/components/ActionCard.tsx` (works in BOTH windows):
  - Action card: tool name, description, approve/deny buttons
  - Compact mode for floating window
  - "Say yes or no" hint text
- [x] Voice confirmation: `isConfirmation()` detects yes/no/yeah/nope/cancel etc.
  - In floating mode: voice result auto-detects confirmation responses
  - Falls through to normal message if not a confirmation
- [x] Frontend agent store handles all 3 response types + approve/deny flow
- [x] ActionCard shown in both FloatingOrb (compact) and Chat (full)

### Day 13-14: Polish Tools + Edge Cases
- [x] Graceful error handling in all tools (network errors, parsing errors)
- [ ] Multi-step tools with per-step confirmation
- [ ] Undo system for reminders, notes
- [ ] Notification: when reminder fires, system notification + tray icon flash
- [ ] Verify: all 7 tools work in both floating and main window modes

## Phase 5: Onboarding Wizard (Days 15-17)

- [x] Create `src/pages/Onboarding.tsx` — 4-step wizard, runs on first launch
- [x] Step 1: Voice Test
  - VoiceOrb with click-to-listen
  - Speaks → shows transcription → "I heard: ... — great, voice works!"
  - Skip option for text-only users
  - Falls back gracefully when voice not supported
- [x] Step 2: AI Provider
  - Three cards: Anthropic / OpenAI / Ollama with visual selection
  - API key input (hidden for Ollama)
  - "Test connection" button validates key with real API call
  - Error/success feedback
- [x] Step 3: Budget
  - Three preset cards: Light ($5) / Regular ($15) / Power ($50)
  - Range slider for custom ($1-$100/week)
  - Live display of selected amount
- [x] Step 4: Activation Tutorial
  - Shows hotkey: Alt+Space with styled kbd element
  - "I tried it, it works!" confirmation
  - Persona picker: Professional / Friendly / Minimal
  - "Start using AgentLite" completes onboarding
- [x] `onboarding_complete` flag persisted in config → skip on next launch
- [x] `budget_weekly_usd` field added to config
- [x] App.tsx routes: loading spinner → onboarding (if first launch) → main window
- [x] Progress dots (1-4) at top of wizard

## Phase 6: Budget System (Days 18-19)

- [x] Create `src-tauri/src/budget/tracker.rs`:
  - Token estimation (~4 chars/token)
  - Cost calculation per model (Anthropic: opus/sonnet/haiku, OpenAI: gpt-4o/mini, Ollama: free)
  - `record_usage()` → stores in SQLite budget_entries table
  - `get_weekly_spend()` → sum since Monday 00:00 UTC
  - `get_recent_entries()` → last N entries for dashboard
  - 3 tests: token estimation, cost calculation, Ollama free
- [x] Create `src-tauri/src/budget/limiter.rs`:
  - `check_budget()` → returns BudgetStatus (Ok/Warning50/Warning75/Warning90/Exceeded)
  - `budget_warning_message()` → voice-friendly warning text per level
  - Budget check wired into `send_message` — runs before every LLM call
  - At 100%: refuses request with explanation of when budget resets
- [x] Budget tracking integrated into `commands/agent.rs`:
  - Records token usage + cost after every LLM response
  - Appends budget warnings to response text when needed
  - Blocks requests when budget exceeded
- [ ] Tray icon reflects budget state (pending — needs icon generation)
- [x] Create `src/components/BudgetMeter.tsx`:
  - Full mode: weekly budget label, spent/limit, percentage, colored progress bar
  - Compact mode: thin bar + spent/limit text (for floating popup footer)
  - Color coding: blue (<50%), yellow (50-75%), amber (75-90%), red (>90%)
- [x] Dashboard page with real data:
  - Budget meter with live spend
  - Cost breakdown by model (calls + total cost)
  - Recent activity list (model, tokens, time, cost)
  - Auto-refreshes every 30 seconds
- [x] Voice warnings integrated (appended to LLM responses):
  - 50%: subtle mention
  - 75%: explicit warning
  - 90%: strong warning + suggest cheaper model
  - 100%: refuse + when budget resets
- [x] `get_budget_summary` Tauri command for frontend

## Phase 7: Memory System (Day 20)

- [x] Create `src-tauri/src/agent/memory.rs`:
  - SQLite CRUD: `get_all_facts()`, `save_fact()`, `delete_fact()`, `delete_all_facts()`
  - `build_memory_context()` — builds memory section for system prompt injection
  - `extract_facts()` — heuristic extraction from conversation (name, location, job, likes, birthday, explicit "remember that" commands)
  - 5 tests: name extraction, location, remember command, no facts, multiple facts
- [x] Memory integrated into agent runtime:
  - Facts injected into system prompt before every LLM call
  - Facts automatically extracted after each user message
  - Source tracking: "conversation" vs "manual"
- [x] Tauri commands: `get_memory_facts`, `add_memory_fact`, `delete_memory_fact`, `forget_everything`
- [x] Settings: Memory section with:
  - Add fact input (text + Enter or click Add)
  - List all facts with delete (✕) buttons
  - "Forget everything" destructive action
  - Explanatory text about auto-learning from conversations

## Phase 8: Platform Polish + Distribution (Days 21-25)

### UI Polish
- [x] Dark/light mode (CSS `prefers-color-scheme` with `.auto-theme` class)
- [x] Floating window: glassmorphism effect (`glass-panel` class: blur, saturate, border, inner shadow)
- [x] Window appear animation (`animate-window-appear`: scale + fade + slide)
- [x] Auto-start on boot setting toggle in Settings (UI ready, plugin wired)
- [x] Keyboard shortcuts: Alt+Space (hotkey), Escape (dismiss + stop TTS)
- [x] Close-to-tray: main window X button hides to tray instead of quitting
- [x] Compact BudgetMeter in floating popup footer
- [x] Focus ring styling for accessibility (`:focus-visible`)
- [x] Range input styling (slider thumb)
- [ ] First-close tooltip (pending — needs one-time flag)

### Cross-Platform Testing
- [ ] macOS: test tray, hotkey, Whisper sidecar, Kokoro sidecar
- [x] Windows: tray, hotkey (Alt+Space with Ctrl+Shift+A fallback), close-to-tray
- [ ] Linux: test tray (different DEs handle tray differently), hotkey, sidecars
- [ ] Fix platform-specific mic permission flows
- [ ] Test floating window positioning on multi-monitor setups

### Distribution
- [ ] Tauri build (macOS .dmg, Windows .msi/.exe, Linux .AppImage/.deb)
- [ ] Auto-updater configuration
- [x] README.md:
  - Feature list, quick start, tech stack table
  - Comparison table vs OpenClaw / Siri / Raycast / Alexa
  - Build from source instructions
  - ASCII diagram of voice interaction flow
- [ ] Demo video / hero GIF
- [x] LICENSE (Apache 2.0)

## Phase 9: Channel Integrations (Days 26-30)

- [x] Database schema: `channels` table (id, type, name, config, enabled) + `channel_messages` table (sender, content, response, direction)
- [x] Channel manager (`channels/manager.rs`):
  - CRUD for channels in SQLite
  - Message recording (incoming/outgoing)
  - Message routing: incoming → agent runtime → response → send back
  - Telegram polling loop with async background task
  - Emits `channel:message` event to frontend on incoming messages
- [x] Telegram Bot API (`channels/telegram.rs`):
  - Token validation via `getMe`
  - Long polling for updates (`getUpdates` with offset tracking)
  - Text message handling + voice message download (STT pending)
  - `sendMessage` with Markdown support
  - Full agent integration: messages processed through LLM with tools + memory
- [x] WhatsApp bridge scaffold (`channels/whatsapp.rs`):
  - State machine: Disconnected → WaitingForQR → Connected
  - Node.js sidecar architecture (whatsapp-web.js)
  - Connect/disconnect lifecycle
  - [ ] Actual sidecar script (needs whatsapp-web.js Node package)
- [x] Tauri commands: `connect_telegram`, `disconnect_channel`, `get_channels`, `get_channel_messages`
- [x] Frontend `ChannelConnect` component:
  - Connected channels list with disconnect button
  - Telegram bot token input + connect button
  - WhatsApp placeholder (coming soon)
  - Real-time incoming message feed via Tauri events
  - Error handling
- [x] Channel settings section in Settings page
- [ ] Tray icon badge on incoming channel message

## Phase 10 (V2): Wake Word — Opt-In

- [x] Wake word detector module (`voice/wakeword.rs`):
  - `WakeWordDetector` with enable/disable/is_running state management
  - Background thread architecture for continuous mic listening
  - Picovoice Porcupine integration point (code structure ready, needs Porcupine library)
  - On detection → calls `toggle_floating` (same as hotkey)
  - `is_available()` check for Porcupine library presence
- [x] Tauri commands: `enable_wake_word`, `disable_wake_word`, `get_wake_word_status`
- [x] Config: `wake_word_enabled` flag (defaults to false, opt-in)
- [x] Settings UI — `WakeWordSection`:
  - Toggle checkbox: "Enable Hey Agent wake word"
  - Privacy notice (amber box): "Your microphone will stay active... Audio is processed 100% locally by Picovoice Porcupine and is never sent to any server."
  - Unavailable notice when Porcupine library not installed
  - Error display
  - Status refresh on toggle
- [ ] Tray icon: small mic indicator when wake word active
- [ ] Bundle Picovoice Porcupine native library per platform

## Implementation Notes

- **The floating popup is your product's identity.** Invest heavily in making it beautiful, fast, and delightful. This 400x500px window IS the product for most interactions.
- **Test the hotkey obsessively.** Alt+Space must work 100% of the time on all platforms. If it fails once, users lose trust.
- **Auto-hide timing is critical.** Too fast (3s) feels rushed. Too slow (15s) feels intrusive. 8s is the sweet spot — test with real users.
- **Voice is never optional.** Every feature: "How does this work by voice from the floating popup?"
- **The tray is your persistence layer.** Users should forget the app is there until they need it.
- Run `pnpm tauri dev` frequently. Small increments, constant testing.
- Commit after every completed task.
- Run `pnpm lint && pnpm typecheck` before each commit.