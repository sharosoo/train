/* ── Page Renderers ───────────────────────────────────────── */
/* Each flow step has a dedicated render function that produces
   the page content and wires interactions. */

import type {
  FlowStep,
  Provider,
  TrainPayload,
  ReservationDetail,
  ReservationActionView,
  MacroRunResult,
  LoginSettings,
  CardSettings,
  TelegramSettings,
  StationPresets,
  ReservationOptionSettings,
  ReservationOptionType,
  ReservationStatus,
  ReservationCommandPayload,
  UiCommandError,
} from "./types";
import { createStationAutocomplete } from "./station-autocomplete";
import { validateSearchForm } from "./validation";
import type { FlowRouter } from "./flow-router";
import {
  invokeSearch,
  invokeReserve,
  invokePay,
  invokeCancel,
  invokeRefund,
  invokeSaveLogin,
  invokeSaveCard,
  invokeLoadCard,
  invokeSaveTelegram,
  invokeLoadTelegram,
  invokeSaveStationPresets,
  invokeSaveReservationOptions,
  invokeLoadReservationOptions,
} from "./bridge";

export interface AppState {
  provider: Provider;
  departure: string;
  arrival: string;
  date: string;
  time: string;
  timeAutoMode: boolean;
  passengerCount: number;
  selectedTrain: TrainPayload | null;
  selectedTrains: TrainPayload[];
  trains: TrainPayload[];
  reservationId: string | null;
  reservationDetail: ReservationDetail | null;
  macroResults: MacroRunResult[];
  settingsTab: SettingsTab;
}

export type SettingsTab =
  | "login"
  | "card"
  | "telegram"
  | "stations"
  | "options";

/* ── Date/Time Helpers ─── */

export function getDefaultDate(now?: Date): string {
  const d = now ?? new Date();
  const yyyy = d.getFullYear();
  const mm = String(d.getMonth() + 1).padStart(2, "0");
  const dd = String(d.getDate()).padStart(2, "0");
  return `${yyyy}-${mm}-${dd}`;
}

export function computeDefaultTime(selectedDate: string, now?: Date): string {
  const today = getDefaultDate(now);
  if (selectedDate === today) {
    const d = now ?? new Date();
    const hh = String(d.getHours()).padStart(2, "0");
    const min = String(d.getMinutes()).padStart(2, "0");
    return `${hh}:${min}`;
  }
  return "00:00";
}

export const MACRO_RETRY_DELAY_MS = 1000;

function macroDelay(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

export function clampTimeIfToday(date: string, time: string, now?: Date): string {
  const today = getDefaultDate(now);
  if (date !== today) return time;
  const currentTime = computeDefaultTime(date, now);
  if (time < currentTime) return currentTime;
  return time;
}

export function createInitialState(): AppState {
  const date = getDefaultDate();
  return {
    provider: "srt",
    departure: "",
    arrival: "",
    date,
    time: computeDefaultTime(date),
    timeAutoMode: true,
    passengerCount: 1,
    selectedTrain: null,
    selectedTrains: [],
    trains: [],
    reservationId: null,
    reservationDetail: null,
    macroResults: [],
    settingsTab: "login",
  };
}

function buildOfflineTrains(provider: Provider): TrainPayload[] {
  const prefix = provider.toUpperCase();
  return [
    { trainId: `${prefix}-101`, trainName: `${prefix} 101`, departureTime: "06:00", arrivalTime: "08:30", hasSeat: true, hasWaitingList: false },
    { trainId: `${prefix}-103`, trainName: `${prefix} 103`, departureTime: "07:00", arrivalTime: "09:30", hasSeat: true, hasWaitingList: false },
    { trainId: `${prefix}-105`, trainName: `${prefix} 105`, departureTime: "08:00", arrivalTime: "10:30", hasSeat: false, hasWaitingList: true },
    { trainId: `${prefix}-107`, trainName: `${prefix} 107`, departureTime: "09:00", arrivalTime: "11:30", hasSeat: true, hasWaitingList: false },
  ];
}

function buildReservationDetailFromState(
  state: AppState,
  reservationId: string,
  availableActions: ReservationActionView[],
  status?: ReservationStatus
): ReservationDetail {
  return {
    reservationId,
    provider: state.provider,
    trainName: state.selectedTrain?.trainName ?? "-",
    departure: state.departure,
    arrival: state.arrival,
    departureTime: state.selectedTrain?.departureTime ?? "-",
    arrivalTime: state.selectedTrain?.arrivalTime ?? "-",
    status: status ?? mapActionsToStatus(availableActions),
    availableActions,
  };
}

function isUiCommandError(error: unknown): error is UiCommandError {
  if (typeof error !== "object" || error === null) {
    return false;
  }

  const maybeError = error as { code?: unknown; message?: unknown };
  return typeof maybeError.code === "string" && typeof maybeError.message === "string";
}

function isBridgeUnavailableError(error: unknown): error is UiCommandError {
  return isUiCommandError(error) && error.code === "bridge.unavailable";
}

function getUiErrorMessage(error: unknown, fallbackMessage: string): string {
  if (isUiCommandError(error) && error.message.trim().length > 0) {
    return error.message;
  }
  return fallbackMessage;
}

/* ── Login Page ─── */
export function renderLoginPage(
  container: HTMLElement,
  state: AppState,
  router: FlowRouter
): void {
  container.innerHTML = `
    <div class="page page--login">
      <h1 class="page-title">로그인</h1>
      <p class="page-subtitle">철도 예약 서비스에 로그인하세요</p>

      <div class="form-group">
        <label class="form-label" for="provider-select">노선 선택</label>
        <div class="provider-toggle" role="radiogroup" aria-label="노선 선택">
          <button type="button" class="provider-btn ${state.provider === "srt" ? "provider-btn--active" : ""}" data-provider="srt" role="radio" aria-checked="${state.provider === "srt"}">SRT</button>
          <button type="button" class="provider-btn ${state.provider === "ktx" ? "provider-btn--active" : ""}" data-provider="ktx" role="radio" aria-checked="${state.provider === "ktx"}">KTX</button>
        </div>
      </div>

      <div class="form-group">
        <label class="form-label" for="login-id">회원번호</label>
        <input type="text" id="login-id" name="loginId" class="form-input" placeholder="회원번호 입력" autocomplete="username" />
      </div>

      <div class="form-group">
        <label class="form-label" for="login-pw">비밀번호</label>
        <input type="password" id="login-pw" name="loginPw" class="form-input" placeholder="비밀번호 입력" autocomplete="current-password" />
      </div>

      <button type="button" class="btn btn--primary btn--full" id="login-submit">로그인</button>
      <button type="button" class="btn btn--ghost btn--full" id="goto-settings">설정</button>
    </div>
  `;

  // Provider toggle
  container.querySelectorAll<HTMLButtonElement>(".provider-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      const p = btn.dataset.provider as Provider;
      state.provider = p;
      renderLoginPage(container, state, router);
    });
  });

  container.querySelector("#login-submit")?.addEventListener("click", () => {
    router.navigateTo("search");
  });

  container.querySelector("#goto-settings")?.addEventListener("click", () => {
    router.navigateTo("settings");
  });
}

