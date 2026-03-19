# Changelog

All notable changes to AgentLite are documented here.

## [0.1.0] - 2026-03-20

### Added

#### Phase 1: Tauri Shell + Tray + Hotkey
- Tauri 2 project with React 19 + TypeScript (strict) + Vite 8 + Tailwind CSS 4
- System tray with right-click menu (Open, Quick Voice, Settings, Quit)
- Two-window model: main window + floating VoiceOrb popup
- Global hotkey (Alt+Space with Ctrl+Shift+A fallback)
- Close-to-tray behavior (X button hides instead of quitting)
- SQLite database with tables: conversations, messages, settings, budget_entries, memory_facts, channels, channel_messages
- Config persistence via TOML (provider, API key, model, persona, hotkey, voice settings, budget, wake word)

#### Phase 2: Voice Pipeline — STT
- `useVoice` hook: Web Speech API with interim/final results, 2s silence auto-send
- Audio level monitoring via AnalyserNode for orb reactivity
- VoiceOrb component with 5 animated states: idle (breathing), listening (pulse), thinking (rotating ring), speaking (wave rings), error (flash)
- Floating orb auto-starts listening on appear, stops on hide
- Voice/keyboard toggle in floating mode
- Whisper.cpp sidecar plumbing (model download, transcription commands)
- Energy-based Voice Activity Detection (VAD) module
- Auto-hide hook with configurable timer (5s/8s/15s/never)

#### Phase 3: Voice Pipeline — TTS
- `useTTS` hook: Web Speech API default, OpenAI/Kokoro/Piper via backend
- Sentence-splitting queue for streaming-like TTS playback
- TTS interruption: user speaking stops playback
- Full voice loop: listen → transcribe → think → speak → resume listening
- TTS settings: engine selector, speed slider (0.5x-2.0x), enable/disable toggle
- Auto-mute TTS when user switches to text input

#### Phase 4: Voice Confirmation + Tools
- Tool framework with 7 MVP tools: calculator, weather, web_search, note_save, note_list, reminder, timer
- Built-in recursive descent math evaluator (no external crate)
- Open-Meteo weather API (free, no key needed)
- DuckDuckGo instant answer API for web search (free, no key)
- Tool call parser (extracts ```tool JSON blocks from LLM responses)
- Voice confirmation protocol: tools with side effects require "yes"/"no"
- ActionCard component for pending action approval (compact + full modes)
- Voice yes/no detection (recognizes "yes/yeah/sure/go ahead" and "no/nope/cancel")

#### Phase 5: Onboarding Wizard
- 4-step wizard: Voice Test → AI Provider → Budget → Activation Tutorial
- Voice test with live transcription feedback
- Provider selection (Anthropic/OpenAI/Ollama) with API key validation
- Budget presets ($5/$15/$50/week) + custom slider ($1-$100)
- Persona picker (Professional/Friendly/Minimal)
- Progress dots indicator
- `onboarding_complete` flag — skips wizard on subsequent launches

#### Phase 6: Budget System
- Token estimation and per-model cost calculation (Anthropic/OpenAI pricing, Ollama free)
- SQLite budget recording per LLM call
- Weekly spend tracking (resets Monday 00:00 UTC)
- 5-level budget limiter: Ok → 50% → 75% → 90% → Exceeded (blocked)
- Voice-friendly warning messages appended to responses
- BudgetMeter component (full + compact modes, color-coded progress bar)
- Dashboard page: live budget meter, cost-by-model breakdown, recent activity feed

#### Phase 7: Memory System
- Heuristic fact extraction from conversations (name, location, job, likes, birthday, explicit "remember" commands)
- SQLite persistence for memory facts
- Facts injected into LLM system prompt
- Settings UI: add/view/delete facts manually, "Forget everything" action

#### Phase 8: Platform Polish
- Glassmorphism floating window (blur, saturate, inner shadow)
- Window appear animation (scale + fade + slide)
- Dark/light mode CSS (system `prefers-color-scheme`)
- Focus ring styling for accessibility
- Range input (slider) styling
- Close-to-tray with window close interception
- Compact BudgetMeter in floating popup footer
- Auto-start toggle wired to tauri-plugin-autostart
- Apache 2.0 LICENSE file
- README with features, comparison table, build instructions

#### Phase 9: Channel Integrations
- Telegram Bot API client: token validation, long polling, text/voice messages, Markdown replies
- Channel manager: SQLite CRUD, message routing through agent, event emission
- WhatsApp bridge scaffold (Node.js sidecar architecture)
- ChannelConnect component: connect/disconnect Telegram, real-time message feed
- Channel settings section in Settings page

#### Phase 10: Wake Word (V2)
- WakeWordDetector module with Picovoice Porcupine integration point
- Background thread architecture for continuous mic listening
- Settings UI: opt-in toggle with explicit privacy notice
- Tauri commands: enable/disable/status

### Infrastructure
- 19 Rust unit tests (VAD: 3, TTS: 3, Tools: 5, Budget: 3, Memory: 5)
- Biome linting (0 errors)
- TypeScript strict mode (0 errors)
- Cargo check (0 warnings)
- LLM provider auto-model resolution (prevents cross-provider model errors)
