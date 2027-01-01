/**
 * DAB Browser - Lightweight luminance-aware Force Dark content script.
 *
 * Works with ZERO dependency on Dark Reader.
 * Prevents double-inversion by:
 * 1) Stepping aside if Dark Reader is active on the page.
 * 2) Stepping aside if the page declares native dark color-scheme.
 * 3) Measuring effective background luminance (< 0.35 => already dark).
 * 4) Watching theme-related html/body mutations so toggling a site's own
 *    dark mode button immediately removes force-dark without flashing on scroll.
 * 5) Re-inverting images, video, inline background-image leaves and coloured
 *    inline SVGs in scroll-idle batches so scrolling stays smooth even on
 *    ad-heavy pages.
 */
(function () {
  "use strict";

  const NATIVE_APP = "dab.sniffer";
  const STYLE_ID = "dab-force-dark-style";
  const DARK_LUMINANCE_THRESHOLD = 0.35;
  const REINVERT_CLASS = "dab-fd-reinvert";
  const SVG_SCANNED_ATTR = "data-dab-fd-svg";
  const COLOR_FIX_ATTR = "data-dab-fd-fix-color";
  // Do NOT blindly re-invert [style*='background...:url('] elements here:
  // menus, buttons and rows that combine a url() background with text would
  // get double-inverted (dark text on a dark surface). markLeafBackground()
  // handles text-free url() backgrounds safely instead.
  const MEDIA_QUERY =
    "img, video, canvas, iframe, embed, object, input[type='image'], svg image, ." +
    REINVERT_CLASS;
  const RESET_QUERY =
    "." + REINVERT_CLASS + " img, ." + REINVERT_CLASS + " video, " +
    "." + REINVERT_CLASS + " canvas, ." + REINVERT_CLASS + " ." + REINVERT_CLASS + ", " +
    "svg." + REINVERT_CLASS + " image, iframe img, iframe video, iframe canvas, " +
    "iframe ." + REINVERT_CLASS;
  const MENU_QUERY =
    "[role='menu'], [role='listbox'], [role='combobox'], [role='dialog'], " +
    "[role='menuitem'], [role='option'], " +
    ".dropdown-menu, .context-menu, .contextmenu, .popover, .popup-menu, " +
    "[class*='dropdown'], [class*='context-menu'], [class*='contextmenu']";
  const SKIP_TAGS = {
    SCRIPT: 1,
    STYLE: 1,
    NOSCRIPT: 1,
    TEMPLATE: 1,
    LINK: 1,
    META: 1,
    IFRAME: 1,
    HEAD: 1,
  };
  const LOW_CONTRAST_THRESHOLD = 0.18;
  const SCROLL_IDLE_MS = 260;
  const EVAL_DEBOUNCE_MS = 450;
  const MAX_QUEUED_ROOTS = 40;
  const MAX_BG_CHECKS_PER_BATCH = 300;
  const MAX_SVGS_PER_BATCH = 24;
  const MAX_SVG_SHAPES = 48;
  const MAX_MENU_CONTAINERS = 24;
  const MAX_MENU_DESCENDANTS = 80;

  let enabled = false;
  let observer = null;
  let evalTimer = null;
  let mediaObserver = null;
  let mediaTimer = null;
  let idleHandle = null;
  let pendingMediaRoots = null;
  let scrollingUntil = 0;
  let scrollListenerActive = false;

  const hasIdleCallback = typeof window.requestIdleCallback === "function";

  function onScroll() {
    scrollingUntil = Date.now() + SCROLL_IDLE_MS;
  }

  function startScrollListener() {
    if (scrollListenerActive) return;
    scrollListenerActive = true;
    window.addEventListener("scroll", onScroll, { passive: true });
  }

  function stopScrollListener() {
    if (!scrollListenerActive) return;
    scrollListenerActive = false;
    window.removeEventListener("scroll", onScroll, { passive: true });
    scrollingUntil = 0;
  }

  function isActivelyScrolling() {
    return Date.now() < scrollingUntil;
  }

  function isSkippableAdOrMeta(el) {
    if (!el || el.nodeType !== 1) return true;
    const tag = el.tagName;
    if (tag && SKIP_TAGS[tag]) return true;
    const id = el.id;
    if (id && (id.indexOf("google_ads") === 0 || id.indexOf("div-gpt-ad") === 0)) {
      return true;
    }
    return false;
  }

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
    const value = String(cssColor).trim().toLowerCase();
    if (!value || value === "transparent" || value === "none") return null;
    const m = value.match(/rgba?\(([^)]+)\)/);
    if (!m) return null;
    const parts = m[1].split(/[,\s/]+/).filter(Boolean).map(parseFloat);
    if (parts.length < 3 || parts.some((n) => Number.isNaN(n))) return null;
    const a = parts.length >= 4 ? parts[3] : 1;
    if (a < 0.25) return null; // transparent
    const r = parts[0] / 255;
    const g = parts[1] / 255;
    const b = parts[2] / 255;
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
    document.querySelectorAll("[" + COLOR_FIX_ATTR + "]").forEach((el) => {
      el.removeAttribute(COLOR_FIX_ATTR);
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
    return !!parent.closest("." + REINVERT_CLASS);
  }

  function hasDirectVisibleText(el) {
    if (!el || !el.childNodes) return false;
    for (let i = 0; i < el.childNodes.length; i++) {
      const node = el.childNodes[i];
      if (node.nodeType === 3 && node.nodeValue && node.nodeValue.trim().length > 0) {
        return true;
      }
    }
    return false;
  }

  function getEffectiveElementBgLuminance(el) {
    let cur = el;
    let steps = 0;
    while (cur && cur.nodeType === 1 && steps < 10) {
      try {
        const lum = parseRgbaLuminance(getComputedStyle(cur).backgroundColor);
        if (lum !== null) return lum;
      } catch (_) {}
      cur = cur.parentElement;
      steps++;
    }
    return 1.0; // Page root is forced to #ffffff before inversion
  }

  function isTinySvg(svg) {
    // Check explicit width/height/viewBox attributes before forcing layout.
    const wAttr = parseFloat(svg.getAttribute("width"));
    const hAttr = parseFloat(svg.getAttribute("height"));
    if (!Number.isNaN(wAttr) && !Number.isNaN(hAttr) && wAttr > 0 && hAttr > 0) {
      return wAttr < 16 || hAttr < 16;
    }
    const vb = svg.getAttribute("viewBox");
    if (vb) {
      const parts = vb.trim().split(/[\s,]+/).map(parseFloat);
      if (parts.length === 4 && !Number.isNaN(parts[2]) && !Number.isNaN(parts[3])) {
        if (parts[2] > 0 && parts[3] > 0 && (parts[2] < 16 || parts[3] < 16)) return true;
        return false;
      }
    }
    try {
      const rect = svg.getBoundingClientRect();
      return rect.width < 16 || rect.height < 16;
    } catch (_) {
      return false;
    }
  }

  /**
   * Rescues unreadable dropdown/menu/popover text (e.g. light-on-light or
   * dark-on-dark caused by partial prefers-color-scheme: dark overrides or
   * inherited colour mismatches) without touching already-readable elements.
   */
  function fixMenuTextContrast(root) {
    if (!root || root.nodeType !== 1 || !enabled) return;
    const candidates = [];
    try {
      if (root.matches && root.matches(MENU_QUERY)) candidates.push(root);
      if (root.querySelectorAll) {
        const found = root.querySelectorAll(MENU_QUERY);
        const limit = Math.min(found.length, MAX_MENU_CONTAINERS);
        for (let i = 0; i < limit; i++) candidates.push(found[i]);
      }
    } catch (_) {
      return;
    }

    for (let c = 0; c < candidates.length; c++) {
      const container = candidates[c];
      if (!container || container.closest("." + REINVERT_CLASS)) continue;
      let nodes;
      try {
        const cs = getComputedStyle(container);
        if (cs.display === "none" || cs.visibility === "hidden" || parseFloat(cs.opacity) < 0.25) {
          continue;
        }
        nodes = [container];
        const descendants = container.querySelectorAll("a, button, li, span, div, p, label");
        const limit = Math.min(descendants.length, MAX_MENU_DESCENDANTS);
        for (let i = 0; i < limit; i++) nodes.push(descendants[i]);
      } catch (_) {
        continue;
      }

      for (let i = 0; i < nodes.length; i++) {
        const el = nodes[i];
        if (!el || !hasDirectVisibleText(el) || el.closest("." + REINVERT_CLASS)) continue;
        try {
          const prevFix = el.getAttribute(COLOR_FIX_ATTR);
          if (prevFix) el.removeAttribute(COLOR_FIX_ATTR);
          const cs = getComputedStyle(el);
          if (cs.display === "none" || cs.visibility === "hidden" || parseFloat(cs.opacity) < 0.3) {
            continue;
          }
          const fgLum = parseRgbaLuminance(cs.color);
          const bgLum = getEffectiveElementBgLuminance(el);
          if (fgLum === null || bgLum === null) continue;
          if (Math.abs(fgLum - bgLum) < LOW_CONTRAST_THRESHOLD) {
            el.setAttribute(COLOR_FIX_ATTR, bgLum >= 0.5 ? "light-bg" : "dark-bg");
          }
        } catch (_) {}
      }
    }
  }

  /**
   * Re-invert inline SVGs that contain chromatic fills/strokes. Monochrome
   * currentColor icons are left alone so they keep following the dark theme.
   */
  function markColoredSvg(svg) {
    if (!svg || svg.hasAttribute(SVG_SCANNED_ATTR)) return;
    svg.setAttribute(SVG_SCANNED_ATTR, "1");
    if (svg.classList.contains(REINVERT_CLASS) || isInsideReinvertedWrapper(svg)) return;
    if (isTinySvg(svg)) return;
    try {
      const shapes = svg.querySelectorAll("path, circle, ellipse, rect, polygon, polyline, line, text, use");
      const limit = Math.min(shapes.length, MAX_SVG_SHAPES);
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
    if (!el || isSkippableAdOrMeta(el)) return;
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

  function markSubtree(root, budget) {
    if (!root || isSkippableAdOrMeta(root)) return;
    if (!enabled || isDarkReaderActive() || declaresNativeDark()) return;
    const tag = root.tagName ? root.tagName.toLowerCase() : "";
    if (tag === "svg" && budget.svgs > 0) {
      budget.svgs--;
      markColoredSvg(root);
    }
    if (budget.bg > 0) {
      budget.bg--;
      markLeafBackground(root);
    }
    if (!root.querySelectorAll) return;

    if (budget.svgs > 0) {
      const svgs = root.querySelectorAll("svg");
      const svgLimit = Math.min(svgs.length, budget.svgs);
      for (let i = 0; i < svgLimit; i++) {
        budget.svgs--;
        markColoredSvg(svgs[i]);
      }
    }

    if (budget.bg > 0) {
      const nodes = root.querySelectorAll("*");
      for (let i = 0; i < nodes.length && budget.bg > 0; i++) {
        const el = nodes[i];
        if (el.children.length === 0 && !isSkippableAdOrMeta(el)) {
          budget.bg--;
          markLeafBackground(el);
        }
      }
    }

    fixMenuTextContrast(root);
  }

  function cancelPendingMediaFlush() {
    if (mediaTimer) {
      clearTimeout(mediaTimer);
      mediaTimer = null;
    }
    if (idleHandle !== null && typeof window.cancelIdleCallback === "function") {
      window.cancelIdleCallback(idleHandle);
      idleHandle = null;
    }
  }

  function flushPendingMedia() {
    mediaTimer = null;
    idleHandle = null;
    if (!enabled || !pendingMediaRoots || pendingMediaRoots.length === 0) {
      pendingMediaRoots = null;
      return;
    }
    if (isActivelyScrolling()) {
      scheduleMediaFlush();
      return;
    }
    const roots = pendingMediaRoots;
    pendingMediaRoots = null;
    const budget = { bg: MAX_BG_CHECKS_PER_BATCH, svgs: MAX_SVGS_PER_BATCH };
    for (let i = 0; i < roots.length; i++) {
      if (budget.bg <= 0 && budget.svgs <= 0) break;
      const root = roots[i];
      if (!root || !root.isConnected) continue;
      markSubtree(root, budget);
    }
  }

  function scheduleMediaFlush() {
    if (mediaTimer || idleHandle !== null || !pendingMediaRoots) return;
    const waitMs = Math.max(180, scrollingUntil - Date.now());
    mediaTimer = setTimeout(() => {
      mediaTimer = null;
      if (!enabled || !pendingMediaRoots) return;
      if (isActivelyScrolling()) {
        scheduleMediaFlush();
        return;
      }
      if (hasIdleCallback) {
        idleHandle = window.requestIdleCallback(flushPendingMedia, { timeout: 600 });
      } else {
        flushPendingMedia();
      }
    }, waitMs);
  }

  function queueMediaRoot(node) {
    if (!node || isSkippableAdOrMeta(node)) return;
    if (!pendingMediaRoots) pendingMediaRoots = [];
    if (pendingMediaRoots.length >= MAX_QUEUED_ROOTS) return;
    // Dedupe nested roots so a parent and its children are not scanned twice.
    for (let i = 0; i < pendingMediaRoots.length; i++) {
      const existing = pendingMediaRoots[i];
      if (existing === node || (existing.contains && existing.contains(node))) return;
    }
    pendingMediaRoots.push(node);
  }

  function stopMediaObserver() {
    if (mediaObserver) {
      mediaObserver.disconnect();
      mediaObserver = null;
    }
    cancelPendingMediaFlush();
    stopScrollListener();
    pendingMediaRoots = null;
  }

  function startMediaObserver() {
    if (mediaObserver || !document.documentElement) return;
    startScrollListener();
    mediaObserver = new MutationObserver((mutations) => {
      if (!enabled) return;
      for (let m = 0; m < mutations.length; m++) {
        const added = mutations[m].addedNodes;
        if (!added || added.length === 0) continue;
        for (let i = 0; i < added.length; i++) {
          const n = added[i];
          if (n.nodeType === 1) queueMediaRoot(n);
        }
      }
      if (pendingMediaRoots) scheduleMediaFlush();
    });
    // Observe childList only — avoids firing on every ad/animation class or style tick.
    mediaObserver.observe(document.documentElement, {
      childList: true,
      subtree: true,
    });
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
        RESET_QUERY + " { filter: none !important; }\n" +
        "[" + COLOR_FIX_ATTR + "='light-bg'] { color: #111111 !important; }\n" +
        "[" + COLOR_FIX_ATTR + "='dark-bg'] { color: #f0f0f0 !important; }\n";
      (document.head || document.documentElement).appendChild(style);
      created = true;
    }
    startMediaObserver();
    if (created) {
      const root = document.body || document.documentElement;
      markSubtree(root, { bg: MAX_BG_CHECKS_PER_BATCH, svgs: MAX_SVGS_PER_BATCH });
    }
  }

  function evaluate() {
    if (!enabled || !document.documentElement) {
      removeStyle();
      return;
    }
    if (isActivelyScrolling()) {
      scheduleEvaluate(EVAL_DEBOUNCE_MS);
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
    observer = new MutationObserver(() => scheduleEvaluate(EVAL_DEBOUNCE_MS));
    // Drop inline "style" to avoid full-page restyle flashes when ads toggle
    // scroll-lock or layout styles on html/body.
    const opts = {
      attributes: true,
      attributeFilter: ["class", "data-theme", "data-color-mode", "data-darkreader-mode"],
    };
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
