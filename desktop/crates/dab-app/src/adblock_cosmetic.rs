/// Brave-style YouTube ad blocker:
/// 1. Prunes `adPlacements`, `playerAds`, `adSlots`, and `adBreakHeartbeatParams`
///    from `ytInitialPlayerResponse` and `JSON.parse` (same mechanism as uBlock /
///    Brave Shields `json-prune` scriptlets) so ads & Skip buttons never appear.
/// 2. Hides remaining ad slots with CSS.
/// 3. Keeps a lightweight fallback skipper if YouTube serves an out-of-band ad.
pub fn init_script(enabled: bool) -> String {
    let flag = if enabled { "true" } else { "false" };
    format!(
        r#"(function () {{
  window.__dabAdblockEnabled = {flag};
  const STYLE_ID = '__dab-adblock-style';
  const AD_KEYS = ['adPlacements', 'playerAds', 'adSlots', 'adBreakHeartbeatParams'];
  const CSS = `
    ytd-ad-slot-renderer,
    ytd-display-ad-renderer,
    ytd-promoted-sparkles-web-renderer,
    ytd-promoted-video-renderer,
    ytd-compact-promoted-video-renderer,
    ytd-banner-promo-renderer,
    ytd-statement-banner-renderer,
    ytd-in-feed-ad-layout-renderer,
    #player-ads,
    #masthead-ad,
    .ytp-ad-overlay-container,
    .ytp-ad-module .ytp-ad-player-overlay-instream-info,
    .ytd-mealbar-promo-renderer,
    ins.adsbygoogle {{
      display: none !important;
      visibility: hidden !important;
      height: 0 !important;
      min-height: 0 !important;
    }}
  `;

  function pruneAds(obj) {{
    if (!window.__dabAdblockEnabled || !obj || typeof obj !== 'object') return obj;
    for (let i = 0; i < AD_KEYS.length; i++) {{
      const k = AD_KEYS[i];
      if (k in obj) delete obj[k];
    }}
    if (obj.playerResponse && typeof obj.playerResponse === 'object') {{
      pruneAds(obj.playerResponse);
    }}
    return obj;
  }}

  // Install Brave/uBlock-style player JSON pruning on YouTube only.
  if (location.hostname.includes('youtube.com')) {{
    const origParse = JSON.parse;
    JSON.parse = function (text, reviver) {{
      const out = origParse.call(this, text, reviver);
      if (
        window.__dabAdblockEnabled &&
        typeof text === 'string' &&
        (text.indexOf('"adPlacements"') !== -1 || text.indexOf('"playerAds"') !== -1 || text.indexOf('"adSlots"') !== -1)
      ) {{
        pruneAds(out);
      }}
      return out;
    }};

    // Intercept initial player data before YouTube's player script reads it.
    let initialVal = window.ytInitialPlayerResponse;
    if (initialVal) pruneAds(initialVal);
    try {{
      Object.defineProperty(window, 'ytInitialPlayerResponse', {{
        configurable: true,
        get() {{ return initialVal; }},
        set(v) {{ initialVal = pruneAds(v); }}
      }});
    }} catch (_) {{}}
  }}

  function syncStyle() {{
    const existing = document.getElementById(STYLE_ID);
    if (!window.__dabAdblockEnabled) {{
      if (existing) existing.remove();
      return;
    }}
    if (!existing && document.head) {{
      const style = document.createElement('style');
      style.id = STYLE_ID;
      style.textContent = CSS;
      document.head.appendChild(style);
    }}
  }}

  let wasInAd = false;
  let savedMuted = false;
  let savedRate = 1;

  function clickVisibleSkip() {{
    const selectors = [
      '.ytp-skip-ad-button',
      '.ytp-ad-skip-button',
      '.ytp-ad-skip-button-modern',
      '.ytp-ad-skip-button-slot button',
      'button[id^="skip-button"]'
    ];
    for (const sel of selectors) {{
      const btn = document.querySelector(sel);
      if (btn && btn.offsetParent !== null && !btn.disabled) {{
        ['pointerdown', 'mousedown', 'pointerup', 'mouseup', 'click'].forEach((t) => {{
          btn.dispatchEvent(new MouseEvent(t, {{ bubbles: true, cancelable: true, view: window }}));
        }});
        return true;
      }}
    }}
    return false;
  }}

  function skipYouTubeAd() {{
    if (!window.__dabAdblockEnabled) return;
    if (!location.hostname.includes('youtube.com')) return;
    const player = document.getElementById('movie_player') || document.querySelector('.html5-video-player');
    const inAd = !!(player && (
      player.classList.contains('ad-showing') ||
      player.classList.contains('ad-interrupting')
    ));
    if (!inAd && !wasInAd) return;
    const video = document.querySelector('video.html5-main-video');
    if (inAd && video) {{
      if (!wasInAd) {{
        savedMuted = video.muted;
        savedRate = video.playbackRate > 0 && video.playbackRate <= 4 ? video.playbackRate : 1;
        wasInAd = true;
      }}
      if (clickVisibleSkip()) return;
      video.muted = true;
      if (Number.isFinite(video.duration) && video.duration > 0 && video.currentTime < video.duration - 0.1) {{
        video.currentTime = video.duration;
      }} else {{
        video.playbackRate = 16;
      }}
      clickVisibleSkip();
    }} else if (wasInAd && video) {{
      video.muted = savedMuted;
      video.playbackRate = savedRate;
      wasInAd = false;
    }}
  }}

  window.__dabSetAdblockEnabled = function (next) {{
    window.__dabAdblockEnabled = !!next;
    syncStyle();
  }};

  document.addEventListener('DOMContentLoaded', () => {{
    syncStyle();
    if (!location.hostname.includes('youtube.com')) return;
    const timer = setInterval(skipYouTubeAd, 500);
    window.addEventListener('beforeunload', () => clearInterval(timer));
  }});
}})();"#
    )
}
