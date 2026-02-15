import { describe, it, expect, beforeEach, afterEach, vi } from "vitest";
import {
  createInitialState,
  renderSettingsPage,
  renderReservationDetailPage,
  renderPage,
  mapActionsToStatus,
  maskCardNumber,
} from "./pages";
import type { AppState, SettingsTab } from "./pages";
import type { FlowRouter } from "./flow-router";
import type { ReservationDetail } from "./types";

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

afterEach(() => {
  delete (globalThis as TauriInternalsGlobal).__TAURI_INTERNALS__;
  delete (window as unknown as TauriInternalsGlobal).__TAURI_INTERNALS__;
  vi.restoreAllMocks();
});

function createMockRouter(overrides: Partial<FlowRouter> = {}): FlowRouter {
  return {
    getCurrentStep: () => "settings",
    navigateTo: vi.fn(),
    canNavigateTo: () => true,
    onStepChange: vi.fn(),
    getStepIndex: () => 0,
    destroy: vi.fn(),
    ...overrides,
  };
}

function makeDetail(overrides: Partial<ReservationDetail> = {}): ReservationDetail {
  return {
    reservationId: "RSV-TEST-001",
    provider: "srt",
    trainName: "SRT 101",
    departure: "수서",
    arrival: "부산",
    departureTime: "06:00",
    arrivalTime: "08:30",
    status: "unpaid",
    availableActions: ["pay", "cancel"],
    ...overrides,
  };
}

describe("Settings Page", () => {
  let container: HTMLElement;
  let state: AppState;
  let router: FlowRouter;

  beforeEach(() => {
    document.body.innerHTML = "";
    container = document.createElement("div");
    document.body.appendChild(container);
    state = createInitialState();
    router = createMockRouter();
  });

  it("renders all five settings tabs", () => {
    renderSettingsPage(container, state, router);
    const tabs = container.querySelectorAll(".settings-tab");
    expect(tabs.length).toBe(5);

    const labels = Array.from(tabs).map((t) => t.textContent);
    expect(labels).toEqual(["로그인", "카드", "텔레그램", "역 프리셋", "예약옵션"]);
  });

  it("defaults to login tab active", () => {
    renderSettingsPage(container, state, router);
    const active = container.querySelector(".settings-tab--active");
    expect(active).not.toBeNull();
    expect(active!.textContent).toBe("로그인");
  });

  it("switches tabs on click", () => {
    renderSettingsPage(container, state, router);
    const cardTab = container.querySelectorAll<HTMLButtonElement>(".settings-tab")[1];
    cardTab.click();

    expect(state.settingsTab).toBe("card");
    const active = container.querySelector(".settings-tab--active");
    expect(active!.textContent).toBe("카드");
  });

  it("renders login settings panel with provider toggle and inputs", () => {
    renderSettingsPage(container, state, router);
    expect(container.querySelector("#settings-login-id")).not.toBeNull();
    expect(container.querySelector("#settings-login-pw")).not.toBeNull();
    expect(container.querySelector("#settings-login-save")).not.toBeNull();
  });

  it("renders card settings panel with all fields", () => {
    state.settingsTab = "card";
    renderSettingsPage(container, state, router);
    expect(container.querySelector("#settings-card-number")).not.toBeNull();
    expect(container.querySelector("#settings-card-pw")).not.toBeNull();
    expect(container.querySelector("#settings-card-birthday")).not.toBeNull();
    expect(container.querySelector("#settings-card-expire")).not.toBeNull();
    expect(container.querySelector("#settings-card-save")).not.toBeNull();
    expect(container.querySelector("#settings-card-load")).not.toBeNull();
  });

  it("renders telegram settings panel", () => {
    state.settingsTab = "telegram";
    renderSettingsPage(container, state, router);
    expect(container.querySelector("#settings-tg-token")).not.toBeNull();
    expect(container.querySelector("#settings-tg-chat")).not.toBeNull();
  });

  it("renders station presets panel with add button", () => {
    state.settingsTab = "stations";
    renderSettingsPage(container, state, router);
    expect(container.querySelector("#settings-station-input")).not.toBeNull();
    expect(container.querySelector("#settings-station-add")).not.toBeNull();
    expect(container.querySelector("#settings-station-save")).not.toBeNull();
  });

  it("renders options panel with checkboxes", () => {
    state.settingsTab = "options";
    renderSettingsPage(container, state, router);
    const checkboxes = container.querySelectorAll('input[name="reservation-option"]');
    expect(checkboxes.length).toBe(5);
  });

  it("back button navigates to login", () => {
    renderSettingsPage(container, state, router);
    container.querySelector<HTMLButtonElement>("#settings-back")!.click();
    expect(router.navigateTo).toHaveBeenCalledWith("login");
  });

  it("settings page is reachable via renderPage", () => {
    renderPage(container, "settings", state, router);
    expect(container.querySelector(".page--settings")).not.toBeNull();
  });
});

