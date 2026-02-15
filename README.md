# 기차예약 (train-tauri)

Cross-platform desktop application for Korean rail reservation (SRT/KTX) built with Rust + Tauri + TypeScript.

## Prerequisites

- **Node.js** 20+ and npm
- **Rust** stable toolchain
- **Tauri CLI**: `cargo install tauri-cli`

## Quick Start

```bash
# Install dependencies
npm install

# Run frontend dev server (http://localhost:1420)
npm run dev

# Run Tauri desktop app in dev mode
cargo tauri dev

# Run all tests
npm run test                    # Frontend unit tests (Vitest)
cargo test --workspace          # Rust workspace tests
npm run test:e2e                # E2E smoke tests (Playwright)

# Build production artifacts
npm run build                   # Frontend bundle → dist/
cargo tauri build --debug --no-bundle  # Desktop binary (debug, no installer)
```

## Project Structure

```
train-tauri/
├── src/                    # Frontend (TypeScript + Vite)
│   ├── main.ts            # Entry point, flow router
│   ├── pages.ts           # Page renderers (search/train-select/payment/etc.)
│   ├── bridge.ts          # Tauri command wrappers
│   ├── stations.ts        # Provider-aware station lists
│   └── *.test.ts          # Vitest unit tests
├── src-tauri/             # Tauri backend (Rust)
│   ├── src/
│   │   ├── commands.rs    # Tauri command handlers
│   │   └── state.rs       # App state management
│   └── Cargo.toml
├── crates/core/           # Core business logic (Rust)
│   ├── src/
│   │   ├── providers/     # SRT/KTX protocol implementations
│   │   ├── orchestration/ # Reservation flow, retry logic, command bridge
│   │   └── storage/       # Secure settings persistence
│   └── tests/             # Integration tests + fixtures
├── e2e/                   # Playwright E2E tests
└── .github/workflows/     # CI matrix + release automation
```

## Architecture

### Flow Semantics

The UI follows a **macro-oriented** reservation flow:

1. **검색** (Search) → Query trains by route/date/time
2. **열차 선택** (Train Select) → Pick from available trains
3. **예약 시도** (Attempt) → Execute reservation command
4. **실행 결과** (Result) → Show outcome + available actions

Side routes (`settings`, `reservation-detail`) are accessible anytime via navigation.

### Command Bridge

Frontend dispatches all business operations through Tauri commands:

- `search` → Returns train list
- `reserve` → Creates reservation, returns ID + available actions
- `pay` / `cancel` / `refund` → Mutate reservation state

Offline fallback: When Tauri runtime is unavailable (dev/test), commands return deterministic mock data (`SRT-101...`, `RSV-OFFLINE-001`).

### Provider Isolation

SRT and KTX protocols are isolated in `crates/core/src/providers/{srt,ktx}.rs`:

- **SRT**: Direct HTTP API, station codes like `0010` (수서), `0020` (동대구)
- **KTX**: AES-encrypted payloads, NetFunnel queue handling, different station names (`김천구미` vs SRT's `김천(구미)`)

Station lists in `src/stations.ts` mirror provider-specific naming exactly.

## Development

### Running Tests

```bash
# Frontend unit tests (87 tests: stations, validation, autocomplete, flow, settings)
npm run test

# Rust workspace tests (core logic, providers, orchestration)
cargo test --workspace

# E2E smoke test (requires dev server running)
npm run test:e2e

# Install Playwright browsers (first time only)
npm run test:e2e:install
```

### Type Checking

```bash
# TypeScript diagnostics
npx tsc --noEmit
```

### CI/CD

- **CI Matrix** (`.github/workflows/rust-workspace.yml`): Runs on Ubuntu/Windows/macOS, validates Rust checks, frontend tests, E2E smoke (Linux only), and desktop build.
- **Release** (`.github/workflows/python-publish.yml`): Triggered on GitHub releases, builds signed desktop bundles via `tauri-apps/tauri-action`.

## Configuration

- **Window**: 480×720px, resizable, centered (see `src-tauri/tauri.conf.json`)
- **Dev Server**: Port 1420 (Vite)
- **Build Output**: `dist/` (frontend), `src-tauri/target/` (Rust)

## Verification Commands

```bash
# Ensure clean build state
cargo check --workspace
npm run build

# Full test suite
cargo test --workspace && npm run test && npm run test:e2e

# Desktop app smoke check
cargo tauri build --debug --no-bundle
# → Binary at src-tauri/target/debug/train-tauri (or .exe on Windows)
```

## Notes

- **Station Data**: Provider-specific. SRT uses `김천(구미)`, KTX uses `김천구미`. `수서` is SRT-only, `서울` is KTX-only.
- **IME Handling**: Autocomplete respects Korean IME composition events (`compositionstart`/`compositionend`).
- **Secure Storage**: Card/login/telegram settings persist via Tauri secure storage (no plaintext localStorage).
- **Responsive**: UI adapts to narrow viewports (≤480px) with stacked buttons and wrapped datetime inputs.

## License

Private project. No public distribution.
