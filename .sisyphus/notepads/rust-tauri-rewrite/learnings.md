# Learnings

- Source implementation exists at `/home/global/workspaces/lapis42/srtgo`; local workspace `/home/global/workspaces/sharosoo/train` currently contains only `.sisyphus` plan/notepad state.
- Legacy anchors confirmed: SRT core in `srtgo/srt.py`, KTX core in `srtgo/ktx.py`, orchestration/error-retry branches in `srtgo/srtgo.py`.
- No existing Rust/Tauri scaffold was found in source (`Cargo.toml`, `src-tauri`, `crates` absent), so Task 2 must bootstrap from zero.
- Existing CI is Python publish-only at `/home/global/workspaces/lapis42/srtgo/.github/workflows/python-publish.yml` and must be replaced for Rust/Tauri flow.
- Tauri v2 docs constraints collected: capability-scoped permissions only, command/state patterns via `#[tauri::command]` + managed state, webdriver support nuances (macOS limitations).
- Bootstrapped Rust workspace in `/home/global/workspaces/sharosoo/train` with root `Cargo.toml`, `crates/core`, and `src-tauri` crate.
- Added baseline RED->GREEN smoke test workflow in `crates/core/src/lib.rs` by first asserting false and then flipping to true after verification.
- Added minimal CI workflow `.github/workflows/rust-workspace.yml` running `cargo check --workspace` and `cargo test --workspace`.
- Confirmed `cargo test --workspace` and `cargo check --workspace` pass after scaffold stabilization.
- Migration context from legacy repo noted: previous CI at `.../srtgo/.github/workflows/python-publish.yml` remains Python-only and incompatible with new Rust baseline.
- Task 1 probe spike now anchors SRT and KTX separately under `crates/core/src/probes/{srt,ktx}.rs`, avoiding premature provider unification.
- SRT probe viability is treated as success when login payload markers (`MSG` or `userMap`) are observed, matching legacy `srt.py` login response semantics.
- KTX invalid fingerprint/header profile is rejected preflight with `InvalidFingerprintProfile` before transport dispatch, giving a controlled anti-bot-safe failure path.
- Evidence artifacts captured for Task 1 in `.sisyphus/evidence/task-1-srt-probe.txt`, `.sisyphus/evidence/task-1-ktx-failure-probe.txt`, and `.sisyphus/evidence/task-1-probe-results.txt`.
- Task 2 follow-up: restored required baseline smoke test symbol `smoke_fails_first_then_passes` in `crates/core/src/lib.rs` while preserving Task 1 probe tests, and verified with workspace `cargo test --workspace`.

- Task 4 KTX core now ports legacy `ktx.py` AES flow: key fetch from `common.code.do` (`code=app.login.cphd`), AES-CBC with PKCS7 padding, then double-base64 output bound to `idx`.
- KTX result mapping parity is explicit in Rust (`WRG000000`/`P100`/`WRD000061`/`WRT300005` -> NoResults, `P058` -> NeedToLogin, `IRT010110`/`ERR211161` -> SoldOut) with unknown FAIL codes preserved as Korail-style errors.
- NetFunnel semantics are preserved as KTX-only behavior with opcode map (`5101` start, `5002` check, `5004` complete), cache TTL=50s, and clear-on-error state reset.
- Task 6 introduced `core::storage` with a typed schema (`login/card/station/options/telegram`) and adapter abstraction so secure persistence can stay independent from UI and Tauri command bridge layers.
- Legacy key migration is now explicit via field mappings (e.g., `SRT:id/pass/ok`, `card:number/password/birthday/expire/ok`, `telegram:token/chat_id/ok`) that hydrate canonical secure namespaces on first read.
- Sensitive values are log-safe through redacted `Debug` implementations and assertions in `secure_store_card_roundtrip`; evidence confirms masked output only.
- Task 3 SRT core parity now lives in `crates/core/src/providers/srt.rs` with explicit login/search/netfunnel request shaping and strict station-code validation aligned to `srtgo/srt.py` anchors.
- Added SRT parity tests prefixed with `srt_` for login form mapping, search form station/code behavior, netfunnel parameter/flow behavior, and controlled invalid-station error handling.
- Task 3 verification command outputs were captured in `.sisyphus/evidence/task-3-srt-validation.txt` via `cargo test -p core srt_ -- --nocapture` plus targeted `srt_invalid_station` execution.
- Task 5 added a shared orchestration domain in `crates/core/src/orchestration` with explicit reservation lifecycle states (`Unpaid`, `Paid`, `Waiting`, `IssuedTicket`) and action mapping parity (`Pay/Cancel/Refund`) for both SRT and KTX adapters.
- Retry control now uses deterministic backoff via `DeterministicBackoff` and recoverable directives (`Retry`, `Reauthenticate`, `ClearSession`) so transient provider failures can be retried without wall-clock sleeps in tests.

