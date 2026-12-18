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
 * 5) Re-inverting images, video, inline background-image leaves and coloured
 *    inline SVGs so photos, logos and icons keep their original colours.
 */
(function () {
  "use strict";

  const NATIVE_APP = "dab.sniffer";
  const STYLE_ID = "dab-force-dark-style";
  const DARK_LUMINANCE_THRESHOLD = 0.35;
  const REINVERT_CLASS = "dab-fd-reinvert";
  const SVG_SCANNED_ATTR = "data-dab-fd-svg";
  const MEDIA_QUERY =
    "img, video, canvas, iframe, embed, object, input[type='image'], svg image, " +
    "[style*='background-image'][style*='url('], [style*='background:'][style*='url('], ." +
    REINVERT_CLASS;
  const RESET_QUERY =
    "[style*='background-image'][style*='url('] img, [style*='background-image'][style*='url('] video, " +
    "[style*='background-image'][style*='url('] canvas, " +
    "[style*='background-image'][style*='url('] ." + REINVERT_CLASS + ", " +
    "[style*='background:'][style*='url('] img, [style*='background:'][style*='url('] video, " +
    "[style*='background:'][style*='url('] canvas, " +
    "[style*='background:'][style*='url('] ." + REINVERT_CLASS + ", " +
    "." + REINVERT_CLASS + " img, ." + REINVERT_CLASS + " video, " +
    "." + REINVERT_CLASS + " canvas, ." + REINVERT_CLASS + " ." + REINVERT_CLASS + ", " +
    "svg." + REINVERT_CLASS + " image, iframe img, iframe video, iframe canvas, " +
    "iframe [style*='background-image'][style*='url('], iframe ." + REINVERT_CLASS;

  let enabled = false;
  let observer = null;
  let evalTimer = null;
  let mediaObserver = null;
  let mediaTimer = null;
  let pendingMediaRoots = null;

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

  /** True when a CSS colour paint is visibly chromatic (not black/white/grey). */
  function hasChroma(color) {
    if (!color) return false;
    const value = String(color).trim().toLowerCase();
    if (!value || value === "none" || value === "transparent") return false;
    if (value.indexOf("url(") === 0) return true; // gradient or pattern paint
    const m = value.match(/rgba?\(([^)]+)\)/);
    if (!m) return false;
    const parts = m[1].split(/[,\s/]+/).filter(Boolean).map(parseFloat);
    if (parts.length < 3 || parts.some((n) => Number.isNaN(n))) return false;
    if (parts.length >= 4 && parts[3] < 0.2) return false;
    const r = parts[0];
    const g = parts[1];
    const b = parts[2];
    return Math.max(r, g, b) - Math.min(r, g, b) > 24;
  }

  function clearMediaMarks() {
    document.querySelectorAll("." + REINVERT_CLASS).forEach((el) => {
      el.classList.remove(REINVERT_CLASS);
    });
    document.querySelectorAll("[" + SVG_SCANNED_ATTR + "]").forEach((el) => {
      el.removeAttribute(SVG_SCANNED_ATTR);
    });
  }

  function addMediaMark(el) {
    if (!el || el === document.documentElement || el === document.body) return;
    if (!el.classList.contains(REINVERT_CLASS)) {
      el.classList.add(REINVERT_CLASS);
    }
  }

  function isInsideReinvertedWrapper(el) {
    const parent = el.parentElement;
    if (!parent) return false;
    if (parent.closest("picture")) return true;
    return !!parent.closest(
      "." + REINVERT_CLASS + ", " +
      "[style*='background-image'][style*='url('], " +
      "[style*='background:'][style*='url(']"
    );
  }

  /**
   * Re-invert inline SVGs that contain chromatic fills/strokes. Monochrome
   * currentColor icons are left alone so they keep following the dark theme.
   */
  function markColoredSvg(svg) {
    if (!svg || svg.hasAttribute(SVG_SCANNED_ATTR)) return;
    svg.setAttribute(SVG_SCANNED_ATTR, "1");
    if (svg.classList.contains(REINVERT_CLASS) || isInsideReinvertedWrapper(svg)) return;
    try {
      const rect = svg.getBoundingClientRect();
      if (rect.width < 16 || rect.height < 16) return;
      const shapes = svg.querySelectorAll("path, circle, ellipse, rect, polygon, polyline, line, text, use");
      const limit = Math.min(shapes.length, 160);
      for (let i = 0; i < limit; i++) {
        const cs = getComputedStyle(shapes[i]);
        if (hasChroma(cs.fill) || hasChroma(cs.stroke)) {
          addMediaMark(svg);
          return;
        }
      }
    } catch (_) {}
  }

  /**
   * CSS class-based background images cannot be detected from a stylesheet, so
   * mark leaf elements (no child elements/text layout) whose computed
   * background-image contains url(...) to keep those images un-inverted.
   */
  function markLeafBackground(el) {
    if (!el || el.nodeType !== 1) return;
    if (el === document.documentElement || el === document.body) return;
    if (el.children.length > 0) return;
    if (el.classList.contains(REINVERT_CLASS)) return;
    if (el.closest("." + REINVERT_CLASS) || isInsideReinvertedWrapper(el)) return;
    // Leaf elements that still contain visible text must stay page-inverted so
    // their text keeps the dark-theme ink colour.
    if (el.textContent && el.textContent.trim().length > 0) return;
    try {
      const bg = getComputedStyle(el).backgroundImage;
      if (bg && bg.indexOf("url(") !== -1) addMediaMark(el);
    } catch (_) {}
  }

  function markSubtree(root) {
    if (!root || root.nodeType !== 1) return;
    if (!enabled || isDarkReaderActive() || declaresNativeDark()) return;
    const tag = root.tagName ? root.tagName.toLowerCase() : "";
    if (tag === "svg") markColoredSvg(root);
    markLeafBackground(root);
    if (!root.querySelectorAll) return;

    const svgs = root.querySelectorAll("svg");
    const svgLimit = Math.min(svgs.length, 80);
    for (let i = 0; i < svgLimit; i++) markColoredSvg(svgs[i]);

    const nodes = root.querySelectorAll("*");
    const nodeLimit = Math.min(nodes.length, 2500);
    for (let i = 0; i < nodeLimit; i++) {
      const el = nodes[i];
      if (el.children.length === 0) markLeafBackground(el);
    }
  }

  function stopMediaObserver() {
    if (mediaObserver) {
      mediaObserver.disconnect();
      mediaObserver = null;
    }
    if (mediaTimer) {
      clearTimeout(mediaTimer);
      mediaTimer = null;
    }
    pendingMediaRoots = null;
  }

  function startMediaObserver() {
    if (mediaObserver || !document.documentElement) return;
    mediaObserver = new MutationObserver((mutations) => {
      if (!enabled) return;
      for (const m of mutations) {
        if (!m.addedNodes || m.addedNodes.length === 0) continue;
        for (const n of m.addedNodes) {
          if (n.nodeType !== 1) continue;
          if (!pendingMediaRoots) pendingMediaRoots = [];
          if (pendingMediaRoots.length < 200) pendingMediaRoots.push(n);
        }
      }
      if (!pendingMediaRoots || mediaTimer) return;
      mediaTimer = setTimeout(() => {
        mediaTimer = null;
        const roots = pendingMediaRoots;
        pendingMediaRoots = null;
        if (!enabled || !roots) return;
        for (const root of roots) markSubtree(root);
      }, 140);
    });
    mediaObserver.observe(document.documentElement, { childList: true, subtree: true });
  }

  function removeStyle() {
    const existing = document.getElementById(STYLE_ID);
    if (existing && existing.parentNode) {
      existing.parentNode.removeChild(existing);
    }
    stopMediaObserver();
    clearMediaMarks();
  }

  function injectStyle() {
    let created = false;
    if (!document.getElementById(STYLE_ID)) {
      const style = document.createElement("style");
      style.id = STYLE_ID;
      // Note: html's own background-color is inverted by html's filter, so
      // #ffffff inverts to #141414 dark across the full document height on scroll.
      // Media is re-inverted a second time to cancel the page filter; wrappers
      // reset nested media to prevent triple inversion.
      style.textContent =
        "html { filter: invert(0.92) hue-rotate(180deg) !important; background-color: #ffffff !important; min-height: 100% !important; height: auto !important; }\n" +
        "body { min-height: 100% !important; }\n" +
        MEDIA_QUERY + " { filter: invert(1) hue-rotate(180deg) !important; }\n" +
        RESET_QUERY + " { filter: none !important; }\n";
      (document.head || document.documentElement).appendChild(style);
      created = true;
    }
    startMediaObserver();
    if (created) markSubtree(document.body || document.documentElement);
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
