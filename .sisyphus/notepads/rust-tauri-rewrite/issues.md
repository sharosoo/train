# Issues

- Execution workspace has no app code yet; all implementation tasks require creating a fresh Rust/Tauri project structure in this workspace.
- Legacy behavior references are in a different repository path, so parity work must explicitly use absolute reference paths to avoid drift.
- Encountered transient scaffold issue when enabling a real `tauri` dependency in `src-tauri`: context/build-script setup required more setup and introduced config/toolchain coupling, so `src-tauri` is currently a no-dependency skeleton for pass-through scaffold stability.
- During Task 1 verification, root workspace tests initially could not run because `src-tauri/Cargo.toml` was missing while listed as a workspace member; resolved by adding a minimal manifest/lib target so `cargo test -p core ...` can execute from workspace root.
- Temporary regression from merge left no visible Task 2 baseline smoke symbol; fixed by reintroducing `smoke_fails_first_then_passes` test in `crates/core/src/lib.rs` without changing Task 1 probe coverage.

- Rust-analyzer initially flagged `Sha256::new()` inside test-only code in `crates/core/src/ktx.rs`; switched to `Sha256::default()` to keep diagnostics clean while preserving identical hash behavior.
- During Task 6 verification, `cargo test -p core ...` initially failed because `lib.rs` referenced `pub mod ktx;` without a backing `crates/core/src/ktx.rs`; adding the missing module file restored compilability without changing storage behavior.
- While running Task 3 RED cycle, `lib.rs` already exposed `pub mod storage;` backed by `crates/core/src/storage/mod.rs`; adding a parallel `storage.rs` causes module-path ambiguity (`E0761`) and must be avoided.
- Initial RED test compile failed in Task 5 due an unconstrained generic result type in a retry test; fixed by explicitly typing the expected `Result<(), RetryDirective>`.

- For Task 7 command tests, direct `tauri::State` construction is not practical in unit tests; command behavior is validated through `handle_*` bridge functions while keeping `#[tauri::command]` wrappers thin.

- No blocking issues surfaced in the provider-namespace symmetry change; `cargo check --workspace` and `cargo test --workspace` stayed green after import path migration.

- Task 8 re-verification: no new issues found. All acceptance criteria green without code changes.
- LSP diagnostics unavailable (typescript-language-server not installed); used `npx tsc --noEmit` as fallback for type checking — clean.
- Vite dev server favicon.ico 404 is cosmetic-only (no favicon configured), does not affect functionality.

- Task 9: No blocking issues. All bridge command dispatches are async wrappers; in dev/test mode without Tauri runtime, they throw `bridge.unavailable` — settings save/load buttons trigger this gracefully in the UI with error status messages.
- TypeScript initially flagged unused `ReservationActionView` import in test file; removed to satisfy `noUnusedLocals`.

- Task 10: no blocking issues encountered during `SRTGO` -> `train`/`기차예약` rename, but note `npm run build` is required to refresh `dist/index.html` or stale runtime artifact tests may still show old UI text.

- Task 10 E2E first run failed with `ERR_CONNECTION_REFUSED` because Playwright `baseURL` used `127.0.0.1` while an already running Vite instance was bound to `localhost`/`::1`; fixed by switching `playwright.config.ts` to `http://localhost:1420` and `webServer.command = "npm run dev"`.
- Local `cargo tauri build --debug --no-bundle` is blocked in this environment because `cargo-tauri` CLI is not installed (`error: no such command: tauri`); blocker documented in task evidence.
- `lsp_diagnostics` for TypeScript files remains unavailable because `typescript-language-server` is not installed; used `npx tsc --noEmit` fallback (clean) for diagnostics verification.

- During gap-fix build verification, TypeScript inferred fallback `availableActions` as `string[]` in `renderPaymentPage`; adding explicit `ReservationActionView[]` annotation resolved `TS2345` and restored build pass.

- Resolved Task 10 Rust/Tauri blocker: installed `tauri-cli` so `cargo-tauri` is available, and local `cargo tauri build --debug --no-bundle` now succeeds (artifact path under `src-tauri/target/debug`; no bundle enabled). This supersedes issue entry 28.

- While adding non-bridge error tests, immediate assertions after click caused false negatives due async timing; fixed by waiting for error text visibility with `vi.waitFor` before asserting no-navigation state.

- No new blocking implementation issue in this status-contract alignment task; Rust and frontend changes stayed localized to payload mapping and command-result handling.
- `lsp_diagnostics` for TypeScript files is still unavailable in this environment because `typescript-language-server` is not installed; verification relies on `npm run test` and `npm run build` for TS correctness.
- No blocking issues found for explicit flow-router policy cleanup: `canNavigateTo` now treats side routes deterministically without changing public API or linear flow semantics.

- No new blocker during Task 10 command-wiring revalidation: requested gap (search/reserve command path + deterministic offline fallback + command-arg tests) is already present and passing in current workspace.
- Plan file `.sisyphus/plans/rust-tauri-rewrite.md` removed per user request (2026-02-15); all tasks completed and verified.
