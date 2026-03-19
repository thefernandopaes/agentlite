# AgentLite — Product Requirements Document

## 1. Vision

AgentLite is the personal AI agent for everyone — not just developers. A desktop app that lives in your system tray, always one keystroke away. Press Alt+Space, a floating orb appears, you speak, get an answer, and it vanishes. For longer tasks, open the full window. Voice is the primary interface. The screen is the visual companion.

**One-liner:** Press Alt+Space. Speak. Done. Your AI agent is always there.

**Positioning:** "If OpenClaw is Linux, AgentLite is the Mac."

## 2. Problem Statement

The AI agent revolution has a massive accessibility gap:

- **OpenClaw requires** Node.js 22+, Docker, CLI knowledge, API key configuration, and 30-60 minutes of setup. Its own maintainer warned it's "too dangerous for people who can't run a command line."
- **90%+ of people** can't use a terminal. The agent economy is locked behind a developer wall.
- **No voice-first agent** exists as a desktop app. Siri/Alexa are cloud-locked, privacy-invasive (always listening), and limited. OpenClaw supports voice as an afterthought through messaging apps.
- **Cost surprises** plague users: power users spend $100-3,600/month on API calls with zero visibility or control.
- **Security is an afterthought:** agents get broad system access without users understanding what they're granting.

**The opportunity:** Steinberger (OpenClaw creator) said his next mission at OpenAI is "to build an agent that even my mum can use." If we ship this as open source before OpenAI ships it as a product, we define the category.

## 3. Target Users

### Primary: "Digital Native Non-Developer"
- Uses smartphone/laptop daily but has never opened a terminal
- Age 25-55, comfortable with apps like WhatsApp, Spotify, Notion
- Wants AI to help with: scheduling, email management, research, reminders, shopping
- Persona: **"Maria, 42, marketing manager."** Uses ChatGPT occasionally but wishes it could actually DO things for her, not just talk. She would love a personal assistant she can summon with a keystroke.

### Secondary: "Busy Professional"
- Knows what AI can do but doesn't have time to configure OpenClaw
- Wants setup in 5 minutes, not 5 hours
- Needs voice interaction while multitasking (cooking, driving, working)
- Persona: **"Carlos, 35, freelance designer."** Tried OpenClaw, gave up after 2 hours of Docker errors. Wants something that "just works" — press a key, ask a question, get back to work.

### Tertiary: "Privacy-Conscious User"
- Doesn't trust cloud-only assistants (Siri, Alexa, Google)
- Wants local processing for voice and data
- Refuses always-listening devices
- Persona: **"Ana, 50, lawyer."** Won't use Alexa because "it's always listening." Wants an agent that runs on her machine, under her control, activated only when SHE decides.

## 4. Activation Model

### V1: Global Hotkey + System Tray (Spotlight-style)

The app runs silently in the system tray after first setup. The user never "opens" it in the traditional sense — they summon it.

```
IDLE STATE:
┌─────────────────────────────────────────┐
│  System Tray: [🔵 AgentLite icon]       │
│  Agent is sleeping. Waiting for hotkey.  │
│  Zero CPU usage. Zero mic access.        │
└─────────────────────────────────────────┘

USER PRESSES Alt+Space:
┌─────────────────────────────────────────┐
│                                         │
│         ╭──────────╮                    │
│         │          │ ← Floating popup   │
│         │ VoiceOrb │    appears near     │
│         │          │    cursor, already  │
│         ╰──────────╯    listening        │
│                                         │
│    "Listening..."                        │
│                                         │
└─────────────────────────────────────────┘

USER SPEAKS: "What's the weather in Naples?"
┌─────────────────────────────────────────┐
│         ╭──────────╮                    │
│         │ VoiceOrb │ ← Thinking...      │
│         ╰──────────╯                    │
│                                         │
│  "What's the weather in Naples?"         │
│                                         │
│  ┌───────────────────────────────────┐  │
│  │ 🌤 Naples: 22°C, partly cloudy   │  │
│  │ Humidity: 65% | Wind: 12 km/h    │  │
│  └───────────────────────────────────┘  │
│                                         │
└─────────────────────────────────────────┘

Agent speaks the answer via TTS.
After 8 seconds of silence → popup fades away.
Back to idle. Zero mic access.
```

