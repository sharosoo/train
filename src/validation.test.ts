import { describe, it, expect } from "vitest";
import { validateSearchForm } from "./validation";

describe("validateSearchForm", () => {
  it("passes with valid inputs", () => {
    const result = validateSearchForm("srt", "수서", "부산", "2026-01-01", "12:00");
    expect(result.valid).toBe(true);
    expect(result.errors).toHaveLength(0);
  });

  it("fails when departure is empty", () => {
    const result = validateSearchForm("srt", "", "부산", "2026-01-01", "12:00");
    expect(result.valid).toBe(false);
    expect(result.errors).toContain("출발역을 선택하세요");
  });

  it("fails when arrival is empty", () => {
    const result = validateSearchForm("srt", "수서", "", "2026-01-01", "12:00");
    expect(result.valid).toBe(false);
    expect(result.errors).toContain("도착역을 선택하세요");
  });

  it("blocks same departure and arrival", () => {
    const result = validateSearchForm("srt", "부산", "부산", "2026-01-01", "12:00");
    expect(result.valid).toBe(false);
    expect(result.errors).toContain("출발역과 도착역이 같습니다");
  });

  it("blocks same departure and arrival with whitespace", () => {
    const result = validateSearchForm("srt", " 부산 ", " 부산", "2026-01-01", "12:00");
    expect(result.valid).toBe(false);
    expect(result.errors).toContain("출발역과 도착역이 같습니다");
  });

  it("fails when departure is invalid for provider", () => {
    const result = validateSearchForm("srt", "서울", "부산", "2026-01-01", "12:00");
    expect(result.valid).toBe(false);
    expect(result.errors).toContain("유효하지 않은 출발역입니다");
  });

  it("fails when arrival is invalid for provider", () => {
    const result = validateSearchForm("ktx", "서울", "수서", "2026-01-01", "12:00");
    expect(result.valid).toBe(false);
    expect(result.errors).toContain("유효하지 않은 도착역입니다");
  });

  it("fails when date is empty", () => {
    const result = validateSearchForm("srt", "수서", "부산", "", "12:00");
    expect(result.valid).toBe(false);
    expect(result.errors).toContain("날짜를 입력하세요");
  });

  it("fails when time is empty", () => {
    const result = validateSearchForm("srt", "수서", "부산", "2026-01-01", "");
    expect(result.valid).toBe(false);
    expect(result.errors).toContain("시간을 입력하세요");
  });

  it("collects multiple errors at once", () => {
    const result = validateSearchForm("srt", "", "", "", "");
    expect(result.valid).toBe(false);
    expect(result.errors.length).toBeGreaterThanOrEqual(3);
  });

  it("does not contain emoji in error messages", () => {
    const result = validateSearchForm("srt", "", "", "", "");
    const emojiPattern = /[\u{1F300}-\u{1F9FF}\u{2600}-\u{26FF}\u{2700}-\u{27BF}]/u;
    for (const msg of result.errors) {
      expect(msg).not.toMatch(emojiPattern);
    }
  });
});