/* ── Search Page ─── */
export function renderSearchPage(
  container: HTMLElement,
  state: AppState,
  router: FlowRouter
): void {
  container.innerHTML = `
    <div class="page page--search">
      <h1 class="page-title">열차 검색</h1>
      <p class="page-subtitle">출발역과 도착역을 선택하세요</p>

      <div class="station-row">
        <div class="form-group form-group--station">
          <label class="form-label" for="departure">출발역</label>
          <div class="autocomplete-wrap">
            <input type="text" id="departure" name="departure" class="form-input" placeholder="출발역 검색" value="${state.departure}" autocomplete="off" />
            <ul id="departure-list" class="station-list hidden" aria-label="출발역 목록"></ul>
          </div>
        </div>

        <div class="station-swap" aria-label="출발역과 도착역 교환">
          <button type="button" class="swap-btn" id="swap-stations" title="출발/도착 교환">
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <path d="M7 16l-4-4m0 0l4-4m-4 4h18M17 8l4 4m0 0l-4 4m4-4H3" />
            </svg>
          </button>
        </div>

        <div class="form-group form-group--station">
          <label class="form-label" for="arrival">도착역</label>
          <div class="autocomplete-wrap">
            <input type="text" id="arrival" name="arrival" class="form-input" placeholder="도착역 검색" value="${state.arrival}" autocomplete="off" />
            <ul id="arrival-list" class="station-list hidden" aria-label="도착역 목록"></ul>
          </div>
        </div>
      </div>

      <div class="datetime-row">
        <div class="form-group">
          <label class="form-label" for="date">날짜</label>
          <input type="date" id="date" name="date" class="form-input" value="${state.date}" />
        </div>
        <div class="form-group">
          <label class="form-label" for="time">시간</label>
          <input type="time" id="time" name="time" class="form-input" value="${state.time}" />
        </div>
        <div class="form-group form-group--narrow">
          <label class="form-label" for="passengers">인원</label>
          <select id="passengers" name="passengers" class="form-input">
            ${[1, 2, 3, 4, 5, 6, 7, 8, 9].map((n) => `<option value="${n}" ${n === state.passengerCount ? "selected" : ""}>${n}명</option>`).join("")}
          </select>
        </div>
      </div>

      <div id="search-error" class="error-box hidden" role="alert"></div>

      <button type="button" class="btn btn--primary btn--full" id="search-submit">열차 조회</button>
    </div>
  `;

  const departureInput = container.querySelector<HTMLInputElement>("#departure")!;
  const arrivalInput = container.querySelector<HTMLInputElement>("#arrival")!;
  const departureList = container.querySelector<HTMLUListElement>("#departure-list")!;
  const arrivalList = container.querySelector<HTMLUListElement>("#arrival-list")!;
  const errorBox = container.querySelector<HTMLDivElement>("#search-error")!;

  const departureAC = createStationAutocomplete({
    inputElement: departureInput,
    listElement: departureList,
    provider: state.provider,
    onSelect: (s) => { state.departure = s.name; },
  });

  const arrivalAC = createStationAutocomplete({
    inputElement: arrivalInput,
    listElement: arrivalList,
    provider: state.provider,
    onSelect: (s) => { state.arrival = s.name; },
  });

  const dateInput = container.querySelector<HTMLInputElement>("#date")!;
  const timeInput = container.querySelector<HTMLInputElement>("#time")!;

  dateInput.addEventListener("change", () => {
    state.date = dateInput.value;
    if (state.timeAutoMode) {
      const newTime = computeDefaultTime(state.date);
      state.time = newTime;
      timeInput.value = newTime;
    }
  });

  timeInput.addEventListener("change", () => {
    state.timeAutoMode = false;
    state.time = timeInput.value;
  });

  container.querySelector("#swap-stations")?.addEventListener("click", () => {
    const temp = state.departure;
    state.departure = state.arrival;
    state.arrival = temp;
    departureAC.setValue(state.departure);
    arrivalAC.setValue(state.arrival);
  });
  container.querySelector("#search-submit")?.addEventListener("click", async () => {
    state.departure = departureInput.value;
    state.arrival = arrivalInput.value;
    state.date = dateInput.value;
    state.time = clampTimeIfToday(dateInput.value, timeInput.value);
    timeInput.value = state.time;
    state.passengerCount = parseInt((container.querySelector<HTMLSelectElement>("#passengers")!).value, 10);

    const validation = validateSearchForm(
      state.provider,
      state.departure,
      state.arrival,
      state.date,
      state.time
    );

    if (!validation.valid) {
      errorBox.classList.remove("hidden");
      errorBox.innerHTML = validation.errors
        .map((e) => `<p class="error-text">${e}</p>`)
        .join("");
      return;
    }

    errorBox.classList.add("hidden");
    errorBox.innerHTML = "";

    try {
      const envelope = await invokeSearch({
        provider: state.provider,
        departure: state.departure,
        arrival: state.arrival,
        date: state.date,
        time: state.time,
        passengerCount: state.passengerCount,
      });
      state.trains = envelope.payload.trains;
    } catch (error: unknown) {
      if (isBridgeUnavailableError(error)) {
        state.trains = buildOfflineTrains(state.provider);
      } else {
        errorBox.classList.remove("hidden");
        errorBox.innerHTML = `<p class="error-text">${getUiErrorMessage(error, "열차 조회에 실패했습니다")}</p>`;
        return;
      }
    }

    state.selectedTrain = null;
    state.selectedTrains = [];
    router.navigateTo("train-select");
  });
}