**Key behaviors:**
- **Hotkey default:** Alt+Space (configurable in settings)
- **Popup position:** Appears center-screen or near cursor (configurable)
- **Popup size:** ~400x500px, borderless, rounded corners, semi-transparent background, always-on-top
- **Auto-listen:** Microphone activates ONLY when popup appears, deactivates when it hides
- **Auto-hide:** Popup hides after 8 seconds of inactivity (no speech, no pending actions)
- **Stay open:** User says "stay open" or clicks expand icon → transitions to full window
- **Escape key:** Instantly hides popup
- **Second press:** Alt+Space again while popup is visible → hides it
- **Tray icon states:**
  - 🔵 Default: agent idle, ready
  - 🟢 Pulsing: agent listening/active
  - 🟡 Amber: budget warning (>75% used)
  - 🔴 Red dot: action pending confirmation
- **Tray right-click menu:** "Open Full Window", "Quick Voice (Alt+Space)", "Settings", "Pause Agent", "Quit"
- **Tray left-click:** Opens full main window

### V2 (Future): Wake Word — Opt-In Only

NOT in V1. Added later as explicit opt-in:
- User goes to Settings → Voice → enables "Hey Agent" wake word
- Clear privacy notice: "Your microphone will stay active to listen for the wake word. Audio is processed locally and never sent to any server."
- Uses Picovoice Porcupine (processes wake word 100% locally)
- Only AFTER wake word detected does actual recording + STT begin
- Visual indicator in tray: small microphone icon when wake word active
- Can be disabled at any time

## 5. Core Voice UX Flows

Voice is the PRIMARY interface. Text is the fallback. Every flow below must work entirely by voice.

### Flow 1: Quick Question (Floating Mode)
```
[User presses Alt+Space while working on a document]

VoiceOrb: [Appears floating, instantly starts listening]

User (STT):  "How many kilometers is a marathon?"

Agent (TTS): "A marathon is 42.195 kilometers, or about 26.2 miles."

[Answer card appears below orb. After 8s silence → popup fades]
[Total interaction: ~5 seconds. User never left their document.]
```

### Flow 2: Action With Confirmation (Floating Mode)
```
[User presses Alt+Space]

User (STT):  "Remind me to call the dentist tomorrow at 3pm."

Agent (TTS): "I'll set a reminder to call the dentist tomorrow at 3 PM.
              Should I go ahead?"

[UI shows: Reminder card with details + "Say yes or no"]

User (STT):  "Yes."

Agent (TTS): "Done! I'll remind you tomorrow at 3 PM."

[✓ card appears. Popup stays 3s to show confirmation → fades]
```

### Flow 3: Extended Conversation (Floating → Full Window)
```
[User presses Alt+Space]

User (STT):  "Help me plan my anniversary dinner in Naples."

Agent (TTS): "I'd love to help! This might take a few turns.
              Let me open the full window so we can chat properly."

[Floating popup smoothly expands into full main window]
[Conversation continues in full chat interface with history]

Agent (TTS): "What kind of cuisine does your partner prefer?
              And what's your budget range?"

User (STT):  "She loves seafood. Budget around 100 euros for two."

[Agent searches, shows restaurant cards, conversation continues...]
```

### Flow 4: Text Fallback (Floating Mode)
```
[User presses Alt+Space while in a quiet meeting]

VoiceOrb: [Appears floating, starts listening]

[User clicks the small keyboard icon at bottom of popup
 instead of speaking]

[Text input field appears. User types: "What time is my next meeting?"]

Agent responds with text only (TTS muted when text input used).
Shows answer card → fades after 8s.
```