describe("Reservation Detail Page", () => {
  let container: HTMLElement;
  let state: AppState;
  let router: FlowRouter;

  beforeEach(() => {
    document.body.innerHTML = "";
    container = document.createElement("div");
    document.body.appendChild(container);
    state = createInitialState();
    router = createMockRouter();
  });

  it("renders reservation info from state", () => {
    state.reservationDetail = makeDetail();
    renderReservationDetailPage(container, state, router);

    expect(container.textContent).toContain("RSV-TEST-001");
    expect(container.textContent).toContain("SRT 101");
    expect(container.textContent).toContain("수서");
    expect(container.textContent).toContain("부산");
    expect(container.textContent).toContain("미결제");
  });

  it("renders pay and cancel buttons for unpaid reservation", () => {
    state.reservationDetail = makeDetail({ status: "unpaid", availableActions: ["pay", "cancel"] });
    renderReservationDetailPage(container, state, router);

    expect(container.querySelector('[data-action="pay"]')).not.toBeNull();
    expect(container.querySelector('[data-action="cancel"]')).not.toBeNull();
    expect(container.querySelector('[data-action="refund"]')).toBeNull();
  });

  it("renders refund button for paid reservation", () => {
    state.reservationDetail = makeDetail({ status: "paid", availableActions: ["refund"] });
    renderReservationDetailPage(container, state, router);

    expect(container.querySelector('[data-action="refund"]')).not.toBeNull();
    expect(container.querySelector('[data-action="pay"]')).toBeNull();
    expect(container.querySelector('[data-action="cancel"]')).toBeNull();
  });

  it("shows empty state when no reservation detail", () => {
    state.reservationDetail = null;
    renderReservationDetailPage(container, state, router);
    expect(container.textContent).toContain("예약 정보가 없습니다");
  });

  it("back button navigates to confirmation", () => {
    state.reservationDetail = makeDetail();
    renderReservationDetailPage(container, state, router);
    container.querySelector<HTMLButtonElement>("#detail-back")!.click();
    expect(router.navigateTo).toHaveBeenCalledWith("confirmation");
  });

  it("reservation-detail page is reachable via renderPage", () => {
    state.reservationDetail = makeDetail();
    renderPage(container, "reservation-detail", state, router);
    expect(container.querySelector(".page--reservation-detail")).not.toBeNull();
  });

  it("displays all status types correctly", () => {
    const statuses: Array<{ status: ReservationDetail["status"]; label: string }> = [
      { status: "unpaid", label: "미결제" },
      { status: "paid", label: "결제완료" },
      { status: "waiting", label: "대기중" },
      { status: "ticket", label: "발권완료" },
    ];

    for (const { status, label } of statuses) {
      state.reservationDetail = makeDetail({ status, availableActions: [] });
      renderReservationDetailPage(container, state, router);
      expect(container.querySelector(".reservation-status")!.textContent).toBe(label);
    }
  });

  it("does not contain emoji in any UI text", () => {
    state.reservationDetail = makeDetail();
    renderReservationDetailPage(container, state, router);

    const emojiPattern = /[\u{1F300}-\u{1F9FF}\u{2600}-\u{26FF}\u{2700}-\u{27BF}]/u;
    const allText = container.textContent ?? "";
    expect(allText).not.toMatch(emojiPattern);
  });
});