/* ── Train Select Page ─── */

function isTrainSelected(train: TrainPayload, selected: TrainPayload[]): boolean {
  return selected.some((s) => s.trainId === train.trainId);
}

export function renderTrainSelectPage(
  container: HTMLElement,
  state: AppState,
  router: FlowRouter
): void {
  container.innerHTML = `
    <div class="page page--train-select">
      <h1 class="page-title">열차 선택</h1>
      <p class="page-subtitle">${state.departure} → ${state.arrival} (${state.selectedTrains.length}개 선택)</p>

      <div class="train-list" aria-label="열차 목록">
        ${state.trains.map((t, i) => {
          const checked = isTrainSelected(t, state.selectedTrains);
          return `
          <div class="train-card ${checked ? "train-card--selected" : ""}" data-train-index="${i}" role="checkbox" aria-checked="${checked}" tabindex="0">
            <div class="train-card__header">
              <input type="checkbox" class="train-card__checkbox" ${checked ? "checked" : ""} tabindex="-1" />
              <span class="train-card__name">${t.trainName}</span>
              <span class="train-card__status ${t.hasSeat ? "status--available" : "status--limited"}">${t.hasSeat ? "좌석 있음" : t.hasWaitingList ? "대기 가능" : "매진"}</span>
            </div>
            <div class="train-card__times">
              <span class="train-card__time">${t.departureTime}</span>
              <span class="train-card__arrow">→</span>
              <span class="train-card__time">${t.arrivalTime}</span>
            </div>
          </div>`;
        }).join("")}
      </div>

      <div class="btn-row">
        <button type="button" class="btn btn--secondary" id="back-to-search">이전</button>
        <button type="button" class="btn btn--primary" id="to-payment" ${state.selectedTrains.length === 0 ? "disabled" : ""}>다음</button>
      </div>
    </div>
  `;

  container.querySelectorAll<HTMLDivElement>(".train-card").forEach((card) => {
    card.addEventListener("click", () => {
      const idx = parseInt(card.dataset.trainIndex!, 10);
      const train = state.trains[idx];
      const existingIdx = state.selectedTrains.findIndex((s) => s.trainId === train.trainId);
      if (existingIdx >= 0) {
        state.selectedTrains.splice(existingIdx, 1);
      } else {
        state.selectedTrains.push(train);
      }
      state.selectedTrain = state.selectedTrains.length > 0
        ? state.selectedTrains[state.selectedTrains.length - 1]
        : null;
      renderTrainSelectPage(container, state, router);
    });
  });

  container.querySelector("#back-to-search")?.addEventListener("click", () => {
    router.navigateTo("search");
  });

  container.querySelector("#to-payment")?.addEventListener("click", () => {
    if (state.selectedTrains.length > 0) {
      router.navigateTo("payment");
    }
  });
}