### Flow 5: Budget Warning (Voice)
```
[User presses Alt+Space]

User (STT):  "Research the best restaurants in Naples for my
              anniversary dinner."

Agent (TTS): "I'd love to help! Just a heads up — you've used about
              70% of your weekly budget. This research might use the
              remaining 30%. Want me to go ahead, or should I do a
              quick search instead?"

User (STT):  "Do the quick search."

Agent (TTS): "Smart choice! Here are three highly rated restaurants..."
```

### Flow 6: Error Handling (Voice)
```
[User presses Alt+Space]

User (STT):  "Check my calendar for tomorrow."

Agent (TTS): "I haven't connected to your calendar yet. Would you like
              to set that up? I'll open the settings for you."

User (STT):  "Sure."

[Floating popup expands to full window → Settings → Calendar page]
```

## 6. Onboarding Wizard (4 Steps, ~3 Minutes)

Runs ONCE on first launch. After completion, app minimizes to tray.

### Step 1: Welcome + Voice Test (30 seconds)
- App opens full window with animated VoiceOrb
- Agent speaks: "Welcome to AgentLite! Let's make sure we can hear each other. Say something!"
- User speaks → shows transcription → Agent confirms: "I can hear you!"
- If microphone not available: show clear permission dialog
- If STT fails: offer text-only mode as fallback

### Step 2: Connect AI Brain (60 seconds)
- Three cards: "Anthropic (Claude)", "OpenAI (GPT)", "Local (Free, Ollama)"
- Agent speaks: "I need an AI brain to think with. The most popular choice is Claude."
- User selects provider → pastes API key
- Agent validates key → "Connected! I'm ready to think."

### Step 3: Set Budget (30 seconds)
- Slider with presets: "Light ($5/week)", "Regular ($15/week)", "Power ($50/week)"
- Agent speaks: "How much would you like to spend per week? I'll never go over."
- User selects or speaks amount

### Step 4: Activation + Personality (30 seconds)
- Show the global hotkey: "Press Alt+Space anytime to summon me!"
- User practices: presses Alt+Space → floating orb appears → "It works!"
- Quick persona pick: Professional / Friendly / Minimal
- Agent speaks in chosen persona: "I'll be in your system tray. Call me anytime!"
- **App minimizes to tray.** Onboarding complete.

## 7. Functional Requirements

### 7.1 Window Management

#### System Tray
- App starts minimized to system tray on boot (configurable)
- Tray icon with state-based appearance (idle/active/warning)
- Right-click context menu with quick actions
- Left-click opens full main window

#### Global Hotkey
- Default: Alt+Space (configurable in settings)
- Registered via `tauri-plugin-global-shortcut`
- Works even when app has no focus (system-wide)
- Toggle behavior: press to show, press again to hide
- Conflict detection: if Alt+Space is taken, suggest alternatives (Ctrl+Shift+A, etc.)

#### Floating VoiceOrb Window
- Tauri secondary window: borderless, transparent, always-on-top, no taskbar entry
- Size: ~400x500px (adapts to content)
- Position: center-screen or near cursor (configurable)
- Content: VoiceOrb + live transcription + action cards
- Small text input toggle at bottom (keyboard icon)
- Expand button to transition to full window
- Auto-hide after 8s inactivity (configurable: 5s/8s/15s/never)

#### Main Window
- Full app window: chat history, settings, dashboard, budget
- Opens from: tray click, tray menu, floating expand button, "stay open" voice command
- Can be closed (returns to tray) — does NOT quit app
- Window close button = minimize to tray (with tooltip on first close)

### 7.2 Voice Pipeline

#### Speech-to-Text (STT)
- **Local (default):** Whisper.cpp via Tauri sidecar
  - Model: whisper-large-v3-turbo (fast, multilingual)
  - Streaming: transcribe as user speaks
  - Language auto-detection
  - Fallback to whisper-base if hardware limited