- Task 7 introduced a core-facing command contract in `crates/core/src/orchestration/command_bridge.rs` so `src-tauri` can route search/reserve/pay/cancel/refund through typed core service traits instead of embedding business rules in command handlers.
- `src-tauri/src/state.rs` now keeps app command state (`session`, `search`, `reservation`) behind `Mutex` and updates snapshots after each command path to provide consistent UI-facing progress state.
- Provider login mismatch is normalized explicitly: SRT raw `is_login` and KTX raw `logined` both map into one internal `SessionState.is_logged_in` contract.
- Command contract coverage now includes `command_search_contract`, `command_reserve_flow`, `command_pay_contract`, `command_cancel_contract`, `command_refund_contract`, and typed error serialization checks for stable UI payloads.

- Task 8 bootstrapped a Vite + TypeScript + Vitest frontend at project root (`src/`, `index.html`, `package.json`) with dev server on port 1420 as expected by `src-tauri/tauri.conf.json`.
- Station data is provider-aware: SRT uses `김천(구미)` while KTX uses `김천구미`; `수서` is SRT-only and `서울` is KTX-only. Station lists mirror legacy `srtgo.py` STATIONS dict exactly.
- IME composition safety requires tracking `compositionstart`/`compositionend` events and gating `input` event handlers behind an `isComposing` flag; jsdom dispatches `input` events even during composition, so the guard must be explicit in the handler.
- Station autocomplete list elements need `hidden` class on initialization, not just when renderResults is called with empty results, because the list may not have had `renderResults` called yet during composition.
- Flow routing uses simple hash-based navigation (`#login`, `#search`, `#train-select`, `#payment`, `#confirmation`) which works well for Tauri webview and avoids history API complexity.
- 37 unit tests pass covering: station search (15), validation (11), and station-autocomplete with IME handling (11).
- Evidence screenshots captured: `task-8-ime-search.png` (autocomplete with 김천 query showing 김천(구미)) and `task-8-same-station-error.png` (부산=부산 same-station error without emoji).
- Tauri config updated with window dimensions (480x720), build commands, and frontendDist path.
- Source-backed guidance for backend hierarchy in Rust: SQLx keeps provider implementations as sibling API units (`mysql`, `postgres`, `sqlite`) via conditional feature-gated re-exports, while sharing behavior through the `sqlx_core::database::Database` trait and backend-specific impls.
- Migration-safe compatibility pattern observed: keep old APIs with `#[deprecated]` forwarding methods (example in Tokio runtime metrics methods) rather than hard-removing renamed items.
- Backward compatibility source: Rust API evolution RFC treats public item rename/move/remove as major changes and explicitly recommends `pub use` + deprecation as migration path.
- Namespace consistency: official docs reinforce that modules are first-class namespace members and must avoid same-name collisions in same namespace; naming guideline prefers `snake_case` module names.

- Task namespace symmetry refactor: exposing KTX through `core::providers::ktx` can be done additively by introducing `providers::ktx` and switching internal imports, while keeping old `core::ktx` usable via a compatibility re-export module.

- Task 8 re-verification: all 37 tests pass (15 station search, 11 validation, 11 station-autocomplete with IME handling).
- No code changes required for this verification pass — all acceptance criteria were already met from prior implementation.
- Evidence screenshots refreshed at 2026-02-14: `task-8-ime-search.png` shows 김천 query yielding 김천(구미) dropdown for SRT; `task-8-same-station-error.png` shows 부산=부산 same-station error message without emoji.
- TypeScript type checking (`tsc --noEmit`) passes clean with zero diagnostics.
- Playwright QA confirmed: search page loads at `#search` hash route, autocomplete populates on text input, validation error box appears on same-station submit, no emoji in any UI-facing string.

