/* ── Provider & Command Types ─────────────────────────────── */

export type Provider = "srt" | "ktx";

export interface StationEntry {
  name: string;
  provider: Provider;
}

export interface SearchCommandRequest {
  provider: Provider;
  departure: string;
  arrival: string;
  date: string;
  time: string;
  passengerCount: number;
}

export interface TrainPayload {
  trainId: string;
  trainName: string;
  departureTime: string;
  arrivalTime: string;
  hasSeat: boolean;
  hasWaitingList: boolean;
}

export interface SearchCommandPayload {
  requestId: string;
  trains: TrainPayload[];
}

export interface ReserveCommandRequest {
  provider: Provider;
  trainId: string;
  passengerCount: number;
}

export type ReservationActionView = "pay" | "cancel" | "refund";

export interface ReservationCommandPayload {
  reservationId: string;
  details: string;
  status: ReservationStatus;
  availableActions: ReservationActionView[];
}

export interface MacroRunResult {
  trainId: string;
  trainName: string;
  reservationId: string | null;
  status: "success" | "failed";
  message: string;
  availableActions: ReservationActionView[];
}

export type ProgressState = "idle" | "inFlight" | "succeeded" | "failed";

export interface SessionState {
  provider: Provider;
  isLoggedIn: boolean;
  membershipNumber: string | null;
  displayName: string | null;
  phoneNumber: string | null;
}

export interface SearchProgressState {
  state: ProgressState;
  lastRequestId: string | null;
  resultCount: number;
  lastErrorCode: string | null;
}

export interface ReservationProgressState {
  state: ProgressState;
  activeReservationId: string | null;
  availableActions: ReservationActionView[];
  lastErrorCode: string | null;
}

export interface CommandStateSnapshot {
  session: SessionState;
  search: SearchProgressState;
  reservation: ReservationProgressState;
}

export interface CommandEnvelope<T> {
  success: boolean;
  payload: T;
  state: CommandStateSnapshot;
}

export type UiCommandErrorKind =
  | "unauthorized"
  | "invalidInput"
  | "notFound"
  | "conflict"
  | "provider"
  | "internal";

export interface UiCommandError {
  kind: UiCommandErrorKind;
  code: string;
  message: string;
  retryable: boolean;
}

/* ── Settings Types ─────────────────────────────── */

export interface LoginSettings {
  provider: Provider;
  userId: string;
  password: string;
}

export interface CardSettings {
  number: string;
  password: string;
  birthday: string;
  expire: string;
}

export interface TelegramSettings {
  token: string;
  chatId: string;
}

export interface StationPresets {
  provider: Provider;
  stations: string[];
}

export type ReservationOptionType =
  | "child"
  | "senior"
  | "disability1to3"
  | "disability4to6"
  | "ktx";

export interface ReservationOptionSettings {
  options: ReservationOptionType[];
}

export type ReservationStatus = "unpaid" | "paid" | "waiting" | "ticket";

export interface ReservationDetail {
  reservationId: string;
  provider: Provider;
  trainName: string;
  departure: string;
  arrival: string;
  departureTime: string;
  arrivalTime: string;
  status: ReservationStatus;
  availableActions: ReservationActionView[];
}

/* ── Flow step enum ─────────────────────────────── */

export type FlowStep =
  | "login"
  | "search"
  | "train-select"
  | "payment"
  | "confirmation"
  | "settings"
  | "reservation-detail";

export const FLOW_STEPS: FlowStep[] = [
  "login",
  "search",
  "train-select",
  "payment",
  "confirmation",
];

export const FLOW_LABELS: Record<FlowStep, string> = {
  login: "로그인",
  search: "검색",
  "train-select": "열차선택",
  payment: "시도",
  confirmation: "결과",
  settings: "설정",
  "reservation-detail": "예약상세",
};
