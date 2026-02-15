/* ── Form Validation ─────────────────────────────── */

import type { Provider } from "./types";
import { isValidStation } from "./stations";

export interface ValidationResult {
  valid: boolean;
  errors: string[];
}

export function validateSearchForm(
  provider: Provider,
  departure: string,
  arrival: string,
  date: string,
  time: string
): ValidationResult {
  const errors: string[] = [];

  if (!departure.trim()) {
    errors.push("출발역을 선택하세요");
  } else if (!isValidStation(departure, provider)) {
    errors.push("유효하지 않은 출발역입니다");
  }

  if (!arrival.trim()) {
    errors.push("도착역을 선택하세요");
  } else if (!isValidStation(arrival, provider)) {
    errors.push("유효하지 않은 도착역입니다");
  }

  if (
    departure.trim() &&
    arrival.trim() &&
    departure.trim() === arrival.trim()
  ) {
    errors.push("출발역과 도착역이 같습니다");
  }

  if (!date.trim()) {
    errors.push("날짜를 입력하세요");
  }

  if (!time.trim()) {
    errors.push("시간을 입력하세요");
  }

  return { valid: errors.length === 0, errors };
}
