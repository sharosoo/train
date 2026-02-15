import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  createInitialState,
  renderPage,
  renderPaymentPage,
  renderSearchPage,
  renderTrainSelectPage,
  getDefaultDate,
  computeDefaultTime,
  clampTimeIfToday,
} from "./pages";
import { FLOW_LABELS } from "./types";
import type { TrainPayload } from "./types";
import type { FlowRouter } from "./flow-router";

type TauriInternalsGlobal = typeof globalThis & {
  __TAURI_INTERNALS__?: {
    invoke?: (cmd: string, args?: Record<string, unknown>) => Promise<unknown>;
  };
};

function setTauriInvoke(invoke: (cmd: string, args?: Record<string, unknown>) => Promise<unknown>): void {
  const internals = { invoke };
  (globalThis as TauriInternalsGlobal).__TAURI_INTERNALS__ = internals;
  (window as unknown as TauriInternalsGlobal).__TAURI_INTERNALS__ = internals;
}

function createMockRouter(): FlowRouter {
  return {
    getCurrentStep: () => "login",
    navigateTo: () => {},
    canNavigateTo: () => true,
    onStepChange: () => {},
    getStepIndex: () => 0,
    destroy: () => {},
  };
}

function makeTrain(id: string, name: string, dep: string, arr: string, hasSeat = true, hasWaitingList?: boolean): TrainPayload {
  return { trainId: id, trainName: name, departureTime: dep, arrivalTime: arr, hasSeat, hasWaitingList: hasWaitingList ?? !hasSeat };
}

describe("date/time defaults", () => {
  it("getDefaultDate returns YYYY-MM-DD for given date", () => {
    const d = new Date(2026, 2, 15, 14, 30);
    expect(getDefaultDate(d)).toBe("2026-03-15");
  });

  it("getDefaultDate pads single-digit month and day", () => {
    const d = new Date(2026, 0, 5, 9, 0);
    expect(getDefaultDate(d)).toBe("2026-01-05");
  });

  it("computeDefaultTime returns current HH:mm when date is today", () => {
    const now = new Date(2026, 2, 15, 14, 7);
    expect(computeDefaultTime("2026-03-15", now)).toBe("14:07");
  });

  it("computeDefaultTime returns 00:00 when date is future", () => {
    const now = new Date(2026, 2, 15, 14, 7);
    expect(computeDefaultTime("2026-03-16", now)).toBe("00:00");
  });

  it("computeDefaultTime returns 00:00 when date is past", () => {
    const now = new Date(2026, 2, 15, 14, 7);
    expect(computeDefaultTime("2026-03-14", now)).toBe("00:00");
  });

  it("createInitialState sets date to today and time accordingly", () => {
    const state = createInitialState();
    expect(state.date).toBe(getDefaultDate());
    expect(state.time).toBe(computeDefaultTime(state.date));
    expect(state.time).not.toBe("");
  });

  it("search page recalculates time on date change when timeAutoMode is true", () => {
    const container = document.createElement("div");
    document.body.innerHTML = "";
    document.body.appendChild(container);
    const state = createInitialState();
    const router = createMockRouter();

    renderSearchPage(container, state, router);

    const dateInput = container.querySelector<HTMLInputElement>("#date")!;
    const timeInput = container.querySelector<HTMLInputElement>("#time")!;

    dateInput.value = "2099-12-31";
    dateInput.dispatchEvent(new Event("change"));

    expect(state.date).toBe("2099-12-31");
    expect(state.time).toBe("00:00");
    expect(timeInput.value).toBe("00:00");
  });

  it("does NOT overwrite time on date change after manual time edit", () => {
    const container = document.createElement("div");
    document.body.innerHTML = "";
    document.body.appendChild(container);
    const state = createInitialState();
    const router = createMockRouter();

    renderSearchPage(container, state, router);

    const dateInput = container.querySelector<HTMLInputElement>("#date")!;
    const timeInput = container.querySelector<HTMLInputElement>("#time")!;

    timeInput.value = "15:30";
    timeInput.dispatchEvent(new Event("change"));
    expect(state.timeAutoMode).toBe(false);

    dateInput.value = "2099-12-31";
    dateInput.dispatchEvent(new Event("change"));

    expect(state.time).toBe("15:30");
    expect(timeInput.value).toBe("15:30");
  });

  it("createInitialState has timeAutoMode true", () => {
    const state = createInitialState();
    expect(state.timeAutoMode).toBe(true);
  });

  it("clampTimeIfToday returns current time when selected time is in the past", () => {
    const now = new Date(2026, 2, 15, 14, 30);
    expect(clampTimeIfToday("2026-03-15", "10:00", now)).toBe("14:30");
  });

  it("clampTimeIfToday passes through future time on today", () => {
    const now = new Date(2026, 2, 15, 14, 30);
    expect(clampTimeIfToday("2026-03-15", "16:00", now)).toBe("16:00");
  });

  it("clampTimeIfToday passes through any time for non-today date", () => {
    const now = new Date(2026, 2, 15, 14, 30);
    expect(clampTimeIfToday("2026-03-16", "02:00", now)).toBe("02:00");
  });
});

