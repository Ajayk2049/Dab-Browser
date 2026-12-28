pub const SCRIPTS_BOOKMARKS_BAR: &str = r##"
  /* ── Optional slim Bookmarks Bar (Ctrl+Shift+B) ──────────────────── */
  let lastBmBarSig = '';

  function toggleBookmarksBar() {
    send('toggle_bookmarks_bar');
  }

  function renderBookmarksBar(state) {
    const enabled = !!(state && state.bookmarks_bar_enabled);
    document.body.classList.toggle('bookmarks-bar-on', enabled);
    const barH = Number(state && state.toolbar_height) || 86;
    document.documentElement.style.setProperty('--toolbar-h', `${barH}px`);
    if (!enabled) return;

    const bar = $('bookmarksBar');
    if (!bar) return;
    const bms = (state && state.bookmarks) || [];
    const sig = JSON.stringify(bms.slice(0, 24).map((b) => [b.title, b.url]));
    if (sig === lastBmBarSig) return;
    lastBmBarSig = sig;
    if (!bms.length) {
      bar.innerHTML = `<span class="bm-bar-empty">No bookmarks yet — press Ctrl+D to add pages here.</span>`;
      return;
    }
    bar.innerHTML = bms.slice(0, 24).map((b) => {
      const host = hostOf(b.url) || b.url;
      const title = b.title || host;
      const src = isWebUrl(b.url) ? faviconUrl(b.url) : '';
      const icon = src
        ? `<img alt="" src="${escapeHtml(src)}" onerror="this.style.display='none'">`
        : ph('bookmark-simple', 12);
      return `<button type="button" class="bm-bar-item" title="${escapeAttr(title + ' — ' + b.url)}" onclick="nav('${escapeAttr(b.url)}')">
        ${icon}
        <span class="bm-bar-label">${escapeHtml(title)}</span>
      </button>`;
    }).join('');
  }
"##;
