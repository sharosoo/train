/* ── Tauri Command Bridge Adapter ─────────────────────────── */
/* Thin adapter so UI never calls `invoke` directly.
   In test/dev without Tauri, falls back to mock stubs. */

import type {
  CommandEnvelope,
  SearchCommandPayload,
  SearchCommandRequest,
  ReserveCommandRequest,
  ReservationCommandPayload,
  UiCommandError,
  LoginSettings,
  CardSettings,
  TelegramSettings,
  StationPresets,
  ReservationOptionSettings,
} from "./types";

type InvokeFn = <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;

function getTauriInvoke(): InvokeFn | null {
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const w = globalThis as any;
  if (w.__TAURI_INTERNALS__?.invoke) {
    return w.__TAURI_INTERNALS__.invoke as InvokeFn;
  }
  return null;
}

/* ── Search ─── */

export async function invokeSearch(
  request: SearchCommandRequest
): Promise<CommandEnvelope<SearchCommandPayload>> {
  const invoke = getTauriInvoke();
  if (!invoke) {
    throw makeBridgeUnavailableError();
  }
  return invoke<CommandEnvelope<SearchCommandPayload>>("search", { request });
}

export async function invokeReserve(
  request: ReserveCommandRequest
): Promise<CommandEnvelope<ReservationCommandPayload>> {
  const invoke = getTauriInvoke();
  if (!invoke) throw makeBridgeUnavailableError();
  return invoke<CommandEnvelope<ReservationCommandPayload>>("reserve", { request });
}

/* ── Reservation Actions ─── */

export async function invokePay(
  provider: string,
  reservationId: string,
  cardReference: string
): Promise<CommandEnvelope<ReservationCommandPayload>> {
  const invoke = getTauriInvoke();
  if (!invoke) throw makeBridgeUnavailableError();
  return invoke<CommandEnvelope<ReservationCommandPayload>>("pay", {
    request: { provider, reservationId, cardReference },
  });
}

export async function invokeCancel(
  provider: string,
  reservationId: string
): Promise<CommandEnvelope<ReservationCommandPayload>> {
  const invoke = getTauriInvoke();
  if (!invoke) throw makeBridgeUnavailableError();
  return invoke<CommandEnvelope<ReservationCommandPayload>>("cancel", {
    request: { provider, reservationId },
  });
}

export async function invokeRefund(
  provider: string,
  reservationId: string
): Promise<CommandEnvelope<ReservationCommandPayload>> {
  const invoke = getTauriInvoke();
  if (!invoke) throw makeBridgeUnavailableError();
  return invoke<CommandEnvelope<ReservationCommandPayload>>("refund", {
    request: { provider, reservationId },
  });
}

/* ── Settings: Login Credentials ─── */

export async function invokeSaveLogin(
  settings: LoginSettings
): Promise<CommandEnvelope<{ saved: boolean }>> {
  const invoke = getTauriInvoke();
  if (!invoke) throw makeBridgeUnavailableError();
  return invoke("save_login", { settings });
}

export async function invokeLoadLogin(
  provider: string
): Promise<CommandEnvelope<LoginSettings | null>> {
  const invoke = getTauriInvoke();
  if (!invoke) throw makeBridgeUnavailableError();
  return invoke("load_login", { provider });
}

/* ── Settings: Card ─── */

export async function invokeSaveCard(
  settings: CardSettings
): Promise<CommandEnvelope<{ saved: boolean }>> {
  const invoke = getTauriInvoke();
  if (!invoke) throw makeBridgeUnavailableError();
  return invoke("save_card", { settings });
}

export async function invokeLoadCard(): Promise<
  CommandEnvelope<CardSettings | null>
> {
  const invoke = getTauriInvoke();
  if (!invoke) throw makeBridgeUnavailableError();
  return invoke("load_card", {});
}

/* ── Settings: Telegram ─── */

export async function invokeSaveTelegram(
  settings: TelegramSettings
): Promise<CommandEnvelope<{ saved: boolean }>> {
  const invoke = getTauriInvoke();
  if (!invoke) throw makeBridgeUnavailableError();
  return invoke("save_telegram", { settings });
}

export async function invokeLoadTelegram(): Promise<
  CommandEnvelope<TelegramSettings | null>
> {
  const invoke = getTauriInvoke();
  if (!invoke) throw makeBridgeUnavailableError();
  return invoke("load_telegram", {});
}

/* ── Settings: Station Presets ─── */

export async function invokeSaveStationPresets(
  settings: StationPresets
): Promise<CommandEnvelope<{ saved: boolean }>> {
  const invoke = getTauriInvoke();
  if (!invoke) throw makeBridgeUnavailableError();
  return invoke("save_station_presets", { settings });
}

export async function invokeLoadStationPresets(
  provider: string
): Promise<CommandEnvelope<StationPresets | null>> {
  const invoke = getTauriInvoke();
  if (!invoke) throw makeBridgeUnavailableError();
  return invoke("load_station_presets", { provider });
}

/* ── Settings: Reservation Options ─── */

export async function invokeSaveReservationOptions(
  settings: ReservationOptionSettings
): Promise<CommandEnvelope<{ saved: boolean }>> {
  const invoke = getTauriInvoke();
  if (!invoke) throw makeBridgeUnavailableError();
  return invoke("save_reservation_options", { settings });
}

export async function invokeLoadReservationOptions(): Promise<
  CommandEnvelope<ReservationOptionSettings | null>
> {
  const invoke = getTauriInvoke();
  if (!invoke) throw makeBridgeUnavailableError();
  return invoke("load_reservation_options", {});
}

/* ── Helpers ─── */

function makeBridgeUnavailableError(): UiCommandError {
  return {
    kind: "internal",
    code: "bridge.unavailable",
    message: "Tauri 런타임에 연결할 수 없습니다",
    retryable: false,
  };
}