/* ── Payment Page ─── */
export function renderPaymentPage(
  container: HTMLElement,
  state: AppState,
  router: FlowRouter,
  options?: { retryDelayMs?: number }
): void {
  const candidates = state.selectedTrains;
  const retryDelayMs = options?.retryDelayMs ?? MACRO_RETRY_DELAY_MS;

  container.innerHTML = `
    <div class="page page--payment">
      <h1 class="page-title">예약 시도</h1>
      <p class="page-subtitle">선택한 열차로 예약 시도를 시작합니다</p>

      <div class="summary-card">
        <div class="summary-row">
          <span class="summary-label">노선</span>
          <span class="summary-value">${state.provider.toUpperCase()}</span>
        </div>
        <div class="summary-row">
          <span class="summary-label">구간</span>
          <span class="summary-value">${state.departure} → ${state.arrival}</span>
        </div>
        <div class="summary-row">
          <span class="summary-label">인원</span>
          <span class="summary-value">${state.passengerCount}명</span>
        </div>
      </div>

      <div class="candidate-list">
        <p class="candidate-list__title">시도 대상 (${candidates.length}개)</p>
        ${candidates.map((t, i) => `
          <div class="candidate-item" data-candidate-index="${i}">
            <span class="candidate-item__order">${i + 1}</span>
            <span class="candidate-item__name">${t.trainName}</span>
            <span class="candidate-item__time">${t.departureTime} → ${t.arrivalTime}</span>
            <span class="candidate-item__status ${t.hasSeat ? "status--available" : "status--limited"}">${t.hasSeat ? "좌석 있음" : t.hasWaitingList ? "대기 가능" : "매진"}</span>
          </div>
        `).join("")}
      </div>

      <div id="macro-progress" class="macro-progress hidden" role="status">
        <p id="macro-progress-text" class="macro-progress__text"></p>
      </div>

      <div id="payment-error" class="settings-status hidden" role="alert"></div>

      <div class="btn-row">
        <button type="button" class="btn btn--secondary" id="back-to-trains">이전</button>
        <button type="button" class="btn btn--primary" id="confirm-payment">시도 시작</button>
        <button type="button" class="btn btn--danger hidden" id="macro-stop">중지</button>
      </div>
    </div>
  `;

  let macroRunning = false;

  container.querySelector("#back-to-trains")?.addEventListener("click", () => {
    router.navigateTo("train-select");
  });

  container.querySelector("#macro-stop")?.addEventListener("click", () => {
    macroRunning = false;
  });

  container.querySelector("#confirm-payment")?.addEventListener("click", async () => {
    if (candidates.length === 0) return;

    macroRunning = true;
    state.macroResults = [];
    let cycleCount = 0;

    const errorBox = container.querySelector<HTMLDivElement>("#payment-error")!;
    const progressBox = container.querySelector<HTMLDivElement>("#macro-progress")!;
    const progressText = container.querySelector<HTMLParagraphElement>("#macro-progress-text")!;
    const startBtn = container.querySelector<HTMLButtonElement>("#confirm-payment")!;
    const stopBtn = container.querySelector<HTMLButtonElement>("#macro-stop")!;
    const backBtn = container.querySelector<HTMLButtonElement>("#back-to-trains")!;

    errorBox.classList.add("hidden");
    errorBox.classList.remove("settings-status--error");
    errorBox.textContent = "";
    progressBox.classList.remove("hidden");
    startBtn.classList.add("hidden");
    backBtn.disabled = true;
    stopBtn.classList.remove("hidden");

    while (macroRunning) {
      cycleCount++;

      container.querySelectorAll<HTMLDivElement>(".candidate-item").forEach((el) => {
        el.classList.remove("candidate-item--active", "candidate-item--failed");
      });

      progressText.textContent = `${cycleCount}회차 검색 중...`;

      let freshTrains: TrainPayload[];
      try {
        const searchEnvelope = await invokeSearch({
          provider: state.provider,
          departure: state.departure,
          arrival: state.arrival,
          date: state.date,
          time: state.time,
          passengerCount: state.passengerCount,
        });
        freshTrains = searchEnvelope.payload.trains;
      } catch (searchError: unknown) {
        if (!macroRunning) break;
        if (isBridgeUnavailableError(searchError)) {
          freshTrains = buildOfflineTrains(state.provider);
        } else {
          progressText.textContent = `${cycleCount}회차 검색 실패, 재시도 대기 중...`;
          await macroDelay(retryDelayMs);
          continue;
        }
      }

      if (!macroRunning) break;

      let reserved = false;
      for (let i = 0; i < candidates.length; i++) {
        if (!macroRunning) break;

        const candidate = candidates[i];
        const freshMatch = freshTrains.find((t) => t.trainId === candidate.trainId)
          ?? freshTrains.find((t) => t.trainName === candidate.trainName && t.departureTime === candidate.departureTime);

        if (!freshMatch || (!freshMatch.hasSeat && !freshMatch.hasWaitingList)) {
          continue;
        }

        progressText.textContent = `${cycleCount}회차 ${i + 1}/${candidates.length} 시도 중: ${candidate.trainName}`;

        const candidateEl = container.querySelector<HTMLDivElement>(`[data-candidate-index="${i}"]`);
        if (candidateEl) candidateEl.classList.add("candidate-item--active");

        try {
          const envelope = await invokeReserve({
            provider: state.provider,
            trainId: freshMatch.trainId,
            passengerCount: state.passengerCount,
          });

          if (!macroRunning) break;

          const availableActions: ReservationActionView[] = envelope.payload.availableActions.length > 0
            ? envelope.payload.availableActions
            : ["pay", "cancel"];

          state.selectedTrain = candidate;
          state.reservationId = envelope.payload.reservationId;
          state.reservationDetail = buildReservationDetailFromState(
            state,
            envelope.payload.reservationId,
            availableActions,
            envelope.payload.status
          );
          state.macroResults.push({
            trainId: candidate.trainId,
            trainName: candidate.trainName,
            reservationId: envelope.payload.reservationId,
            status: "success",
            message: "예약 성공",
            availableActions,
          });

          reserved = true;
          macroRunning = false;
          router.navigateTo("confirmation");
          return;
        } catch (error: unknown) {
          if (!macroRunning) break;

          if (isBridgeUnavailableError(error)) {
            const fallbackReservationId = "RSV-OFFLINE-001";
            const fallbackActions: ReservationActionView[] = ["pay", "cancel"];
            state.selectedTrain = candidate;
            state.reservationId = fallbackReservationId;
            state.reservationDetail = buildReservationDetailFromState(
              state,
              fallbackReservationId,
              fallbackActions
            );
            state.macroResults.push({
              trainId: candidate.trainId,
              trainName: candidate.trainName,
              reservationId: fallbackReservationId,
              status: "success",
              message: "예약 성공 (오프라인)",
              availableActions: fallbackActions,
            });

            reserved = true;
            macroRunning = false;
            router.navigateTo("confirmation");
            return;
          }

          state.macroResults.push({
            trainId: candidate.trainId,
            trainName: candidate.trainName,
            reservationId: null,
            status: "failed",
            message: getUiErrorMessage(error, "예약 실패"),
            availableActions: [],
          });

          if (candidateEl) {
            candidateEl.classList.remove("candidate-item--active");
            candidateEl.classList.add("candidate-item--failed");
          }
        }
      }

      if (reserved || !macroRunning) break;

      progressText.textContent = `${cycleCount}회차 완료, 재시도 대기 중...`;
      await macroDelay(retryDelayMs);
    }

    macroRunning = false;
    stopBtn.classList.add("hidden");
    startBtn.classList.remove("hidden");
    backBtn.disabled = false;
    progressBox.classList.add("hidden");

    if (!state.reservationId) {
      errorBox.classList.remove("hidden");
      errorBox.classList.add("settings-status--error");
      errorBox.textContent = `${cycleCount}회 시도 후 중지됨`;
    }
  });
}