- Task 9: Settings and reservation-detail are "side routes" outside the linear 5-step flow; they use the same hash-based router but are excluded from the step indicator via a dimmed CSS class.
- Settings page uses tabbed layout (login/card/telegram/stations/options) backed by `SettingsTab` discriminator state; each tab renders its own panel via `renderSettingsPanel`.
- All settings persistence (card, login, telegram, station presets, reservation options) dispatches through bridge.ts `invoke*` wrappers that call `getTauriInvoke()`; no plaintext local storage for sensitive card data.
- Reservation detail page renders available actions (`pay`/`cancel`/`refund`) dynamically from `ReservationDetail.availableActions`; action buttons dispatch through `invokePay`, `invokeCancel`, `invokeRefund` bridge commands.
- Post-action state refresh: after a bridge command resolves, `handleReservationAction` updates `state.reservationDetail` with the new available actions and re-derives status via `mapActionsToStatus`, then re-renders the detail page.
- `mapActionsToStatus` derivation: pay-present → unpaid, refund-only → paid, cancel-only(no pay) → waiting, empty → ticket.
- `maskCardNumber` helper masks middle 8 digits of 16-digit card numbers for masked persistence indicator display.
- 71 total tests pass: 37 existing (stations/validation/autocomplete) + 34 new (settings tabs, reservation detail, action dispatch, mapActionsToStatus, maskCardNumber, navigation).
- Evidence: `task-9-card-pay-flow.png` shows reservation detail with 결제하기/예약취소 buttons for unpaid status; `task-9-card-settings.png` shows card settings tab with filled fields.

- Completed naming neutralization for Task 10: replaced application-facing brand/identity tokens from `SRTGO`/`srtgo` to `기차예약`/`train` in source/config metadata and ensured `npm run build` updates `dist/index.html` accordingly; no configured runtime strings remain in modified files.

- Task 10 CI matrix now runs on `ubuntu-latest`, `windows-latest`, `macos-latest` and includes Rust checks/tests, frontend unit tests, frontend build, and Linux Playwright smoke execution.
- Added release workflow at `.github/workflows/python-publish.yml` as desktop release replacement using `tauri-apps/tauri-action` with signing-key env support (`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`).
- Added Playwright E2E scaffold (`playwright.config.ts`, `e2e/smoke.spec.ts`, `npm run test:e2e`) validating macro-style path: login -> search -> train select -> 예약 시도 -> 실행 결과 plus settings/action stub outcomes.
- Macro semantics alignment was achieved with minimal architecture impact by keeping route keys intact (`payment`/`confirmation`) and updating user-facing labels/copy to attempt/result wording (`시도`, `결과`, `예약 시도`, `실행 결과`).
- Deferred web deployment is now explicit in `WEB-DEPLOYMENT-DEFERRED.md` with follow-up backlog only and no implementation work.
- Task 10 command evidence captured in `.sisyphus/evidence/task-10-ci-smoke.txt`, including first-run E2E failure root cause (`127.0.0.1` vs `localhost`) and config fix.

- Task 10 acceptance gap fix: `src/pages.ts` now wires actual bridge command path for both search (`invokeSearch`) and reserve attempt (`invokeReserve`) while keeping hash routes unchanged (`payment`/`confirmation`).
- Command-path mapping is minimal: search maps `payload.trains` into `state.trains`; reserve maps `payload.reservationId` and `payload.availableActions` into `state.reservationId`/`state.reservationDetail` with status derived via existing `mapActionsToStatus`.
- Offline mode remains explicit and deterministic for local QA: search falls back to provider-prefixed train list (`SRT-101` ...), reserve falls back to `RSV-OFFLINE-001` with `pay/cancel` actions.
- Added command wiring tests in `src/macro-flow.test.ts` that mock `__TAURI_INTERNALS__.invoke` and verify command names/args plus offline fallback behavior.
- Verification rerun after gap fix is green: `npm run test` (77 tests), `npm run test:e2e` (1 smoke), `npm run build` all pass.

- Task 10 now has a confirmed positive local Rust/Tauri check: after installing package `tauri-cli` (exposing `cargo-tauri`), `cargo tauri build --debug --no-bundle` succeeds and writes artifacts under `src-tauri/target/debug`.

- Search/reserve offline fallback is now explicitly scoped to typed `UiCommandError.code === "bridge.unavailable"`; all other command failures surface visible UI errors and keep the user on the current page.
- Macro flow tests now cover both paths: deterministic offline fallback (`SRT-101...`, `RSV-OFFLINE-001`) and non-bridge failure behavior (error shown, no forward navigation).

- Reservation command payload contract now owns reservation status explicitly (`unpaid|paid|waiting|ticket`) in both Rust (`ReservationStatusView`) and TypeScript (`ReservationCommandPayload.status`) to keep backend snapshot status canonical.
- Frontend command result handling now consumes `envelope.payload.status` for reserve/pay/cancel/refund paths, while `mapActionsToStatus` remains only as a fallback utility for offline-generated detail state.
- Flow router now has explicit side-route policy in `canNavigateTo`: `settings` and `reservation-detail` are intentionally always reachable while main flow steps keep the existing linear completion guard.
- Added focused router unit tests in `src/flow-router.test.ts` for parseHash fallback, linear core guard, explicit side-route policy, and destroy/unsubscribe behavior.

