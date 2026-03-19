# Contributing to AgentLite

Thank you for your interest in contributing! AgentLite is open source under the Apache 2.0 license.

## How to Contribute

1. **Fork** the repository
2. **Create a branch** from `main`: `git checkout -b feature/your-feature`
3. **Make your changes**
4. **Run checks** before committing:
   ```bash
   pnpm typecheck
   pnpm lint
   cd src-tauri && cargo check && cargo test --lib
   ```
5. **Submit a Pull Request** to `main`

## Development Setup

Prerequisites: [Rust](https://rustup.rs/), [Node.js 18+](https://nodejs.org/), [pnpm](https://pnpm.io/)

```bash
git clone https://github.com/YOUR_USERNAME/agentlite.git
cd agentlite
pnpm install
export PATH="$HOME/.cargo/bin:$PATH"
pnpm tauri dev
```

## Guidelines

- **TypeScript:** Strict mode, no `any`, no `@ts-ignore`. Biome for formatting.
- **Rust:** No `unwrap()` in production code. All commands return `Result<T, String>`.
- **UX:** Every feature must pass the "mom test" — if a non-technical user can't use it, it needs rework.
- **Voice-first:** Ask "how does this work by voice from the floating popup?" for every feature.
- **Privacy:** Default to local processing. Cloud APIs are always opt-in.
- **Tests:** Add Rust tests for new backend logic. Keep all 19+ existing tests passing.

## What We're Looking For

- Bug fixes
- Voice pipeline improvements (better STT/TTS integration)
- New tools (email, calendar, file reading)
- UI/UX polish
- Cross-platform fixes (macOS, Linux)
- Translations (Portuguese, Spanish, French, German)
- Accessibility improvements

## Code of Conduct

Be respectful. We're building something for everyone.
