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
    const items = (state && state.quick_links) || [];
    const sig = JSON.stringify(items.slice(0, 24).map((l) => [l.title, l.url]));
    if (sig === lastBmBarSig) return;
    lastBmBarSig = sig;
    if (!items.length) {
      bar.innerHTML = `<span class="bm-bar-empty">No shortcuts yet — press Ctrl+D to add pages here.</span>`;
      return;
    }
    bar.innerHTML = items.slice(0, 24).map((l) => {
      const host = hostOf(l.url) || l.url;
      const label = (l.title || '').trim();
      const src = isWebUrl(l.url) ? faviconUrl(l.url) : '';
      const icon = src
        ? `<img alt="" src="${escapeHtml(src)}" onerror="this.style.display='none'">`
        : ph('globe', 12);
      return `<button type="button" class="bm-bar-item" data-sc-id="${escapeAttr(l.id)}" title="${escapeAttr((label || host) + ' — ' + l.url)}" onclick="nav('${escapeAttr(l.url)}')" oncontextmenu="openShortcutCtx(event, '${escapeAttr(l.id)}')">
        ${icon}
        ${label ? `<span class="bm-bar-label">${escapeHtml(label)}</span>` : ''}
      </button>`;
    }).join('');
  }
"##;