/* ── Confirmation Page ─── */
export function renderConfirmationPage(
  container: HTMLElement,
  state: AppState,
  router: FlowRouter
): void {
  container.innerHTML = `
    <div class="page page--confirmation">
      <div class="confirmation-mark">
        <svg width="64" height="64" viewBox="0 0 64 64" fill="none">
          <circle cx="32" cy="32" r="30" stroke="var(--color-accent)" stroke-width="3"/>
          <path d="M20 33l8 8 16-18" stroke="var(--color-accent)" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>
        </svg>
      </div>

      <h1 class="page-title">실행 결과</h1>
      <p class="page-subtitle">예약 시도 결과를 확인하세요</p>

      <div class="summary-card">
        <div class="summary-row">
          <span class="summary-label">예약번호</span>
          <span class="summary-value summary-value--highlight">${state.reservationId}</span>
        </div>
        <div class="summary-row">
          <span class="summary-label">구간</span>
          <span class="summary-value">${state.departure} → ${state.arrival}</span>
        </div>
        <div class="summary-row">
          <span class="summary-label">열차</span>
          <span class="summary-value">${state.selectedTrain?.trainName ?? "-"}</span>
        </div>
      </div>

      <div class="btn-row">
        <button type="button" class="btn btn--secondary" id="view-detail">예약상세</button>
        <button type="button" class="btn btn--primary" id="new-search">새 검색</button>
      </div>
    </div>
  `;

  container.querySelector("#view-detail")?.addEventListener("click", () => {
    if (!state.reservationDetail) {
      state.reservationDetail = buildReservationDetailFromState(
        state,
        state.reservationId ?? "N/A",
        ["pay", "cancel"]
      );
    }
    router.navigateTo("reservation-detail");
  });

  container.querySelector("#new-search")?.addEventListener("click", () => {
    const fresh = createInitialState();
    Object.assign(state, fresh, { provider: state.provider });
    router.navigateTo("login");
  });
}

/* ── Settings Page ─── */
export function renderSettingsPage(
  container: HTMLElement,
  state: AppState,
  router: FlowRouter
): void {
  const tabs: { key: SettingsTab; label: string }[] = [
    { key: "login", label: "로그인" },
    { key: "card", label: "카드" },
    { key: "telegram", label: "텔레그램" },
    { key: "stations", label: "역 프리셋" },
    { key: "options", label: "예약옵션" },
  ];

  container.innerHTML = `
    <div class="page page--settings">
      <div class="settings-header">
        <h1 class="page-title">설정</h1>
        <button type="button" class="btn btn--secondary btn--sm" id="settings-back">돌아가기</button>
      </div>

      <div class="settings-tabs" role="tablist">
        ${tabs.map((t) => `<button type="button" class="settings-tab ${state.settingsTab === t.key ? "settings-tab--active" : ""}" data-tab="${t.key}" role="tab" aria-selected="${state.settingsTab === t.key}">${t.label}</button>`).join("")}
      </div>

      <div class="settings-panel" id="settings-panel"></div>
    </div>
  `;

  container.querySelector("#settings-back")?.addEventListener("click", () => {
    router.navigateTo("login");
  });

  container.querySelectorAll<HTMLButtonElement>(".settings-tab").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.settingsTab = btn.dataset.tab as SettingsTab;
      renderSettingsPage(container, state, router);
    });
  });

  const panel = container.querySelector<HTMLDivElement>("#settings-panel")!;
  renderSettingsPanel(panel, state.settingsTab, state);
}

export function renderSettingsPanel(
  panel: HTMLElement,
  tab: SettingsTab,
  state: AppState
): void {
  switch (tab) {
    case "login":
      renderLoginSettingsPanel(panel, state);
      break;
    case "card":
      renderCardSettingsPanel(panel);
      break;
    case "telegram":
      renderTelegramSettingsPanel(panel);
      break;
    case "stations":
      renderStationPresetsPanel(panel, state);
      break;
    case "options":
      renderOptionsPanel(panel);
      break;
  }
}

function renderLoginSettingsPanel(panel: HTMLElement, state: AppState): void {
  panel.innerHTML = `
    <div class="settings-section">
      <div class="form-group">
        <label class="form-label" for="settings-provider">노선</label>
        <div class="provider-toggle" role="radiogroup" aria-label="노선 선택">
          <button type="button" class="provider-btn ${state.provider === "srt" ? "provider-btn--active" : ""}" data-provider="srt" role="radio" aria-checked="${state.provider === "srt"}">SRT</button>
          <button type="button" class="provider-btn ${state.provider === "ktx" ? "provider-btn--active" : ""}" data-provider="ktx" role="radio" aria-checked="${state.provider === "ktx"}">KTX</button>
        </div>
      </div>
      <div class="form-group">
        <label class="form-label" for="settings-login-id">회원번호</label>
        <input type="text" id="settings-login-id" class="form-input" placeholder="회원번호" autocomplete="username" />
      </div>
      <div class="form-group">
        <label class="form-label" for="settings-login-pw">비밀번호</label>
        <input type="password" id="settings-login-pw" class="form-input" placeholder="비밀번호" autocomplete="current-password" />
      </div>
      <div id="settings-login-status" class="settings-status hidden" role="status"></div>
      <button type="button" class="btn btn--primary btn--full" id="settings-login-save">저장</button>
    </div>
  `;

  panel.querySelectorAll<HTMLButtonElement>(".provider-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.provider = btn.dataset.provider as Provider;
      renderLoginSettingsPanel(panel, state);
    });
  });

  panel.querySelector("#settings-login-save")?.addEventListener("click", () => {
    const userId = (panel.querySelector<HTMLInputElement>("#settings-login-id")!).value;
    const password = (panel.querySelector<HTMLInputElement>("#settings-login-pw")!).value;
    const statusEl = panel.querySelector<HTMLDivElement>("#settings-login-status")!;

    const settings: LoginSettings = { provider: state.provider, userId, password };
    invokeSaveLogin(settings)
      .then(() => {
        statusEl.classList.remove("hidden");
        statusEl.textContent = "저장 완료";
        statusEl.classList.add("settings-status--success");
      })
      .catch(() => {
        statusEl.classList.remove("hidden");
        statusEl.textContent = "저장 실패 (오프라인 모드)";
        statusEl.classList.add("settings-status--error");
      });
  });
}

