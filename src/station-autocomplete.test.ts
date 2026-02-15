import { describe, it, expect, beforeEach, vi } from "vitest";
import { createStationAutocomplete } from "./station-autocomplete";
import type { StationEntry } from "./types";

function createTestDOM() {
  const input = document.createElement("input");
  input.type = "text";
  input.name = "departure";
  const list = document.createElement("ul");
  document.body.appendChild(input);
  document.body.appendChild(list);
  return { input, list };
}

function fireCompositionStart(el: HTMLElement) {
  el.dispatchEvent(new Event("compositionstart"));
}

function fireCompositionEnd(el: HTMLElement) {
  el.dispatchEvent(new Event("compositionend"));
}

function fireInput(el: HTMLInputElement, value: string) {
  el.value = value;
  el.dispatchEvent(new Event("input"));
}

describe("StationAutocomplete", () => {
  let input: HTMLInputElement;
  let list: HTMLUListElement;

  beforeEach(() => {
    document.body.innerHTML = "";
    const dom = createTestDOM();
    input = dom.input;
    list = dom.list;
  });

  it("sets up ARIA attributes on initialization", () => {
    createStationAutocomplete({
      inputElement: input,
      listElement: list,
      provider: "srt",
      onSelect: () => {},
    });

    expect(input.getAttribute("role")).toBe("combobox");
    expect(input.getAttribute("aria-autocomplete")).toBe("list");
    expect(input.getAttribute("aria-expanded")).toBe("false");
    expect(list.getAttribute("role")).toBe("listbox");
  });

  it("shows results on direct input (no IME)", () => {
    createStationAutocomplete({
      inputElement: input,
      listElement: list,
      provider: "srt",
      onSelect: () => {},
    });

    fireInput(input, "대전");

    expect(list.classList.contains("hidden")).toBe(false);
    expect(list.querySelectorAll("li").length).toBeGreaterThan(0);
    expect(input.getAttribute("aria-expanded")).toBe("true");
  });

  it("does NOT fire search during IME composition", () => {
    createStationAutocomplete({
      inputElement: input,
      listElement: list,
      provider: "srt",
      onSelect: () => {},
    });

    // Start composing Korean text
    fireCompositionStart(input);
    fireInput(input, "ㄱ");

    // During composition, list should remain hidden
    expect(list.classList.contains("hidden")).toBe(true);
    expect(list.querySelectorAll("li").length).toBe(0);
  });

  it("fires search after compositionend", () => {
    createStationAutocomplete({
      inputElement: input,
      listElement: list,
      provider: "srt",
      onSelect: () => {},
    });

    // Simulate full IME composition cycle
    fireCompositionStart(input);
    input.value = "대전";
    fireCompositionEnd(input);

    expect(list.classList.contains("hidden")).toBe(false);
    expect(list.querySelectorAll("li").length).toBeGreaterThan(0);
  });

  it("calls onSelect when clicking a station option", () => {
    const onSelect = vi.fn<(station: StationEntry) => void>();

    createStationAutocomplete({
      inputElement: input,
      listElement: list,
      provider: "srt",
      onSelect,
    });

    fireInput(input, "부산");

    const firstOption = list.querySelector("li");
    expect(firstOption).not.toBeNull();
    firstOption!.dispatchEvent(new MouseEvent("mousedown"));

    expect(onSelect).toHaveBeenCalledWith(
      expect.objectContaining({ name: "부산", provider: "srt" })
    );
  });

  it("updates input value on selection", () => {
    createStationAutocomplete({
      inputElement: input,
      listElement: list,
      provider: "srt",
      onSelect: () => {},
    });

    fireInput(input, "부산");

    const firstOption = list.querySelector("li");
    firstOption!.dispatchEvent(new MouseEvent("mousedown"));

    expect(input.value).toBe("부산");
  });

  it("hides list on Escape", () => {
    createStationAutocomplete({
      inputElement: input,
      listElement: list,
      provider: "srt",
      onSelect: () => {},
    });

    fireInput(input, "대전");
    expect(list.classList.contains("hidden")).toBe(false);

    input.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));
    expect(list.classList.contains("hidden")).toBe(true);
  });

  it("validates station against correct provider", () => {
    const ac = createStationAutocomplete({
      inputElement: input,
      listElement: list,
      provider: "srt",
      onSelect: () => {},
    });

    ac.setValue("수서");
    expect(ac.isValid()).toBe(true);

    ac.setValue("서울"); // 서울 is KTX-only
    expect(ac.isValid()).toBe(false);
  });

  it("stale station value fails validation", () => {
    const ac = createStationAutocomplete({
      inputElement: input,
      listElement: list,
      provider: "srt",
      onSelect: () => {},
    });

    ac.setValue("만들어낸역");
    expect(ac.isValid()).toBe(false);
  });

  it("cleanup removes event listeners", () => {
    const ac = createStationAutocomplete({
      inputElement: input,
      listElement: list,
      provider: "srt",
      onSelect: () => {},
    });

    ac.destroy();

    // After destroy, input events should not trigger search
    fireInput(input, "부산");
    expect(list.querySelectorAll("li").length).toBe(0);
  });

  it("provider-aware normalization: SRT 김천(구미) vs KTX 김천구미", () => {
    const srtAC = createStationAutocomplete({
      inputElement: input,
      listElement: list,
      provider: "srt",
      onSelect: () => {},
    });

    srtAC.setValue("김천(구미)");
    expect(srtAC.isValid()).toBe(true);
    srtAC.destroy();

    // KTX version
    document.body.innerHTML = "";
    const dom2 = createTestDOM();
    const ktxAC = createStationAutocomplete({
      inputElement: dom2.input,
      listElement: dom2.list,
      provider: "ktx",
      onSelect: () => {},
    });

    ktxAC.setValue("김천구미");
    expect(ktxAC.isValid()).toBe(true);

    ktxAC.setValue("김천(구미)"); // SRT format on KTX
    expect(ktxAC.isValid()).toBe(false);
  });
});
