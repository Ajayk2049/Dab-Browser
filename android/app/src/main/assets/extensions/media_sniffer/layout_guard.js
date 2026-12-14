/**
 * DAB Layout Guard - content script.
 *
 * Constrains oversized media elements (images, video, canvas, embeds) to
 * max-width: 100% in Mobile mode without clipping `html, body` or applying
 * CSS `zoom` to the root element (which can hide content or leave gaps).
 *
 * Disabled from Settings -> Browsing -> Page layout. Mobile mode only:
 * desktop mode pages are left untouched.
 */
(function () {
  "use strict";

  var APP = "dab.sniffer";
  var STYLE_ID = "dab-fit-media";
  var MEDIA_CSS = "img, video, canvas, embed, object{max-width:100% !important;}";

  var guardEnabled = false;
  var configSettled = false;

  function isMobileMode() {
    var ua = navigator.userAgent || "";
    if (ua.indexOf("X11; Linux x86_64") !== -1) return false;
    return (
      ua.indexOf("Mobile") !== -1 ||
      ua.indexOf("Tablet") !== -1 ||
      ua.indexOf("Android") !== -1
    );
  }

  function applyMediaRule() {
    if (!guardEnabled || !isMobileMode() || document.getElementById(STYLE_ID)) return;
    try {
      var style = document.createElement("style");
      style.id = STYLE_ID;
      style.textContent = MEDIA_CSS;
      (document.head || document.documentElement).appendChild(style);
    } catch (e) {}
  }

  function settleConfig(enabled) {
    if (configSettled) return;
    configSettled = true;
    guardEnabled = enabled !== false;
    if (guardEnabled) {
      applyMediaRule();
      document.addEventListener("DOMContentLoaded", applyMediaRule, { once: true });
    }
  }

  function readConfig() {
    try {
      var request = browser.runtime.sendNativeMessage(APP, {
        type: "getLayoutGuardConfig"
      });
      if (request && typeof request.then === "function") {
        request.then(function (config) {
          settleConfig(config && config.enabled);
        }, function () {
          settleConfig(true);
        });
      } else {
        settleConfig(true);
      }
    } catch (e) {
      settleConfig(true);
    }
  }

  readConfig();
  setTimeout(function () {
    if (!configSettled) settleConfig(true);
  }, 800);
})();