describe("multi-select train candidates", () => {
  let container: HTMLElement;

  beforeEach(() => {
    document.body.innerHTML = "";
    container = document.createElement("div");
    document.body.appendChild(container);
  });

  it("toggles train selection on click", () => {
    const state = createInitialState();
    state.departure = "수서";
    state.arrival = "부산";
    state.trains = [
      makeTrain("SRT-101", "SRT 101", "06:00", "08:30"),
      makeTrain("SRT-103", "SRT 103", "07:00", "09:30"),
    ];
    const router = createMockRouter();

    renderTrainSelectPage(container, state, router);
    container.querySelector<HTMLDivElement>('[data-train-index="0"]')!.click();
    expect(state.selectedTrains).toHaveLength(1);
    expect(state.selectedTrains[0].trainId).toBe("SRT-101");

    container.querySelector<HTMLDivElement>('[data-train-index="1"]')!.click();
    expect(state.selectedTrains).toHaveLength(2);
    expect(state.selectedTrains[1].trainId).toBe("SRT-103");
  });

  it("deselects on second click", () => {
    const state = createInitialState();
    state.departure = "수서";
    state.arrival = "부산";
    state.trains = [makeTrain("SRT-101", "SRT 101", "06:00", "08:30")];
    state.selectedTrains = [state.trains[0]];
    const router = createMockRouter();

    renderTrainSelectPage(container, state, router);
    container.querySelector<HTMLDivElement>('[data-train-index="0"]')!.click();
    expect(state.selectedTrains).toHaveLength(0);
  });

  it("disables next button when no trains selected", () => {
    const state = createInitialState();
    state.departure = "수서";
    state.arrival = "부산";
    state.trains = [makeTrain("SRT-101", "SRT 101", "06:00", "08:30")];
    const router = createMockRouter();

    renderTrainSelectPage(container, state, router);
    expect(container.querySelector<HTMLButtonElement>("#to-payment")!.disabled).toBe(true);
  });

  it("enables next button when trains selected", () => {
    const state = createInitialState();
    state.departure = "수서";
    state.arrival = "부산";
    state.trains = [makeTrain("SRT-101", "SRT 101", "06:00", "08:30")];
    state.selectedTrains = [state.trains[0]];
    const router = createMockRouter();

    renderTrainSelectPage(container, state, router);
    expect(container.querySelector<HTMLButtonElement>("#to-payment")!.disabled).toBe(false);
  });

  it("shows selected count in subtitle", () => {
    const state = createInitialState();
    state.departure = "수서";
    state.arrival = "부산";
    state.trains = [
      makeTrain("SRT-101", "SRT 101", "06:00", "08:30"),
      makeTrain("SRT-103", "SRT 103", "07:00", "09:30"),
    ];
    state.selectedTrains = [state.trains[0], state.trains[1]];
    const router = createMockRouter();

    renderTrainSelectPage(container, state, router);
    expect(container.querySelector(".page-subtitle")!.textContent).toContain("2개 선택");
  });

  it("sets selectedTrain to last-toggled for compat with detail pages", () => {
    const state = createInitialState();
    state.departure = "수서";
    state.arrival = "부산";
    state.trains = [
      makeTrain("SRT-101", "SRT 101", "06:00", "08:30"),
      makeTrain("SRT-103", "SRT 103", "07:00", "09:30"),
    ];
    const router = createMockRouter();

    renderTrainSelectPage(container, state, router);

    container.querySelector<HTMLDivElement>('[data-train-index="0"]')!.click();
    expect(state.selectedTrain?.trainId).toBe("SRT-101");

    container.querySelector<HTMLDivElement>('[data-train-index="1"]')!.click();
    expect(state.selectedTrain?.trainId).toBe("SRT-103");

    container.querySelector<HTMLDivElement>('[data-train-index="1"]')!.click();
    expect(state.selectedTrain?.trainId).toBe("SRT-101");
  });

  it("sets selectedTrain to null when all deselected", () => {
    const state = createInitialState();
    state.departure = "수서";
    state.arrival = "부산";
    state.trains = [makeTrain("SRT-101", "SRT 101", "06:00", "08:30")];
    state.selectedTrains = [state.trains[0]];
    state.selectedTrain = state.trains[0];
    const router = createMockRouter();

    renderTrainSelectPage(container, state, router);
    container.querySelector<HTMLDivElement>('[data-train-index="0"]')!.click();
    expect(state.selectedTrain).toBeNull();
  });
});

