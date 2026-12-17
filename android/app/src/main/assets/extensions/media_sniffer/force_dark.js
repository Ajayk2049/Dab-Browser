/**
 * DAB Browser - Lightweight luminance-aware Force Dark content script.
 *
 * Works with ZERO dependency on Dark Reader.
 * Prevents double-inversion by:
 * 1) Stepping aside if Dark Reader is active on the page.
 * 2) Stepping aside if the page declares native dark color-scheme.
 * 3) Measuring effective background luminance (< 0.35 => already dark).
 * 4) Watching html/body attribute & style mutations so toggling a site's own
 *    dark mode button immediately removes force-dark.
 */
(function () {
  "use strict";

  const NATIVE_APP = "dab.sniffer";
  const STYLE_ID = "dab-force-dark-style";
  const DARK_LUMINANCE_THRESHOLD = 0.35;

  let enabled = false;
  let observer = null;
  let evalTimer = null;

  function isDarkReaderActive() {
    const html = document.documentElement;
    if (!html) return false;
    if (html.hasAttribute("data-darkreader-mode") || html.hasAttribute("data-darkreader-scheme")) {
      return true;
    }
    return !!document.querySelector('meta[name="darkreader"], style.darkreader');
  }

  function declaresNativeDark() {
    try {
      const meta = document.querySelector('meta[name="color-scheme"]');
      const metaContent = meta ? (meta.getAttribute("content") || "").toLowerCase() : "";
      const rootScheme = (getComputedStyle(document.documentElement).colorScheme || "").toLowerCase();
      return metaContent.includes("dark") && rootScheme.includes("dark");
    } catch (_) {
      return false;
    }
  }

  function parseRgbaLuminance(cssColor) {
    if (!cssColor) return null;
    const m = cssColor.match(/rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)(?:\s*,\s*([\d.]+))?\s*\)/i);
    if (!m) return null;
    const r = parseFloat(m[1]) / 255;
    const g = parseFloat(m[2]) / 255;
    const b = parseFloat(m[3]) / 255;
    const a = m[4] === undefined ? 1 : parseFloat(m[4]);
    if (a < 0.25) return null; // transparent
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  }

  function getEffectiveBackgroundLuminance() {
    try {
      // Remove our own style briefly while sampling so we measure the true page color.
      const existing = document.getElementById(STYLE_ID);
      if (existing) existing.disabled = true;

      let lum = null;
      if (document.body) {
        lum = parseRgbaLuminance(getComputedStyle(document.body).backgroundColor);
      }
      if (lum === null && document.documentElement) {
        lum = parseRgbaLuminance(getComputedStyle(document.documentElement).backgroundColor);
      }

      if (existing) existing.disabled = false;
      return lum;
    } catch (_) {
      return null;
    }
  }

  function removeStyle() {
    const existing = document.getElementById(STYLE_ID);
    if (existing && existing.parentNode) {
      existing.parentNode.removeChild(existing);
    }
  }

  function injectStyle() {
    if (document.getElementById(STYLE_ID)) return;
    const style = document.createElement("style");
    style.id = STYLE_ID;
    // Note: html's own background-color is inverted by html's filter, so
    // #ffffff inverts to #141414 dark across the full document height on scroll.
    style.textContent =
      "html { filter: invert(0.92) hue-rotate(180deg) !important; background-color: #ffffff !important; min-height: 100% !important; height: auto !important; }\n" +
      "body { min-height: 100% !important; }\n" +
      "img, video, picture, canvas, iframe, embed, object, svg image, [style*='background-image'] { filter: invert(1) hue-rotate(180deg) !important; }\n" +
      "picture img, picture video, [style*='background-image'] img, [style*='background-image'] video, [style*='background-image'] picture, [style*='background-image'] canvas, [style*='background-image'] [style*='background-image'], iframe img, iframe video { filter: none !important; }\n";
    (document.head || document.documentElement).appendChild(style);
  }

  function evaluate() {
    if (!enabled || !document.documentElement) {
      removeStyle();
      return;
    }
    if (isDarkReaderActive() || declaresNativeDark()) {
      removeStyle();
      return;
    }
    const lum = getEffectiveBackgroundLuminance();
    if (lum !== null && lum < DARK_LUMINANCE_THRESHOLD) {
      // Site is already dark (native or toggled by the user).
      removeStyle();
      return;
    }
    injectStyle();
  }

  function scheduleEvaluate(delayMs) {
    if (evalTimer) clearTimeout(evalTimer);
    evalTimer = setTimeout(evaluate, delayMs);
  }

  function startObserver() {
    if (observer || !document.documentElement) return;
    observer = new MutationObserver(() => scheduleEvaluate(120));
    const opts = { attributes: true, attributeFilter: ["class", "style", "data-theme", "data-color-mode", "data-darkreader-mode"] };
    observer.observe(document.documentElement, opts);
    if (document.body) {
      observer.observe(document.body, opts);
    }
  }

  function stopObserver() {
    if (observer) {
      observer.disconnect();
      observer = null;
    }
    if (evalTimer) {
      clearTimeout(evalTimer);
      evalTimer = null;
    }
  }

  function applyEnabled(nextEnabled) {
    enabled = !!nextEnabled;
    if (enabled) {
      startObserver();
      evaluate();
    } else {
      stopObserver();
      removeStyle();
    }
  }

  try {
    const req = browser.runtime.sendNativeMessage(NATIVE_APP, { type: "getForceDarkConfig" });
    if (req && typeof req.then === "function") {
      req.then((cfg) => {
        if (cfg && typeof cfg.enabled === "boolean") {
          applyEnabled(cfg.enabled);
        }
      }, () => {});
    }
  } catch (_) {}

  try {
    const port = browser.runtime.connectNative(NATIVE_APP);
    port.onMessage.addListener((msg) => {
      if (msg && msg.type === "forceDarkConfig") {
        applyEnabled(msg.enabled);
      }
    });
  } catch (_) {}
})();
