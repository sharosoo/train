# AGENTS.md — Engineering Guidance

This document captures architectural decisions, flow semantics, verification commands, and constraints for AI agents and human developers working on this codebase.

## Architecture Overview

### Layered Design

```
┌─────────────────────────────────────┐
│  Frontend (TypeScript + Vite)      │  ← UI flow, validation, bridge calls
├─────────────────────────────────────┤
│  Tauri Commands (src-tauri)        │  ← Thin transport layer, state snapshots
├─────────────────────────────────────┤
│  Core Orchestration (crates/core)  │  ← Business logic, retry, command bridge
├─────────────────────────────────────┤
│  Providers (SRT/KTX)                │  ← Protocol-specific HTTP/encryption
└─────────────────────────────────────┘
```

**Key Principle**: Business logic lives in `crates/core`. Tauri commands are transport-only wrappers. Frontend does not duplicate backend validation.

### Provider Isolation

SRT and KTX are **sibling providers** under `crates/core/src/providers/{srt,ktx}.rs`:

- **SRT**: Direct HTTP API, station codes (`0010` = 수서), `is_login` auth flag
- **KTX**: AES-CBC encrypted payloads, NetFunnel queue, different station names (`김천구미`), `logined` auth flag

**Decision**: Keep protocols isolated. No shared probe/transport abstractions. Session normalization happens in `orchestration/command_bridge.rs` via `normalize_login_state()`.

### Reservation State Machine

Reservation lifecycle is provider-agnostic:

```
Unpaid → [pay] → Paid
  ↓                ↓
[cancel]        [refund]
  ↓                ↓
Cancelled      Refunded

Waiting → [cancel] → Cancelled
  ↓
[auto-issue]
  ↓
IssuedTicket → [refund] → Refunded
```

**Available Actions** (`pay`, `cancel`, `refund`) are returned by backend in `ReservationCommandPayload.availableActions`. Frontend derives status from `payload.status` (canonical source).

### Command Bridge Contract

All frontend operations dispatch through Tauri commands:

| Command    | Input                          | Output                                      |
|------------|--------------------------------|---------------------------------------------|
| `search`   | provider, route, date, time    | `{ trains: TrainPayload[] }`                |
| `reserve`  | trainId, passengers, options   | `{ reservationId, status, availableActions }` |
| `pay`      | reservationId, cardSettings    | `{ status, availableActions }`              |
| `cancel`   | reservationId                  | `{ status, availableActions }`              |
| `refund`   | reservationId                  | `{ status, availableActions }`              |

**Offline Fallback**: When Tauri runtime is unavailable (dev/test), commands throw `UiCommandError { code: "bridge.unavailable" }`. Frontend falls back to deterministic mock data:

- Search → `SRT-101`, `SRT-102`, `SRT-103` trains
- Reserve → `RSV-OFFLINE-001` with `["pay", "cancel"]` actions

**Error Handling**: Non-bridge errors (validation, provider failures) surface as visible UI errors. User stays on current page. Only `bridge.unavailable` triggers offline fallback.

## Flow Semantics

### Macro-Oriented UX

The UI is **macro-style**, not transactional:

1. **검색** (Search) → Query trains
2. **열차 선택** (Train Select) → Pick train
3. **예약 시도** (Attempt) → Execute reservation
4. **실행 결과** (Result) → Show outcome

Route keys remain `payment`/`confirmation` internally, but user-facing labels are `시도`/`결과`.

### Side Routes

`settings` and `reservation-detail` are **always accessible** (no linear flow guard). Main flow steps (`search` → `train-select` → `payment` → `confirmation`) require prior step completion.

**Router Policy** (`src/flow-router.ts`):

```typescript
function canNavigateTo(target: FlowStep, current: FlowStep, state: AppState): boolean {
  if (target === "settings" || target === "reservation-detail") return true; // Side routes
  // ... linear flow guards for main steps
}
```

### Station Validation

**Same-station blocking** happens **client-side** in `validateSearchForm()` before any command bridge call. Error message: `"출발역과 도착역이 같습니다"` (no emoji).

## Verification Commands

### Pre-Commit Checks

```bash
# Rust workspace
cargo check --workspace
cargo test --workspace

# Frontend
npm run test          # 87 unit tests (Vitest)
npx tsc --noEmit      # TypeScript diagnostics
npm run build         # Vite production build

# E2E (requires dev server)
npm run test:e2e      # Playwright smoke test
```

### Desktop Build Verification

```bash
# Debug build, no installer bundle
cargo tauri build --debug --no-bundle

# Artifact location:
# - Linux/macOS: src-tauri/target/debug/train-tauri
# - Windows: src-tauri/target/debug/train-tauri.exe
```

### CI Matrix

`.github/workflows/rust-workspace.yml` runs on **Ubuntu/Windows/macOS**:

1. `cargo check --workspace`
2. `cargo test --workspace`
3. `npm run test`
4. `npm run test:e2e` (Linux only)
5. `npm run build`
6. `cargo build -p src-tauri`

## Constraints

### Naming Neutrality

**Forbidden**: Legacy `SRTGO`/`srtgo` branding in user-facing strings.

**Allowed**: Historical context in comments/docs if absolutely necessary.

