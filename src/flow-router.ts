/* ── Flow Router ──────────────────────────────────────────── */
import type { FlowStep } from "./types";
import { FLOW_STEPS, FLOW_LABELS } from "./types";

export interface FlowRouter {
  getCurrentStep: () => FlowStep;
  navigateTo: (step: FlowStep) => void;
  canNavigateTo: (step: FlowStep) => boolean;
  onStepChange: (callback: (step: FlowStep) => void) => void;
  getStepIndex: (step: FlowStep) => number;
  destroy: () => void;
}

export function createFlowRouter(): FlowRouter {
  const listeners: ((step: FlowStep) => void)[] = [];
  let completedSteps: Set<FlowStep> = new Set();

  const ALL_VALID_STEPS: FlowStep[] = [
    ...FLOW_STEPS,
    "settings",
    "reservation-detail",
  ];

  const SIDE_ROUTES: Set<FlowStep> = new Set(["settings", "reservation-detail"]);

  function parseHash(): FlowStep {
    const raw = window.location.hash.replace("#", "");
    if (ALL_VALID_STEPS.includes(raw as FlowStep)) {
      return raw as FlowStep;
    }
    return "login";
  }

  function notify(step: FlowStep) {
    listeners.forEach((fn) => fn(step));
  }

  function onHashChange() {
    notify(parseHash());
  }

  window.addEventListener("hashchange", onHashChange);

  // Set initial hash if empty
  if (!window.location.hash) {
    window.location.hash = "login";
  }

  return {
    getCurrentStep: parseHash,

    navigateTo(step: FlowStep) {
      const current = parseHash();
      if (current !== "login") {
        completedSteps.add(current);
      }
      window.location.hash = step;
    },

    canNavigateTo(step: FlowStep) {
      if (SIDE_ROUTES.has(step)) {
        return true;
      }

      const targetIdx = FLOW_STEPS.indexOf(step);
      if (targetIdx === -1) return false;
      if (targetIdx === 0) return true; // Always can go to login

      // Can navigate to step if previous step is completed
      const prevStep = FLOW_STEPS[targetIdx - 1];
      return completedSteps.has(prevStep);
    },

    onStepChange(callback: (step: FlowStep) => void) {
      listeners.push(callback);
    },

    getStepIndex(step: FlowStep) {
      return FLOW_STEPS.indexOf(step);
    },

    destroy() {
      window.removeEventListener("hashchange", onHashChange);
      listeners.length = 0;
      completedSteps = new Set();
    },
  };
}

export function renderStepIndicator(
  container: HTMLElement,
  currentStep: FlowStep
): void {
  const currentIndex = FLOW_STEPS.indexOf(currentStep);
  const isSideRoute = currentStep === "settings" || currentStep === "reservation-detail";

  container.innerHTML = "";
  container.classList.add("step-indicator");
  if (isSideRoute) {
    container.classList.add("step-indicator--dimmed");
  } else {
    container.classList.remove("step-indicator--dimmed");
  }

  FLOW_STEPS.forEach((step, index) => {
    // Step dot
    const dot = document.createElement("div");
    dot.classList.add("step-dot");
    dot.setAttribute("data-step", step);

    if (index < currentIndex) {
      dot.classList.add("step-dot--completed");
    } else if (index === currentIndex) {
      dot.classList.add("step-dot--active");
    }

    const label = document.createElement("span");
    label.classList.add("step-label");
    label.textContent = FLOW_LABELS[step];
    dot.appendChild(label);

    container.appendChild(dot);

    // Connector line between dots
    if (index < FLOW_STEPS.length - 1) {
      const line = document.createElement("div");
      line.classList.add("step-line");
      if (index < currentIndex) {
        line.classList.add("step-line--completed");
      }
      container.appendChild(line);
    }
  });
}
