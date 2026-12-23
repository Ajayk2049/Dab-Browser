/// Lightweight cosmetic ad-hiding and YouTube ad-skipper initialization script.
/// Respects `window.__dabAdblockEnabled` so toggling the toolbar shield takes
/// effect immediately without restarting the tab.
pub fn init_script(enabled: bool) -> String {
    let flag = if enabled { "true" } else { "false" };
    format!(
        r#"(function () {{
  window.__dabAdblockEnabled = {flag};
  const STYLE_ID = '__dab-adblock-style';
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

  function skipYouTubeAd() {{
    if (!window.__dabAdblockEnabled) return;
    if (!location.hostname.includes('youtube.com')) return;
    const skipBtn = document.querySelector(
      '.ytp-skip-ad-button, .ytp-ad-skip-button, .ytp-ad-skip-button-modern'
    );
    if (skipBtn) {{ skipBtn.click(); return; }}
    const player = document.querySelector('.html5-video-player');
    const video = document.querySelector('video.html5-main-video');
    if (player && player.classList.contains('ad-showing') && video) {{
      video.muted = true;
      if (Number.isFinite(video.duration) && video.duration > 0) {{
        video.currentTime = video.duration;
      }} else {{
        video.playbackRate = 16;
      }}
    }}
  }}

  window.__dabSetAdblockEnabled = function (next) {{
    window.__dabAdblockEnabled = !!next;
    syncStyle();
  }};

  document.addEventListener('DOMContentLoaded', syncStyle);
  const timer = setInterval(() => {{
    syncStyle();
    skipYouTubeAd();
  }}, 350);
  window.addEventListener('beforeunload', () => clearInterval(timer));
}})();"#
    )
}