**Current Identity**: `기차예약` (UI), `train-tauri` (package/binary), `com.lapis42.train` (bundle ID).

### Station Data Integrity

Station lists in `src/stations.ts` **must mirror provider-specific naming exactly**:

- SRT: `김천(구미)`, `수서` (SRT-only)
- KTX: `김천구미`, `서울` (KTX-only)

**Do not normalize** station names across providers. Frontend autocomplete is provider-aware.

### IME Composition Safety

Korean IME requires explicit composition tracking:

```typescript
let isComposing = false;
input.addEventListener("compositionstart", () => { isComposing = true; });
input.addEventListener("compositionend", () => { isComposing = false; });
input.addEventListener("input", () => {
  if (isComposing) return; // Guard against premature input events
  // ... handle input
});
```

**Reason**: jsdom (and some browsers) dispatch `input` events during composition. Guard prevents autocomplete flicker.

### Secure Storage

Card/login/telegram settings **must persist via Tauri secure storage** (`invokeSaveCard`, `invokeSaveLogin`, etc.). **Never use plaintext localStorage** for sensitive data.

**Redacted Debug**: DTOs like `CardSettings`, `LoginCredentials` use redacted `Debug` output to prevent accidental logging of secrets.

### Retry Determinism

Retry orchestration in `crates/core/src/orchestration/retry.rs` uses **deterministic backoff** with injectable clock/sleeper abstractions. Tests must not rely on wall-clock sleeps.

**Pattern**:

```rust
pub trait Sleeper {
    fn sleep(&self, duration: Duration);
}

// Test impl: no-op or counter-based
// Prod impl: tokio::time::sleep
```

## Testing Patterns

### Frontend Unit Tests

- **Station Search** (15 tests): Provider-aware filtering, case-insensitive matching
- **Validation** (11 tests): Same-station, empty fields, date/time bounds
- **Autocomplete** (11 tests): IME composition, keyboard navigation, ARIA roles
- **Flow Router** (tests): Linear guards, side-route policy, hash parsing
- **Macro Flow** (tests): Command wiring, offline fallback, error handling
- **Settings Actions** (tests): Tab switching, save/load dispatch, action buttons

**Run**: `npm run test` (87 tests total)

### Rust Core Tests

- **Providers**: SRT/KTX login, search, netfunnel, encryption golden fixtures
- **Orchestration**: Retry backoff, reservation state machine, command bridge contracts
- **Storage**: Secure persistence, legacy migration, redacted debug output

**Run**: `cargo test --workspace`

### E2E Smoke

`e2e/smoke.spec.ts` validates macro flow:

1. Navigate to `#search`
2. Fill search form → submit
3. Select train → navigate to `#payment`
4. Click `예약 시도` → navigate to `#confirmation`
5. Verify `실행 결과` heading

**Run**: `npm run test:e2e` (requires `npm run dev` running on port 1420)

## Common Pitfalls

### 1. Modifying Plan Files

**NEVER** edit `.sisyphus/plans/*.md`. Plan files are **read-only**. Only the orchestrator manages plan state.

### 2. Forgetting Offline Fallback

When adding new commands, ensure frontend handles `bridge.unavailable` gracefully. Mock data must be deterministic for tests.

### 3. Breaking Station Name Parity

Station lists must match provider APIs exactly. Changing `김천(구미)` → `김천구미` in SRT list will break search.

### 4. Skipping TypeScript Diagnostics

`npm run build` may pass even with type errors if `tsconfig.json` is lenient. Always run `npx tsc --noEmit` before committing.

### 5. Hardcoding Sleeps in Tests

Use deterministic backoff abstractions. Real sleeps make tests flaky and slow.

## Notepad Discipline

After completing work, **append** findings to notepad files (never overwrite):

- `.sisyphus/notepads/rust-tauri-rewrite/learnings.md` → Patterns, conventions, successful approaches
- `.sisyphus/notepads/rust-tauri-rewrite/issues.md` → Problems, blockers, gotchas
- `.sisyphus/notepads/rust-tauri-rewrite/decisions.md` → Architectural choices, rationales

**Use bash append**:

```bash
echo "- New learning entry" >> .sisyphus/notepads/rust-tauri-rewrite/learnings.md
```

## Release Workflow

`.github/workflows/python-publish.yml` (misnamed, actually desktop release):

- Triggered on GitHub release publish or manual dispatch
- Builds signed bundles via `tauri-apps/tauri-action`
- Requires secrets: `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`
- Uploads artifacts to release

**Manual Trigger**:

```bash
gh workflow run "Desktop Release"
```

## Future Considerations

### Web Deployment

Deferred. See `WEB-DEPLOYMENT-DEFERRED.md` for backlog. Current focus is desktop-only.

### Provider Expansion

If adding new providers (e.g., ITX), follow sibling hierarchy:

```
crates/core/src/providers/
├── srt.rs
├── ktx.rs
└── itx.rs  ← New provider
```

Keep protocols isolated. Share abstractions only after concrete shape is stable.

### Migration Strategy

For public API changes:

1. Add new API
2. Deprecate old API with `#[deprecated]` + forwarding wrapper
3. Update internal usage
4. Remove in next major version

**Never** hard-remove public items in minor releases.

## Contact

For questions or clarifications, refer to notepad files or consult the orchestrator.