describe("macro flow wording", () => {
  let container: HTMLElement;

  beforeEach(() => {
    document.body.innerHTML = "";
    container = document.createElement("div");
    document.body.appendChild(container);
  });

  it("uses attempt/result labels in the step indicator model", () => {
    expect(FLOW_LABELS.payment).toBe("시도");
    expect(FLOW_LABELS.confirmation).toBe("결과");
  });

  it("renders run-attempt copy instead of checkout copy", () => {
    const state = createInitialState();
    state.departure = "수서";
    state.arrival = "부산";
    state.selectedTrains = [makeTrain("SRT-101", "SRT 101", "06:00", "08:30")];
    const router = createMockRouter();

    renderPage(container, "payment", state, router);

    expect(container.querySelector(".page-title")?.textContent).toBe("예약 시도");
    expect(container.querySelector("#confirm-payment")?.textContent).toBe("시도 시작");
  });

  it("displays candidate list on payment page", () => {
    const state = createInitialState();
    state.departure = "수서";
    state.arrival = "부산";
    state.selectedTrains = [
      makeTrain("SRT-101", "SRT 101", "06:00", "08:30"),
      makeTrain("SRT-103", "SRT 103", "07:00", "09:30"),
    ];
    const router = createMockRouter();

    renderPaymentPage(container, state, router);

    expect(container.querySelector(".candidate-list__title")!.textContent).toContain("2개");
    expect(container.querySelectorAll(".candidate-item")).toHaveLength(2);
  });

  it("renders result-focused completion page title", () => {
    const state = createInitialState();
    state.reservationId = "RSV-001";
    const router = createMockRouter();

    renderPage(container, "confirmation", state, router);

    expect(container.querySelector(".page-title")?.textContent).toBe("실행 결과");
  });
});

function makeSearchPayload(trains: TrainPayload[]) {
  return {
    success: true,
    payload: { requestId: "req-1", trains },
    state: {},
  };
}

function makeReservePayload(id: string, status: string, actions: string[]) {
  return {
    success: true,
    payload: { reservationId: id, details: "ok", status, availableActions: actions },
    state: {},
  };
}

function makePaymentRouter(navigateTo: ReturnType<typeof vi.fn>): FlowRouter {
  return {
    getCurrentStep: () => "payment",
    navigateTo,
    canNavigateTo: () => true,
    onStepChange: () => {},
    getStepIndex: () => 3,
    destroy: () => {},
  };
}

