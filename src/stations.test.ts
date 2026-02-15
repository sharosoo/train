import { describe, it, expect } from "vitest";
import { searchStations, isValidStation, getStationsForProvider } from "./stations";

describe("stations", () => {
  describe("getStationsForProvider", () => {
    it("returns SRT stations for srt provider", () => {
      const stations = getStationsForProvider("srt");
      expect(stations).toContain("수서");
      expect(stations).toContain("부산");
      expect(stations).not.toContain("서울"); // 서울 is KTX-only
    });

    it("returns KTX stations for ktx provider", () => {
      const stations = getStationsForProvider("ktx");
      expect(stations).toContain("서울");
      expect(stations).toContain("부산");
      expect(stations).not.toContain("수서"); // 수서 is SRT-only
    });
  });

  describe("searchStations", () => {
    it("returns matching SRT stations for Korean query", () => {
      const results = searchStations("대전", "srt");
      expect(results).toHaveLength(1);
      expect(results[0].name).toBe("대전");
      expect(results[0].provider).toBe("srt");
    });

    it("returns matching KTX stations for Korean query", () => {
      const results = searchStations("서울", "ktx");
      expect(results).toHaveLength(1);
      expect(results[0].name).toBe("서울");
    });

    it("returns empty for non-matching query", () => {
      const results = searchStations("뉴욕", "srt");
      expect(results).toHaveLength(0);
    });

    it("returns empty for empty query", () => {
      const results = searchStations("", "srt");
      expect(results).toHaveLength(0);
    });

    it("returns empty for whitespace-only query", () => {
      const results = searchStations("   ", "srt");
      expect(results).toHaveLength(0);
    });

    it("matches partial station names", () => {
      const results = searchStations("김천", "srt");
      expect(results).toHaveLength(1);
      expect(results[0].name).toBe("김천(구미)");
    });

    it("provider-aware: 김천(구미) for SRT, 김천구미 for KTX", () => {
      const srtResults = searchStations("김천", "srt");
      expect(srtResults[0].name).toBe("김천(구미)");

      const ktxResults = searchStations("김천", "ktx");
      expect(ktxResults[0].name).toBe("김천구미");
    });

    it("returns multiple matches for broad query", () => {
      const results = searchStations("창원", "srt");
      expect(results.length).toBeGreaterThanOrEqual(2);
      expect(results.map((r) => r.name)).toContain("창원");
      expect(results.map((r) => r.name)).toContain("창원중앙");
    });
  });

  describe("isValidStation", () => {
    it("returns true for valid SRT station", () => {
      expect(isValidStation("수서", "srt")).toBe(true);
    });

    it("returns false for invalid SRT station", () => {
      expect(isValidStation("서울", "srt")).toBe(false);
    });

    it("returns true for valid KTX station", () => {
      expect(isValidStation("서울", "ktx")).toBe(true);
    });

    it("returns false for KTX station with wrong provider format", () => {
      // SRT uses 김천(구미), KTX uses 김천구미
      expect(isValidStation("김천(구미)", "ktx")).toBe(false);
      expect(isValidStation("김천구미", "srt")).toBe(false);
    });

    it("returns false for empty string", () => {
      expect(isValidStation("", "srt")).toBe(false);
    });
  });
});