function renderCardSettingsPanel(panel: HTMLElement): void {
  panel.innerHTML = `
    <div class="settings-section">
      <div class="form-group">
        <label class="form-label" for="settings-card-number">카드번호</label>
        <input type="text" id="settings-card-number" class="form-input" placeholder="카드번호 (16자리)" maxlength="16" inputmode="numeric" autocomplete="cc-number" />
      </div>
      <div class="form-group">
        <label class="form-label" for="settings-card-pw">카드 비밀번호</label>
        <input type="password" id="settings-card-pw" class="form-input" placeholder="앞 2자리" maxlength="2" inputmode="numeric" autocomplete="cc-csc" />
      </div>
      <div class="form-group">
        <label class="form-label" for="settings-card-birthday">생년월일</label>
        <input type="text" id="settings-card-birthday" class="form-input" placeholder="YYMMDD (6자리)" maxlength="6" inputmode="numeric" />
      </div>
      <div class="form-group">
        <label class="form-label" for="settings-card-expire">유효기간</label>
        <input type="text" id="settings-card-expire" class="form-input" placeholder="YYMM (4자리)" maxlength="4" inputmode="numeric" autocomplete="cc-exp" />
      </div>
      <div class="card-saved-indicator hidden" id="card-saved-indicator">
        <span class="indicator-dot"></span>카드 등록됨
      </div>
      <div id="settings-card-status" class="settings-status hidden" role="status"></div>
      <div class="btn-row">
        <button type="button" class="btn btn--secondary" id="settings-card-load">불러오기</button>
        <button type="button" class="btn btn--primary" id="settings-card-save">저장</button>
      </div>
    </div>
  `;

  panel.querySelector("#settings-card-load")?.addEventListener("click", () => {
    const statusEl = panel.querySelector<HTMLDivElement>("#settings-card-status")!;
    const indicator = panel.querySelector<HTMLDivElement>("#card-saved-indicator")!;
    invokeLoadCard()
      .then((envelope) => {
        if (envelope.payload) {
          const card = envelope.payload;
          (panel.querySelector<HTMLInputElement>("#settings-card-number")!).value = maskCardNumber(card.number);
          (panel.querySelector<HTMLInputElement>("#settings-card-birthday")!).value = card.birthday ? "******" : "";
          (panel.querySelector<HTMLInputElement>("#settings-card-expire")!).value = card.expire ? "****" : "";
          indicator.classList.remove("hidden");
        }
      })
      .catch(() => {
        statusEl.classList.remove("hidden");
        statusEl.textContent = "불러오기 실패 (오프라인 모드)";
        statusEl.classList.add("settings-status--error");
      });
  });

  panel.querySelector("#settings-card-save")?.addEventListener("click", () => {
    const statusEl = panel.querySelector<HTMLDivElement>("#settings-card-status")!;
    const number = (panel.querySelector<HTMLInputElement>("#settings-card-number")!).value;
    const password = (panel.querySelector<HTMLInputElement>("#settings-card-pw")!).value;
    const birthday = (panel.querySelector<HTMLInputElement>("#settings-card-birthday")!).value;
    const expire = (panel.querySelector<HTMLInputElement>("#settings-card-expire")!).value;

    const settings: CardSettings = { number, password, birthday, expire };
    invokeSaveCard(settings)
      .then(() => {
        statusEl.classList.remove("hidden");
        statusEl.textContent = "저장 완료";
        statusEl.classList.add("settings-status--success");
        const indicator = panel.querySelector<HTMLDivElement>("#card-saved-indicator")!;
        indicator.classList.remove("hidden");
      })
      .catch(() => {
        statusEl.classList.remove("hidden");
        statusEl.textContent = "저장 실패 (오프라인 모드)";
        statusEl.classList.add("settings-status--error");
      });
  });
}

export function maskCardNumber(number: string): string {
  if (number.length < 8) return number;
  return number.slice(0, 4) + " **** **** " + number.slice(-4);
}

