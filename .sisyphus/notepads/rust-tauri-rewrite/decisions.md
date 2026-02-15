# Decisions

- Keep KTX protocol logic isolated in `crates/core/src/ktx.rs` with dedicated transport traits instead of sharing probe/SRT assumptions.
- Use deterministic fixture-driven golden coverage for password encryption (`crates/core/tests/fixtures/ktx_encrypt_password_golden.json`) and assert both ciphertext and SHA-256 digest for drift detection.
- Model NetFunnel as a stateful helper with injectable clock/sleeper abstractions so cache/wait semantics can be tested without real sleeps.

- Task 3 keeps SRT behavior in a dedicated provider module (`providers::srt`) instead of reusing KTX probe abstractions, to prevent protocol drift between providers.
- Invalid station handling is represented as typed `SrtProviderError::InvalidStation { departure, arrival }`, preserving strict legacy behavior while making the failure path explicit and testable.
- Task 6 stores canonical secure data under dedicated namespaces (`secure/login/*`, `secure/card`, `secure/station/*`, `secure/options`, `secure/telegram`) while preserving legacy-read compatibility through migration mapping instead of dual-writing legacy keys.
- Sensitive storage DTOs (`LoginCredentials`, `CardSettings`, `TelegramSettings`) use redacted `Debug` output as a deliberate guardrail so tests and logs cannot print plaintext credentials/card/chat secrets.
- Task 5 models reservation action branching as a provider-agnostic state machine, but keeps provider-specific error-matrix classification in dedicated adapters (`SrtAdapter`, `KtxAdapter`) to avoid collapsing protocol semantics.
- Retry orchestration intentionally reports retry delays through callback hooks instead of sleeping directly, enabling deterministic verification of backoff intervals in unit tests.

- Task 7 keeps `#[tauri::command]` functions as transport-only wrappers and delegates flow execution to core service traits (`CommandBridgeService`) plus shared core state-machine helpers for reservation actions.
- UI-facing command errors are standardized as `{ kind, code, message, retryable }` with deterministic mapping from core `CommandBridgeError`, so frontend contracts remain stable across provider-specific failures.
- Session normalization is handled in one place (`normalize_login_state`) to collapse SRT `is_login` and KTX `logined` into a single internal auth flag without leaking provider field differences to the UI layer.

- Task 8 uses vanilla TypeScript + Vite (no React/Vue) for the frontend to keep the Tauri app lean and avoid framework dependency for a relatively simple flow-based UI.
- Aesthetic direction: editorial/transit-inspired with Pretendard Variable font, warm off-white (#F7F4EF) background, cinnabar (#C43E1C) accent, and a metro-line-map step indicator. No generic Inter/Roboto, no purple gradients.
- Station autocomplete uses WAI-ARIA combobox pattern with `role="combobox"`, `aria-autocomplete="list"`, `aria-expanded`, and `role="listbox"` for accessibility compliance.
- Validation messages are Korean-first and emoji-free, matching plan requirement for no decorative emoji in UI feedback.
- Frontend does not duplicate business logic: station lists and validation are UI-layer concerns (matching provider lists), while search/reserve/pay/cancel/refund dispatch through the Tauri command bridge.
- Same-station blocking happens client-side in `validateSearchForm()` before any command bridge call, matching legacy behavior (`srtgo.py:576`).
- Adopt a provider-sibling hierarchy only after each backend has concrete shape and stable public surface: `backend::{aws,gcp,local}` style, with each backend exported under same namespace level and gated by feature flags.
- Centralize shared abstractions in a lower-level crate/module (`core`) as a trait (e.g., `Database`-like interface) to avoid premature abstraction while enabling common call paths.
- For migration, prefer additive changes first; when renames are necessary, keep compatibility with deprecated aliases/wrappers (`#[deprecated]` forwarders or `pub use`) and cut over in staged major release.
- Use crate-level docs/CI checks (SemVer/deprecation strategy) and avoid any rename/move/removal in minor releases without compatibility shims.

- Promote provider symmetry by making `core::providers::{srt,ktx}` the primary internal import surface, and preserve backward compatibility with a deprecated `core::ktx` re-export module instead of duplicating KTX logic.

- Frontend macro loop: represent multi-select as ordered `selectedTrainIds: string[]` (stable across refreshes); keep `selectedTrain` as the active/successful candidate for existing summary/detail rendering.
- Frontend macro loop: align with legacy `srtgo/srtgo.py` by re-running `search` each iteration, then attempting `reserve` on selected candidates in order until success; treat retryable errors as continue-after-delay, non-retryable as stop with visible error; expose a stop/cancel control to end the loop.
- Search defaults: set `date` default to today (YYYY-MM-DD); set `time` default to now-baseline for today and `00:00` for future dates, with an auto/manual flag so date changes only reset time when it is still auto-derived.