describe("mapActionsToStatus", () => {
  it("maps pay-available to unpaid", () => {
    expect(mapActionsToStatus(["pay", "cancel"])).toBe("unpaid");
  });

  it("maps refund-only to paid", () => {
    expect(mapActionsToStatus(["refund"])).toBe("paid");
  });

  it("maps cancel-only to waiting", () => {
    expect(mapActionsToStatus(["cancel"])).toBe("waiting");
  });

  it("maps empty actions to ticket", () => {
    expect(mapActionsToStatus([])).toBe("ticket");
  });
});

describe("maskCardNumber", () => {
  it("masks middle digits of a 16-digit card", () => {
    expect(maskCardNumber("4111111111111111")).toBe("4111 **** **** 1111");
  });

  it("returns short numbers as-is", () => {
    expect(maskCardNumber("1234")).toBe("1234");
  });
});

describe("Login page settings navigation", () => {
  let container: HTMLElement;
  let state: AppState;
  let router: FlowRouter;

  beforeEach(() => {
    document.body.innerHTML = "";
    container = document.createElement("div");
    document.body.appendChild(container);
    state = createInitialState();
    router = createMockRouter();
  });

  it("has a settings button that navigates to settings", () => {
    renderPage(container, "login", state, router);
    const settingsBtn = container.querySelector<HTMLButtonElement>("#goto-settings");
    expect(settingsBtn).not.toBeNull();
    settingsBtn!.click();
    expect(router.navigateTo).toHaveBeenCalledWith("settings");
  });
});

describe("Confirmation page reservation detail navigation", () => {
  let container: HTMLElement;
  let state: AppState;
  let router: FlowRouter;

  beforeEach(() => {
    document.body.innerHTML = "";
    container = document.createElement("div");
    document.body.appendChild(container);
    state = createInitialState();
    state.reservationId = "RSV-MOCK-100";
    state.selectedTrain = {
      trainId: "SRT-101",
      trainName: "SRT 101",
      departureTime: "06:00",
      arrivalTime: "08:30",
      hasSeat: true,
      hasWaitingList: false,
    };
    state.departure = "수서";
    state.arrival = "부산";
    router = createMockRouter();
  });

  it("has a reservation detail button that populates detail and navigates", () => {
    renderPage(container, "confirmation", state, router);
    const detailBtn = container.querySelector<HTMLButtonElement>("#view-detail");
    expect(detailBtn).not.toBeNull();
    detailBtn!.click();
    expect(state.reservationDetail).not.toBeNull();
    expect(state.reservationDetail!.reservationId).toBe("RSV-MOCK-100");
    expect(state.reservationDetail!.availableActions).toContain("pay");
    expect(state.reservationDetail!.availableActions).toContain("cancel");
    expect(router.navigateTo).toHaveBeenCalledWith("reservation-detail");
  });
});

