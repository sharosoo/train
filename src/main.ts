/* ── App Entry Point ──────────────────────────────────────── */

import { createFlowRouter, renderStepIndicator } from "./flow-router";
import { createInitialState, renderPage } from "./pages";
import "./style.css";

function init() {
  const stepIndicatorEl = document.getElementById("step-indicator");
  const pageContainer = document.getElementById("page-container");

  if (!stepIndicatorEl || !pageContainer) {
    throw new Error("Missing required DOM elements: #step-indicator, #page-container");
  }

  const state = createInitialState();
  const router = createFlowRouter();

  function render() {
    const step = router.getCurrentStep();
    renderStepIndicator(stepIndicatorEl!, step);
    renderPage(pageContainer!, step, state, router);
  }

  router.onStepChange(() => render());
  render();
}

if (document.readyState === "loading") {
  document.addEventListener("DOMContentLoaded", init);
} else {
  init();
}