- Responsive hardening applied to `src/style.css`: app shell now uses explicit `width: 100%; overflow-x: hidden` alongside `max-width: 480px`; `.datetime-row` wraps (date/time at 50% each, passengers full-width) and `.action-buttons` stacks vertically at ≤480px; `.summary-row` and `.train-card__header` flex children use `min-width: 0` + `overflow-wrap: break-word` to prevent long text from forcing horizontal overflow.

- Task 10 revalidation confirms command-path wiring is active in UI handlers: search flow calls `invokeSearch` then maps `payload.trains`; run/attempt flow calls `invokeReserve` then maps reservation ID and actions into result/detail state.
- Command wiring is regression-guarded by `src/macro-flow.test.ts` using mocked `__TAURI_INTERNALS__.invoke` with explicit assertions for command names (`search`, `reserve`) and request argument shapes.
- End-to-end/local verification rerun is green at current head: `npm run test` (87 tests), `npm run test:e2e` (1 smoke), `npm run build` pass without route-key changes or macro-copy regressions.
- Task 11 documentation: Created root README.md with quickstart (npm install/dev/test/build, cargo test/tauri dev/build) and AGENTS.md with architecture guidance (layered design, provider isolation, command bridge contract, flow semantics, verification commands, constraints, testing patterns, common pitfalls).
- Documentation reflects completed Rust/Tauri rewrite with accurate command snippets verified against package.json/tauri.conf.json/workflows; macro-oriented UX intent (search → train-select → attempt → result) and side-route policy (settings/reservation-detail always accessible) are explicit.
- README.md and AGENTS.md use naming-neutral identity (기차예약/train-tauri/com.lapis42.train); legacy srtgo references appear only in historical context where necessary (e.g., legacy key migration notes in AGENTS.md).

- Legacy behavior notes (from `/home/global/workspaces/lapis42/srtgo/srtgo/srtgo.py`): reserve flow sets `now = datetime.now() + timedelta(minutes=10)` then clamps selected time upward when date==today and selected time < baseline (`srtgo.py:452-455`, `srtgo.py:584-586`).
- Legacy macro loop: user selects multiple trains via checkbox, then loop does repeated `search_train(**params)` and tries selected candidates in order until seat/waitlist available and reserve succeeds (`srtgo.py:641-654`, `srtgo.py:698-717`).
- Task 10: Date/time defaults use injectable `now` param for deterministic testing. `getDefaultDate()` and `computeDefaultTime()` exported from pages.ts.
- Multi-select: `selectedTrains[]` added alongside existing `selectedTrain` (winner). Train-select uses checkbox semantics; macro loop sets `selectedTrain` to winning candidate on success.
- Macro loop uses local `macroRunning` flag (closure-scoped, not AppState) for stop control. Bridge-unavailable treated as first-candidate success for offline fallback.
- Tests grew from 87 → 101. New test groups: date/time defaults (7), multi-select candidates (5), macro loop paths (2 new: skip-fail-succeed, all-fail).
- Task 10 chunk 1 refinement: Added timeAutoMode flag (bool on AppState). Starts true, flips false on manual time input change event. Date-change handler only recalculates time when flag is true.
- clampTimeIfToday(date, time, now?) uses string comparison on HH:mm — works because 24h format is lexicographically orderable. Mirrors srtgo.py line 584-586 pattern.
- selectedTrain is now set to last element of selectedTrains[] on every toggle in train-select. When all deselected, set to null. Keeps backward compat with confirmation/detail pages.
- Test count: 87 → 108 (21 net new). All green. Build clean.

## Chunk 2 — Macro Retry Loop (2026-02-15)
- `makeTrain` helper sets `hasWaitingList: !hasSeat` by default — a train with `hasSeat=false` is still reservable via waiting list. Tests for "unreservable" trains must explicitly pass `hasWaitingList: false`.
- Deferred promise pattern works well for testing stop-button behavior: mock search returns a pending promise, click stop while pending, then resolve — loop checks `macroRunning` and exits cleanly.
- `options?: { retryDelayMs?: number }` injection pattern keeps tests fast (0ms delay) while production uses 1000ms.
- Search error (non-bridge) triggers `continue` to retry next cycle rather than breaking the loop — matches srtgo.py behavior of persistent retry.
- Reserve error for a specific candidate logs it as failed and continues to next candidate in same cycle, then retries all candidates in next cycle.