- **Browser fallback:** Web Speech API
- **Cloud option:** OpenAI Whisper API
- **Voice Activity Detection (VAD):**
  - Silero VAD or energy-based detection
  - Starts on voice, stops on 2s silence
  - Microphone ONLY active when floating window visible or full window focused
  - NEVER listens when app is in tray (V1 — no wake word)

#### Text-to-Speech (TTS)
- **Local (default):** Kokoro TTS (82M params, Apache 2.0)
  - Multiple voice options (at least 2 male, 2 female)
  - Streaming: start speaking before full text generated
  - Fallback to Piper TTS
- **Cloud option:** OpenAI TTS / ElevenLabs
- **Behavior:**
  - Speaks every response by default (configurable)
  - Can be interrupted by user speaking
  - Speed: 0.8x to 1.5x adjustable
  - Muted automatically when text input used instead of voice

### 7.3 Agent Runtime

#### LLM Integration
- Provider abstraction: same interface for Claude, GPT, Gemini, Ollama
- System prompt: persona + tools + memory + conversation history
- Streaming responses
- Automatic model fallback
- Tool use / function calling

#### Available Tools (MVP)
- **web_search:** Search the web and summarize results
- **reminder:** Set time-based reminders (local notifications)
- **note:** Save/retrieve notes (stored in SQLite)
- **calculator:** Math operations
- **timer:** Set countdown timers
- **weather:** Get weather (via free API)

#### Tools (Phase 2)
- **email:** Send/read emails (Gmail/Outlook)
- **calendar:** Read/create calendar events
- **file_read:** Read user-selected files
- **browser:** Open URLs in default browser

#### Tools (Phase 3)
- **whatsapp:** Send/receive messages
- **telegram:** Send/receive messages
- **smart_home:** IoT devices

#### Voice Confirmation Protocol
Every tool with side effects MUST:
1. Describe action (voice + UI card)
2. Wait for voice confirmation ("yes"/"no") OR button click
3. Only execute on confirmation
4. Show result (voice + UI card)
5. Offer undo if possible

Read-only tools (search, calculator, weather) execute immediately.

### 7.4 Budget System

- Track every LLM API call: tokens, cost
- Real-time budget display in tray icon color + UI gauge
- Configurable period: daily, weekly, monthly
- Warnings at 50%, 75%, 90% — agent speaks warning
- Hard limit at 100%
- Smart routing suggestions when approaching limit
- Budget history graph in Dashboard

### 7.5 Memory System

- **Short-term:** Conversation history (token-windowed)
- **Long-term:** User facts in SQLite
- Facts persist across conversations
- User can view/edit/delete in Settings
- Everything stays on user's machine

### 7.6 Settings UI (in Main Window)

- **Activation:** Hotkey configuration, auto-start on boot, popup position, auto-hide timer
- **Voice:** STT engine, TTS voice, speed, volume
- **AI:** Provider, API key, model preference
- **Budget:** Amount, period, thresholds
- **Personality:** Persona, custom instructions
- **Privacy:** Data location, export, delete all
- **Channels:** WhatsApp/Telegram (Phase 3)
- **Appearance:** Light/dark theme, language
- **Future (V2):** Wake word toggle with privacy notice

## 8. UI Design

### Floating VoiceOrb Popup (Primary Interaction Surface)
```
╭─────────────────────────────────╮
│                                 │
│         ╭──────────╮            │
│         │          │            │
│         │ VoiceOrb │            │
│         │          │            │
│         ╰──────────╯            │
│                                 │
│  "Remind me to call dentist"    │  ← Live transcription
│                                 │
│  ┌─────────────────────────┐    │
│  │ 📞 Set reminder?        │    │  ← Action card (if needed)
│  │ Call dentist — Tmrw 3PM │    │
│  │ Say "yes" or "no"       │    │
│  └─────────────────────────┘    │
│                                 │
│  [⌨]              [⤢ expand]   │  ← Text toggle + expand
╰─────────────────────────────────╯
```