function renderTelegramSettingsPanel(panel: HTMLElement): void {
  panel.innerHTML = `
    <div class="settings-section">
      <div class="form-group">
        <label class="form-label" for="settings-tg-token">봇 토큰</label>
        <input type="password" id="settings-tg-token" class="form-input" placeholder="Bot Token" autocomplete="off" />
      </div>
      <div class="form-group">
        <label class="form-label" for="settings-tg-chat">Chat ID</label>
        <input type="text" id="settings-tg-chat" class="form-input" placeholder="Chat ID" autocomplete="off" />
      </div>
      <div id="settings-tg-status" class="settings-status hidden" role="status"></div>
      <div class="btn-row">
        <button type="button" class="btn btn--secondary" id="settings-tg-load">불러오기</button>
        <button type="button" class="btn btn--primary" id="settings-tg-save">저장</button>
      </div>
    </div>
  `;

  panel.querySelector("#settings-tg-load")?.addEventListener("click", () => {
    const statusEl = panel.querySelector<HTMLDivElement>("#settings-tg-status")!;
    invokeLoadTelegram()
      .then((envelope) => {
        if (envelope.payload) {
          (panel.querySelector<HTMLInputElement>("#settings-tg-token")!).value = "********";
          (panel.querySelector<HTMLInputElement>("#settings-tg-chat")!).value = envelope.payload.chatId;
        }
      })
      .catch(() => {
        statusEl.classList.remove("hidden");
        statusEl.textContent = "불러오기 실패";
        statusEl.classList.add("settings-status--error");
      });
  });

  panel.querySelector("#settings-tg-save")?.addEventListener("click", () => {
    const statusEl = panel.querySelector<HTMLDivElement>("#settings-tg-status")!;
    const token = (panel.querySelector<HTMLInputElement>("#settings-tg-token")!).value;
    const chatId = (panel.querySelector<HTMLInputElement>("#settings-tg-chat")!).value;

    const settings: TelegramSettings = { token, chatId };
    invokeSaveTelegram(settings)
      .then(() => {
        statusEl.classList.remove("hidden");
        statusEl.textContent = "저장 완료";
        statusEl.classList.add("settings-status--success");
      })
      .catch(() => {
        statusEl.classList.remove("hidden");
        statusEl.textContent = "저장 실패";
        statusEl.classList.add("settings-status--error");
      });
  });
}

function renderStationPresetsPanel(panel: HTMLElement, state: AppState): void {
  panel.innerHTML = `
    <div class="settings-section">
      <p class="settings-hint">자주 사용하는 역을 설정하면 검색 시 빠르게 선택할 수 있습니다.</p>
      <div class="form-group">
        <label class="form-label" for="settings-station-input">역 이름</label>
        <input type="text" id="settings-station-input" class="form-input" placeholder="역 이름 입력 후 추가" />
      </div>
      <button type="button" class="btn btn--secondary btn--sm" id="settings-station-add">추가</button>
      <ul id="settings-station-list" class="settings-station-list"></ul>
      <div id="settings-station-status" class="settings-status hidden" role="status"></div>
      <button type="button" class="btn btn--primary btn--full" id="settings-station-save">저장</button>
    </div>
  `;

  const stationList: string[] = [];
  const listEl = panel.querySelector<HTMLUListElement>("#settings-station-list")!;

  function refreshList() {
    listEl.innerHTML = stationList
      .map(
        (s, i) =>
          `<li class="settings-station-item"><span>${s}</span><button type="button" class="settings-station-remove" data-index="${i}" aria-label="${s} 제거">×</button></li>`
      )
      .join("");

    listEl.querySelectorAll<HTMLButtonElement>(".settings-station-remove").forEach((btn) => {
      btn.addEventListener("click", () => {
        const idx = parseInt(btn.dataset.index!, 10);
        stationList.splice(idx, 1);
        refreshList();
      });
    });
  }

  panel.querySelector("#settings-station-add")?.addEventListener("click", () => {
    const input = panel.querySelector<HTMLInputElement>("#settings-station-input")!;
    const value = input.value.trim();
    if (value && !stationList.includes(value)) {
      stationList.push(value);
      input.value = "";
      refreshList();
    }
  });

  panel.querySelector("#settings-station-save")?.addEventListener("click", () => {
    const statusEl = panel.querySelector<HTMLDivElement>("#settings-station-status")!;
    const settings: StationPresets = { provider: state.provider, stations: [...stationList] };
    invokeSaveStationPresets(settings)
      .then(() => {
        statusEl.classList.remove("hidden");
        statusEl.textContent = "저장 완료";
        statusEl.classList.add("settings-status--success");
      })
      .catch(() => {
        statusEl.classList.remove("hidden");
        statusEl.textContent = "저장 실패";
        statusEl.classList.add("settings-status--error");
      });
  });
}

const RESERVATION_OPTION_LABELS: Record<ReservationOptionType, string> = {
  child: "어린이",
  senior: "경로",
  disability1to3: "장애 1~3급",
  disability4to6: "장애 4~6급",
  ktx: "KTX만",
};

function renderOptionsPanel(panel: HTMLElement): void {
  const allOptions: ReservationOptionType[] = [
    "child",
    "senior",
    "disability1to3",
    "disability4to6",
    "ktx",
  ];

  panel.innerHTML = `
    <div class="settings-section">
      <p class="settings-hint">예약 시 적용할 옵션을 선택하세요.</p>
      <div class="options-checkboxes">
        ${allOptions
          .map(
            (opt) =>
              `<label class="option-checkbox">
                <input type="checkbox" name="reservation-option" value="${opt}" />
                <span class="option-checkbox__label">${RESERVATION_OPTION_LABELS[opt]}</span>
              </label>`
          )
          .join("")}
      </div>
      <div id="settings-options-status" class="settings-status hidden" role="status"></div>
      <div class="btn-row">
        <button type="button" class="btn btn--secondary" id="settings-options-load">불러오기</button>
        <button type="button" class="btn btn--primary" id="settings-options-save">저장</button>
      </div>
    </div>
  `;

  panel.querySelector("#settings-options-load")?.addEventListener("click", () => {
    const statusEl = panel.querySelector<HTMLDivElement>("#settings-options-status")!;
    invokeLoadReservationOptions()
      .then((envelope) => {
        if (envelope.payload) {
          const checked = new Set(envelope.payload.options);
          panel.querySelectorAll<HTMLInputElement>('input[name="reservation-option"]').forEach((cb) => {
            cb.checked = checked.has(cb.value as ReservationOptionType);
          });
        }
      })
      .catch(() => {
        statusEl.classList.remove("hidden");
        statusEl.textContent = "불러오기 실패";
        statusEl.classList.add("settings-status--error");
      });
  });

  panel.querySelector("#settings-options-save")?.addEventListener("click", () => {
    const statusEl = panel.querySelector<HTMLDivElement>("#settings-options-status")!;
    const selected: ReservationOptionType[] = [];
    panel.querySelectorAll<HTMLInputElement>('input[name="reservation-option"]:checked').forEach((cb) => {
      selected.push(cb.value as ReservationOptionType);
    });

    const settings: ReservationOptionSettings = { options: selected };
    invokeSaveReservationOptions(settings)
      .then(() => {
        statusEl.classList.remove("hidden");
        statusEl.textContent = "저장 완료";
        statusEl.classList.add("settings-status--success");
      })
      .catch(() => {
        statusEl.classList.remove("hidden");
        statusEl.textContent = "저장 실패";
        statusEl.classList.add("settings-status--error");
      });
  });
}