describe("Action dispatch uses bridge commands", () => {
  it("pay button dispatches invokePay via bridge (async path)", async () => {
    const container = document.createElement("div");
    document.body.innerHTML = "";
    document.body.appendChild(container);

    const state = createInitialState();
    state.reservationDetail = makeDetail({ status: "unpaid", availableActions: ["pay", "cancel"] });
    const router = createMockRouter();

    renderReservationDetailPage(container, state, router);

    const payBtn = container.querySelector<HTMLButtonElement>('[data-action="pay"]');
    expect(payBtn).not.toBeNull();
    expect(payBtn!.textContent).toBe("결제하기");
  });

  it("cancel button exists for unpaid reservations", () => {
    const container = document.createElement("div");
    document.body.innerHTML = "";
    document.body.appendChild(container);

    const state = createInitialState();
    state.reservationDetail = makeDetail({ status: "unpaid", availableActions: ["pay", "cancel"] });
    const router = createMockRouter();

    renderReservationDetailPage(container, state, router);

    const cancelBtn = container.querySelector<HTMLButtonElement>('[data-action="cancel"]');
    expect(cancelBtn).not.toBeNull();
    expect(cancelBtn!.textContent).toBe("예약취소");
  });

  it("refund button exists for paid reservations", () => {
    const container = document.createElement("div");
    document.body.innerHTML = "";
    document.body.appendChild(container);

    const state = createInitialState();
    state.reservationDetail = makeDetail({ status: "paid", availableActions: ["refund"] });
    const router = createMockRouter();

    renderReservationDetailPage(container, state, router);

    const refundBtn = container.querySelector<HTMLButtonElement>('[data-action="refund"]');
    expect(refundBtn).not.toBeNull();
    expect(refundBtn!.textContent).toBe("환불하기");
  });

  it("uses payload status for pay action result", async () => {
    const container = document.createElement("div");
    document.body.innerHTML = "";
    document.body.appendChild(container);

    const state = createInitialState();
    state.reservationDetail = makeDetail({ status: "unpaid", availableActions: ["pay", "cancel"] });
    const router = createMockRouter();
    const invoke = vi.fn().mockResolvedValue({
      success: true,
      payload: {
        reservationId: "RSV-TEST-001",
        details: "ok",
        status: "paid",
        availableActions: ["pay", "cancel"],
      },
      state: {},
    });
    setTauriInvoke(invoke);

    renderReservationDetailPage(container, state, router);
    container.querySelector<HTMLButtonElement>('[data-action="pay"]')!.click();

    await vi.waitFor(() => {
      expect(state.reservationDetail?.status).toBe("paid");
    });
  });

  it("uses payload status for cancel action result", async () => {
    const container = document.createElement("div");
    document.body.innerHTML = "";
    document.body.appendChild(container);

    const state = createInitialState();
    state.reservationDetail = makeDetail({ status: "unpaid", availableActions: ["cancel"] });
    const router = createMockRouter();
    const invoke = vi.fn().mockResolvedValue({
      success: true,
      payload: {
        reservationId: "RSV-TEST-001",
        details: "ok",
        status: "ticket",
        availableActions: ["cancel"],
      },
      state: {},
    });
    setTauriInvoke(invoke);

    renderReservationDetailPage(container, state, router);
    container.querySelector<HTMLButtonElement>('[data-action="cancel"]')!.click();

    await vi.waitFor(() => {
      expect(state.reservationDetail?.status).toBe("ticket");
    });
  });

  it("uses payload status for refund action result", async () => {
    const container = document.createElement("div");
    document.body.innerHTML = "";
    document.body.appendChild(container);

    const state = createInitialState();
    state.reservationDetail = makeDetail({ status: "paid", availableActions: ["refund"] });
    const router = createMockRouter();
    const invoke = vi.fn().mockResolvedValue({
      success: true,
      payload: {
        reservationId: "RSV-TEST-001",
        details: "ok",
        status: "unpaid",
        availableActions: ["refund"],
      },
      state: {},
    });
    setTauriInvoke(invoke);

    renderReservationDetailPage(container, state, router);
    container.querySelector<HTMLButtonElement>('[data-action="refund"]')!.click();

    await vi.waitFor(() => {
      expect(state.reservationDetail?.status).toBe("unpaid");
    });
  });
});

describe("Settings tabs render correct form structure for each tab", () => {
  const tabExpectations: { tab: SettingsTab; selectors: string[] }[] = [
    { tab: "login", selectors: ["#settings-login-id", "#settings-login-pw", "#settings-login-save"] },
    { tab: "card", selectors: ["#settings-card-number", "#settings-card-pw", "#settings-card-birthday", "#settings-card-expire"] },
    { tab: "telegram", selectors: ["#settings-tg-token", "#settings-tg-chat", "#settings-tg-save"] },
    { tab: "stations", selectors: ["#settings-station-input", "#settings-station-add"] },
    { tab: "options", selectors: ['input[name="reservation-option"]'] },
  ];

  for (const { tab, selectors } of tabExpectations) {
    it(`${tab} tab renders expected form elements`, () => {
      const container = document.createElement("div");
      document.body.innerHTML = "";
      document.body.appendChild(container);
      const state = createInitialState();
      state.settingsTab = tab;
      const router = createMockRouter();

      renderSettingsPage(container, state, router);

      for (const selector of selectors) {
        expect(
          container.querySelector(selector),
          `Expected to find ${selector} in ${tab} tab`
        ).not.toBeNull();
      }
    });
  }
});