describe("macro command wiring", () => {
  let container: HTMLElement;

  beforeEach(() => {
    document.body.innerHTML = "";
    container = document.createElement("div");
    document.body.appendChild(container);
  });

  afterEach(() => {
    delete (globalThis as TauriInternalsGlobal).__TAURI_INTERNALS__;
    delete (window as unknown as TauriInternalsGlobal).__TAURI_INTERNALS__;
    vi.restoreAllMocks();
  });

  it("calls search command and maps payload trains (search page)", async () => {
    const navigateTo = vi.fn();
    const router: FlowRouter = {
      getCurrentStep: () => "search",
      navigateTo,
      canNavigateTo: () => true,
      onStepChange: () => {},
      getStepIndex: () => 1,
      destroy: () => {},
    };

    const state = createInitialState();
    const invoke = vi.fn().mockResolvedValue(
      makeSearchPayload([makeTrain("SRT-401", "SRT 401", "06:10", "08:40")])
    );
    setTauriInvoke(invoke);

    renderSearchPage(container, state, router);

    container.querySelector<HTMLInputElement>("#departure")!.value = "수서";
    container.querySelector<HTMLInputElement>("#arrival")!.value = "부산";
    container.querySelector<HTMLInputElement>("#date")!.value = "2026-03-01";
    container.querySelector<HTMLInputElement>("#time")!.value = "06:00";
    container.querySelector<HTMLButtonElement>("#search-submit")!.click();

    await vi.waitFor(() => {
      expect(invoke).toHaveBeenCalledTimes(1);
      expect(state.trains).toHaveLength(1);
      expect(navigateTo).toHaveBeenCalledWith("train-select");
    });

    expect(invoke).toHaveBeenCalledWith("search", {
      request: {
        provider: "srt",
        departure: "수서",
        arrival: "부산",
        date: "2026-03-01",
        time: "06:00",
        passengerCount: 1,
      },
    });
    expect(state.trains[0].trainId).toBe("SRT-401");
  });

  it("macro loop searches then reserves first available candidate", async () => {
    const navigateTo = vi.fn();
    const router = makePaymentRouter(navigateTo);

    const state = createInitialState();
    state.departure = "수서";
    state.arrival = "부산";
    state.selectedTrains = [
      makeTrain("SRT-101", "SRT 101", "06:00", "08:30"),
      makeTrain("SRT-103", "SRT 103", "07:00", "09:30"),
    ];

    const invoke = vi.fn().mockImplementation((cmd: string) => {
      if (cmd === "search") {
        return Promise.resolve(makeSearchPayload([
          makeTrain("SRT-101", "SRT 101", "06:00", "08:30"),
          makeTrain("SRT-103", "SRT 103", "07:00", "09:30"),
        ]));
      }
      return Promise.resolve(makeReservePayload("RSV-CMD-001", "waiting", ["pay", "cancel"]));
    });
    setTauriInvoke(invoke);

    renderPaymentPage(container, state, router, { retryDelayMs: 0 });
    container.querySelector<HTMLButtonElement>("#confirm-payment")!.click();

    await vi.waitFor(() => {
      expect(navigateTo).toHaveBeenCalledWith("confirmation");
    });

    const searchCalls = invoke.mock.calls.filter((c: string[]) => c[0] === "search");
    const reserveCalls = invoke.mock.calls.filter((c: string[]) => c[0] === "reserve");
    expect(searchCalls).toHaveLength(1);
    expect(reserveCalls).toHaveLength(1);
    expect(state.reservationId).toBe("RSV-CMD-001");
    expect(state.selectedTrain?.trainId).toBe("SRT-101");
    expect(state.reservationDetail?.status).toBe("waiting");
    expect(state.macroResults).toHaveLength(1);
    expect(state.macroResults[0].status).toBe("success");
  });

  it("macro loop re-searches on second cycle when first has no seats", async () => {
    const navigateTo = vi.fn();
    const router = makePaymentRouter(navigateTo);

    const state = createInitialState();
    state.departure = "수서";
    state.arrival = "부산";
    state.selectedTrains = [makeTrain("SRT-101", "SRT 101", "06:00", "08:30")];

    let searchCount = 0;
    const invoke = vi.fn().mockImplementation((cmd: string) => {
      if (cmd === "search") {
        searchCount++;
        if (searchCount === 1) {
          return Promise.resolve(makeSearchPayload([
            makeTrain("SRT-101", "SRT 101", "06:00", "08:30", false, false),
          ]));
        }
        return Promise.resolve(makeSearchPayload([
          makeTrain("SRT-101", "SRT 101", "06:00", "08:30", true),
        ]));
      }
      return Promise.resolve(makeReservePayload("RSV-CYCLE2", "unpaid", ["pay", "cancel"]));
    });
    setTauriInvoke(invoke);

    renderPaymentPage(container, state, router, { retryDelayMs: 0 });
    container.querySelector<HTMLButtonElement>("#confirm-payment")!.click();

    await vi.waitFor(() => {
      expect(navigateTo).toHaveBeenCalledWith("confirmation");
    });

    const searchCalls = invoke.mock.calls.filter((c: string[]) => c[0] === "search");
    const reserveCalls = invoke.mock.calls.filter((c: string[]) => c[0] === "reserve");
    expect(searchCalls).toHaveLength(2);
    expect(reserveCalls).toHaveLength(1);
    expect(state.reservationId).toBe("RSV-CYCLE2");
  });

  it("macro loop skips unreservable candidate and reserves next in same cycle", async () => {
    const navigateTo = vi.fn();
    const router = makePaymentRouter(navigateTo);

    const state = createInitialState();
    state.departure = "수서";
    state.arrival = "부산";
    state.selectedTrains = [
      makeTrain("SRT-101", "SRT 101", "06:00", "08:30"),
      makeTrain("SRT-103", "SRT 103", "07:00", "09:30"),
    ];

    const invoke = vi.fn().mockImplementation((cmd: string) => {
      if (cmd === "search") {
        return Promise.resolve(makeSearchPayload([
          makeTrain("SRT-101", "SRT 101", "06:00", "08:30", false, false),
          makeTrain("SRT-103", "SRT 103", "07:00", "09:30", true),
        ]));
      }
      return Promise.resolve(makeReservePayload("RSV-SKIP", "unpaid", ["pay", "cancel"]));
    });
    setTauriInvoke(invoke);

    renderPaymentPage(container, state, router, { retryDelayMs: 0 });
    container.querySelector<HTMLButtonElement>("#confirm-payment")!.click();

    await vi.waitFor(() => {
      expect(navigateTo).toHaveBeenCalledWith("confirmation");
    });

    const reserveCalls = invoke.mock.calls.filter((c: string[]) => c[0] === "reserve");
    expect(reserveCalls).toHaveLength(1);
    expect(reserveCalls[0][1]).toEqual({
      request: { provider: "srt", trainId: "SRT-103", passengerCount: 1 },
    });
    expect(state.selectedTrain?.trainId).toBe("SRT-103");
  });

  it("macro loop retries after reserve error and succeeds on next cycle", async () => {
    const navigateTo = vi.fn();
    const router = makePaymentRouter(navigateTo);

    const state = createInitialState();
    state.departure = "수서";
    state.arrival = "부산";
    state.selectedTrains = [makeTrain("SRT-101", "SRT 101", "06:00", "08:30")];

    let reserveCount = 0;
    const invoke = vi.fn().mockImplementation((cmd: string) => {
      if (cmd === "search") {
        return Promise.resolve(makeSearchPayload([
          makeTrain("SRT-101", "SRT 101", "06:00", "08:30"),
        ]));
      }
      reserveCount++;
      if (reserveCount === 1) {
        return Promise.reject({
          kind: "provider",
          code: "provider.reserve_failed",
          message: "좌석 없음",
          retryable: true,
        });
      }
      return Promise.resolve(makeReservePayload("RSV-RETRY", "unpaid", ["pay", "cancel"]));
    });
    setTauriInvoke(invoke);

    renderPaymentPage(container, state, router, { retryDelayMs: 0 });
    container.querySelector<HTMLButtonElement>("#confirm-payment")!.click();

    await vi.waitFor(() => {
      expect(navigateTo).toHaveBeenCalledWith("confirmation");
    });

    const searchCalls = invoke.mock.calls.filter((c: string[]) => c[0] === "search");
    const reserveCalls = invoke.mock.calls.filter((c: string[]) => c[0] === "reserve");
    expect(searchCalls.length).toBeGreaterThanOrEqual(2);
    expect(reserveCalls).toHaveLength(2);
    expect(state.reservationId).toBe("RSV-RETRY");
    expect(state.macroResults.filter((r) => r.status === "failed")).toHaveLength(1);
    expect(state.macroResults.filter((r) => r.status === "success")).toHaveLength(1);
  });

  it("stop button exits macro loop without navigation", async () => {
    const navigateTo = vi.fn();
    const router = makePaymentRouter(navigateTo);

    const state = createInitialState();
    state.departure = "수서";
    state.arrival = "부산";
    state.selectedTrains = [makeTrain("SRT-101", "SRT 101", "06:00", "08:30")];

    let searchResolve: ((v: unknown) => void) | null = null;
    const invoke = vi.fn().mockImplementation((cmd: string) => {
      if (cmd === "search") {
        return new Promise((resolve) => { searchResolve = resolve; });
      }
      return Promise.reject(new Error("unexpected"));
    });
    setTauriInvoke(invoke);

    renderPaymentPage(container, state, router, { retryDelayMs: 0 });
    container.querySelector<HTMLButtonElement>("#confirm-payment")!.click();

    await vi.waitFor(() => { expect(searchResolve).not.toBeNull(); });

    container.querySelector<HTMLButtonElement>("#macro-stop")!.click();

    searchResolve!(makeSearchPayload([makeTrain("SRT-101", "SRT 101", "06:00", "08:30")]));
    await vi.waitFor(() => {
      expect(container.querySelector<HTMLButtonElement>("#confirm-payment")!.classList.contains("hidden")).toBe(false);
    });

    expect(navigateTo).not.toHaveBeenCalled();
    expect(state.reservationId).toBeNull();
    const errorBox = container.querySelector<HTMLDivElement>("#payment-error")!;
    expect(errorBox.textContent).toContain("중지");
  });

  it("surfaces non-bridge search errors and stays on search page", async () => {
    const navigateTo = vi.fn();
    const router: FlowRouter = {
      getCurrentStep: () => "search",
      navigateTo,
      canNavigateTo: () => true,
      onStepChange: () => {},
      getStepIndex: () => 1,
      destroy: () => {},
    };

    const state = createInitialState();
    const invoke = vi.fn().mockRejectedValue({
      kind: "provider",
      code: "provider.search_failed",
      message: "검색 요청 실패",
      retryable: true,
    });
    setTauriInvoke(invoke);

    renderSearchPage(container, state, router);
    container.querySelector<HTMLInputElement>("#departure")!.value = "수서";
    container.querySelector<HTMLInputElement>("#arrival")!.value = "부산";
    container.querySelector<HTMLInputElement>("#date")!.value = "2026-03-01";
    container.querySelector<HTMLInputElement>("#time")!.value = "06:00";
    container.querySelector<HTMLButtonElement>("#search-submit")!.click();

    await vi.waitFor(() => {
      expect(invoke).toHaveBeenCalledTimes(1);
      expect(container.querySelector<HTMLDivElement>("#search-error")?.textContent).toContain("검색 요청 실패");
      expect(container.querySelector<HTMLDivElement>("#search-error")?.classList.contains("hidden")).toBe(false);
    });

    expect(state.trains).toHaveLength(0);
    expect(navigateTo).not.toHaveBeenCalled();
  });

  it("keeps deterministic fallback behavior when bridge is unavailable", async () => {
    const searchNavigateTo = vi.fn();
    const searchRouter: FlowRouter = {
      getCurrentStep: () => "search",
      navigateTo: searchNavigateTo,
      canNavigateTo: () => true,
      onStepChange: () => {},
      getStepIndex: () => 1,
      destroy: () => {},
    };

    const searchState = createInitialState();
    renderSearchPage(container, searchState, searchRouter);
    container.querySelector<HTMLInputElement>("#departure")!.value = "수서";
    container.querySelector<HTMLInputElement>("#arrival")!.value = "부산";
    container.querySelector<HTMLInputElement>("#date")!.value = "2026-03-01";
    container.querySelector<HTMLInputElement>("#time")!.value = "06:00";
    container.querySelector<HTMLButtonElement>("#search-submit")!.click();

    await Promise.resolve();
    await Promise.resolve();

    expect(searchState.trains).toHaveLength(4);
    expect(searchState.trains[0].trainId).toBe("SRT-101");
    expect(searchNavigateTo).toHaveBeenCalledWith("train-select");

    const reserveNavigateTo = vi.fn();
    const reserveRouter = makePaymentRouter(reserveNavigateTo);

    const reserveState = createInitialState();
    reserveState.departure = "수서";
    reserveState.arrival = "부산";
    reserveState.selectedTrains = [makeTrain("SRT-101", "SRT 101", "06:00", "08:30")];

    renderPaymentPage(container, reserveState, reserveRouter, { retryDelayMs: 0 });
    container.querySelector<HTMLButtonElement>("#confirm-payment")!.click();

    await vi.waitFor(() => {
      expect(reserveNavigateTo).toHaveBeenCalledWith("confirmation");
    });

    expect(reserveState.reservationId).toBe("RSV-OFFLINE-001");
    expect(reserveState.selectedTrain?.trainId).toBe("SRT-101");
    expect(reserveState.reservationDetail?.availableActions).toEqual(["pay", "cancel"]);
  });
});