### Main Window (Full App)
```
┌─────────────────────────────────────────┐
│  AgentLite            [⚙] [—] [□] [✕]  │
├─────────┬───────────────────────────────┤
│         │                               │
│  💬 Chat│     ╭──────────╮              │
│         │     │ VoiceOrb │              │
│  📊 Dash│     ╰──────────╯              │
│         │                               │
│  ⚙ Sett│  "What's the weather?"        │
│         │                               │
│         │  ┌─────────────────────────┐  │
│         │  │ 🌤 Naples: 22°C        │  │
│         │  │ Partly cloudy           │  │
│         │  └─────────────────────────┘  │
│         │                               │
│         │  [🎤 |||]  [$4/$15 weekly]    │
│         │  [Type a message...       ]   │
└─────────┴───────────────────────────────┘
```

### VoiceOrb States
- **Idle:** Subtle breathing animation, soft glow
- **Listening:** Pulses with audio amplitude, brighter glow
- **Thinking:** Rotating/morphing animation
- **Speaking:** Waves emanating outward, synced to TTS
- **Error:** Brief red flash → return to idle
- **Budget warning:** Amber glow

## 9. Non-Functional Requirements

- **App size:** <50MB installer. Whisper/Kokoro models downloaded on first use.
- **Startup time:** <2 seconds to tray. <500ms from hotkey to listening.
- **Voice latency:** STT start <500ms, TTS first word <1s
- **Memory:** <50MB in tray (idle), <300MB during conversation
- **Platforms:** macOS (Apple Silicon + Intel), Windows 10/11, Linux (AppImage + .deb)
- **Accessibility:** Screen reader compatible, keyboard navigation, high contrast
- **Languages:** English (MVP), Portuguese, Spanish, French, German (Phase 2)
- **Auto-update:** Tauri's built-in updater

## 10. Privacy & Security

- **Local-first:** All data on user's machine
- **No always-listening:** Microphone ONLY active when popup visible (V1)
- **No telemetry** by default
- **API keys** in OS keychain
- **Voice data** never stored after transcription
- **Conversation export** as JSON
- **One-click delete all** in Settings
- **Action sandbox:** restricted context, no root access
- **Voice confirmation** for all side-effect actions

## 11. Success Metrics

- **Week 1-3:** Tauri app with tray + hotkey + floating orb + basic voice chat
- **Week 4-5:** Onboarding wizard, tools with voice confirmation, budget system
- **Week 6:** All MVP tools, polished VoiceOrb, cross-platform testing
- **Month 2:** Demo video, README, first GitHub release with binaries
- **Month 3:** 500+ stars, "OpenClaw alternative" mentions
- **Month 6:** 5,000+ stars, V2 with wake word, channel integrations

## 12. Competitive Positioning

| Feature | OpenClaw | AgentLite | Siri/Alexa | Raycast AI |
|---------|----------|-----------|------------|------------|
| Setup time | 30-60 min | 3-5 min | 0 | 2 min |
| Activation | CLI/message | **Hotkey → floating orb** | Voice (always on) | Hotkey |
| Voice-first | ❌ (addon) | ✅ (primary) | ✅ | ❌ (text) |
| Desktop app | ❌ (CLI) | ✅ | ❌ | ✅ (macOS only) |
| Open source | ✅ | ✅ | ❌ | ❌ |
| Local/private | ✅ | ✅ | ❌ | ❌ |
| Budget control | ❌ | ✅ | N/A | ❌ |
| Multi-LLM | ✅ | ✅ | ❌ | ❌ |
| Always listening | N/A | **❌ (by design)** | ✅ | ❌ |
| Cross-platform | ✅ | ✅ | ❌ | ❌ |

## 13. License

Apache 2.0