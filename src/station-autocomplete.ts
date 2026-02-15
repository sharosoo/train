/* ── Station Autocomplete Component ───────────────────────── */
/* IME-safe combobox with Korean composition handling.
   WAI-ARIA combobox pattern compliant. */

import type { Provider, StationEntry } from "./types";
import { searchStations, isValidStation } from "./stations";

export interface StationAutocompleteOptions {
  inputElement: HTMLInputElement;
  listElement: HTMLUListElement;
  provider: Provider;
  onSelect: (station: StationEntry) => void;
  onValidationChange?: (valid: boolean) => void;
}

export interface StationAutocompleteInstance {
  destroy: () => void;
  getValue: () => string;
  setValue: (value: string) => void;
  isValid: () => boolean;
}

export function createStationAutocomplete(
  options: StationAutocompleteOptions
): StationAutocompleteInstance {
  const { inputElement, listElement, provider, onSelect, onValidationChange } =
    options;

  let isComposing = false;
  let currentResults: StationEntry[] = [];
  let selectedIndex = -1;
  let currentValue = "";

  /* ── ARIA setup ─── */
  const listId =
    listElement.id || `station-list-${Math.random().toString(36).slice(2, 8)}`;
  listElement.id = listId;
  listElement.setAttribute("role", "listbox");
  listElement.classList.add("hidden");
  inputElement.setAttribute("role", "combobox");
  inputElement.setAttribute("aria-autocomplete", "list");
  inputElement.setAttribute("aria-expanded", "false");
  inputElement.setAttribute("aria-controls", listId);

  /* ── IME Composition Events ─── */
  function onCompositionStart() {
    isComposing = true;
  }

  function onCompositionEnd() {
    isComposing = false;
    performSearch(inputElement.value);
  }

  function onInput() {
    if (isComposing) return; // Do NOT fire search during IME composition
    performSearch(inputElement.value);
  }

  function performSearch(query: string) {
    currentValue = query;
    currentResults = searchStations(query, provider);
    selectedIndex = -1;
    renderResults();
    notifyValidation();
  }

  function renderResults() {
    listElement.innerHTML = "";

    if (currentResults.length === 0) {
      listElement.classList.add("hidden");
      inputElement.setAttribute("aria-expanded", "false");
      return;
    }

    listElement.classList.remove("hidden");
    inputElement.setAttribute("aria-expanded", "true");

    currentResults.forEach((station, index) => {
      const li = document.createElement("li");
      li.setAttribute("role", "option");
      li.setAttribute("aria-selected", String(index === selectedIndex));
      li.setAttribute("data-station-name", station.name);
      li.textContent = station.name;
      li.classList.add("station-option");

      if (index === selectedIndex) {
        li.classList.add("station-option--active");
      }

      li.addEventListener("mousedown", (e) => {
        e.preventDefault(); // Prevent blur before selection
        selectStation(station);
      });

      listElement.appendChild(li);
    });
  }

  function selectStation(station: StationEntry) {
    currentValue = station.name;
    inputElement.value = station.name;
    currentResults = [];
    selectedIndex = -1;
    renderResults();
    onSelect(station);
    notifyValidation();
  }

  function notifyValidation() {
    if (onValidationChange) {
      onValidationChange(isValidStation(currentValue, provider));
    }
  }

  function onKeydown(e: KeyboardEvent) {
    if (isComposing) return;

    switch (e.key) {
      case "ArrowDown":
        e.preventDefault();
        if (currentResults.length > 0) {
          selectedIndex = Math.min(
            selectedIndex + 1,
            currentResults.length - 1
          );
          renderResults();
        }
        break;
      case "ArrowUp":
        e.preventDefault();
        if (currentResults.length > 0) {
          selectedIndex = Math.max(selectedIndex - 1, 0);
          renderResults();
        }
        break;
      case "Enter":
        e.preventDefault();
        if (selectedIndex >= 0 && currentResults[selectedIndex]) {
          selectStation(currentResults[selectedIndex]);
        }
        break;
      case "Escape":
        currentResults = [];
        selectedIndex = -1;
        renderResults();
        break;
    }
  }

  function onBlur() {
    // Delay to allow mousedown on option to fire first
    setTimeout(() => {
      currentResults = [];
      selectedIndex = -1;
      renderResults();
      notifyValidation();
    }, 150);
  }

  /* ── Bind Events ─── */
  inputElement.addEventListener("compositionstart", onCompositionStart);
  inputElement.addEventListener("compositionend", onCompositionEnd);
  inputElement.addEventListener("input", onInput);
  inputElement.addEventListener("keydown", onKeydown);
  inputElement.addEventListener("blur", onBlur);

  return {
    destroy() {
      inputElement.removeEventListener("compositionstart", onCompositionStart);
      inputElement.removeEventListener("compositionend", onCompositionEnd);
      inputElement.removeEventListener("input", onInput);
      inputElement.removeEventListener("keydown", onKeydown);
      inputElement.removeEventListener("blur", onBlur);
    },
    getValue: () => currentValue,
    setValue(value: string) {
      currentValue = value;
      inputElement.value = value;
      notifyValidation();
    },
    isValid: () => isValidStation(currentValue, provider),
  };
}
