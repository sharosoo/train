import { describe, it, expect, beforeEach, afterEach, vi } from "vitest";
import { createFlowRouter } from "./flow-router";

describe("flow-router", () => {
  let originalHash: string;

  beforeEach(() => {
    originalHash = window.location.hash;
  });

  afterEach(() => {
    window.location.hash = originalHash;
    vi.restoreAllMocks();
  });

  it("parses known core hashes and known side routes", () => {
    const router = createFlowRouter();

    window.location.hash = "#search";
    expect(router.getCurrentStep()).toBe("search");

    window.location.hash = "#settings";
    expect(router.getCurrentStep()).toBe("settings");

    window.location.hash = "#reservation-detail";
    expect(router.getCurrentStep()).toBe("reservation-detail");

    router.destroy();
  });

  it("falls back to login for unknown hashes", () => {
    const router = createFlowRouter();

    window.location.hash = "#bogus-route";
    expect(router.getCurrentStep()).toBe("login");

    router.destroy();
  });

  it("keeps linear core guard behavior for main flow", () => {
    const router = createFlowRouter();

    expect(router.canNavigateTo("login")).toBe(true);
    expect(router.canNavigateTo("search")).toBe(false);

    router.navigateTo("search");
    expect(router.canNavigateTo("train-select")).toBe(false);

    router.navigateTo("train-select");
    expect(router.canNavigateTo("payment")).toBe(false);

    router.navigateTo("payment");
    expect(router.canNavigateTo("confirmation")).toBe(false);

    router.navigateTo("confirmation");
    expect(router.canNavigateTo("confirmation")).toBe(true);

    router.destroy();
  });

  it("makes side-route policy explicit and deterministic", () => {
    const router = createFlowRouter();

    expect(router.canNavigateTo("settings")).toBe(true);
    expect(router.canNavigateTo("reservation-detail")).toBe(true);

    router.navigateTo("search");
    expect(router.canNavigateTo("settings")).toBe(true);
    expect(router.canNavigateTo("reservation-detail")).toBe(true);

    router.destroy();
  });

  it("detaches hashchange listener on destroy", () => {
    const addSpy = vi.spyOn(window, "addEventListener");
    const removeSpy = vi.spyOn(window, "removeEventListener");

    const router = createFlowRouter();
    const onStepChange = vi.fn();
    router.onStepChange(onStepChange);

    window.dispatchEvent(new HashChangeEvent("hashchange"));
    expect(onStepChange).toHaveBeenCalledTimes(1);
    expect(onStepChange).toHaveBeenCalledWith("login");

    router.destroy();
    expect(removeSpy).toHaveBeenCalledWith("hashchange", expect.any(Function));

    const callsAfterDestroy = onStepChange.mock.calls.length;
    window.dispatchEvent(new HashChangeEvent("hashchange"));
    expect(onStepChange).toHaveBeenCalledTimes(callsAfterDestroy);

    expect(addSpy).toHaveBeenCalledWith("hashchange", expect.any(Function));

    addSpy.mockRestore();
    removeSpy.mockRestore();
  });
});