/* ── Reservation Detail Page ─── */
const STATUS_LABELS: Record<ReservationStatus, string> = {
  unpaid: "미결제",
  paid: "결제완료",
  waiting: "대기중",
  ticket: "발권완료",
};

export function renderReservationDetailPage(
  container: HTMLElement,
  state: AppState,
  router: FlowRouter
): void {
  const detail = state.reservationDetail;
  if (!detail) {
    container.innerHTML = `<div class="page"><p>예약 정보가 없습니다.</p></div>`;
    return;
  }

  const statusLabel = STATUS_LABELS[detail.status];
  const actions = detail.availableActions;

  container.innerHTML = `
    <div class="page page--reservation-detail">
      <h1 class="page-title">예약 상세</h1>

      <div class="summary-card">
        <div class="summary-row">
          <span class="summary-label">예약번호</span>
          <span class="summary-value summary-value--highlight">${detail.reservationId}</span>
        </div>
        <div class="summary-row">
          <span class="summary-label">노선</span>
          <span class="summary-value">${detail.provider.toUpperCase()}</span>
        </div>
        <div class="summary-row">
          <span class="summary-label">열차</span>
          <span class="summary-value">${detail.trainName}</span>
        </div>
        <div class="summary-row">
          <span class="summary-label">구간</span>
          <span class="summary-value">${detail.departure} → ${detail.arrival}</span>
        </div>
        <div class="summary-row">
          <span class="summary-label">시간</span>
          <span class="summary-value">${detail.departureTime} → ${detail.arrivalTime}</span>
        </div>
        <div class="summary-row">
          <span class="summary-label">상태</span>
          <span class="summary-value reservation-status reservation-status--${detail.status}">${statusLabel}</span>
        </div>
      </div>

      <div id="action-status" class="settings-status hidden" role="status"></div>

      <div class="action-buttons">
        ${actions.includes("pay") ? `<button type="button" class="btn btn--action btn--pay" data-action="pay">결제하기</button>` : ""}
        ${actions.includes("cancel") ? `<button type="button" class="btn btn--action btn--cancel-action" data-action="cancel">예약취소</button>` : ""}
        ${actions.includes("refund") ? `<button type="button" class="btn btn--action btn--refund" data-action="refund">환불하기</button>` : ""}
      </div>

      <button type="button" class="btn btn--secondary btn--full" id="detail-back">돌아가기</button>
    </div>
  `;

  container.querySelector("#detail-back")?.addEventListener("click", () => {
    router.navigateTo("confirmation");
  });

  container.querySelectorAll<HTMLButtonElement>(".btn--action").forEach((btn) => {
    btn.addEventListener("click", () => {
      const action = btn.dataset.action as ReservationActionView;
      handleReservationAction(action, detail, container, state, router);
    });
  });
}

function handleReservationAction(
  action: ReservationActionView,
  detail: ReservationDetail,
  container: HTMLElement,
  state: AppState,
  router: FlowRouter
): void {
  const statusEl = container.querySelector<HTMLDivElement>("#action-status")!;
  statusEl.classList.remove("hidden", "settings-status--success", "settings-status--error");
  statusEl.textContent = "처리 중...";

  let promise: Promise<{ payload: ReservationCommandPayload }>;

  switch (action) {
    case "pay":
      promise = invokePay(detail.provider, detail.reservationId, "card:default");
      break;
    case "cancel":
      promise = invokeCancel(detail.provider, detail.reservationId);
      break;
    case "refund":
      promise = invokeRefund(detail.provider, detail.reservationId);
      break;
  }

  promise
    .then((envelope) => {
      statusEl.textContent = "처리 완료";
      statusEl.classList.add("settings-status--success");

      if (state.reservationDetail) {
        state.reservationDetail = {
          ...state.reservationDetail,
          availableActions: envelope.payload.availableActions,
          status: envelope.payload.status,
        };
      }

      setTimeout(() => {
        renderReservationDetailPage(container, state, router);
      }, 600);
    })
    .catch(() => {
      statusEl.textContent = "처리 실패";
      statusEl.classList.add("settings-status--error");
    });
}

export function mapActionsToStatus(actions: ReservationActionView[]): ReservationStatus {
  if (actions.includes("pay")) return "unpaid";
  if (actions.includes("refund") && !actions.includes("cancel")) return "paid";
  if (actions.includes("cancel") && !actions.includes("pay")) return "waiting";
  return "ticket";
}

export function renderPage(
  container: HTMLElement,
  step: FlowStep,
  state: AppState,
  router: FlowRouter
): void {
  switch (step) {
    case "login":
      renderLoginPage(container, state, router);
      break;
    case "search":
      renderSearchPage(container, state, router);
      break;
    case "train-select":
      renderTrainSelectPage(container, state, router);
      break;
    case "payment":
      renderPaymentPage(container, state, router);
      break;
    case "confirmation":
      renderConfirmationPage(container, state, router);
      break;
    case "settings":
      renderSettingsPage(container, state, router);
      break;
    case "reservation-detail":
      renderReservationDetailPage(container, state, router);
      break;
  }
}
