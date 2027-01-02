pub const SCRIPTS_TAB_SEARCH: &str = r##"
  /* ── Tab Search (Ctrl+Shift+A) ───────────────────────────────────── */
  let tabSearchIdx = 0;
  let tabSearchMatches = [];

  function ensureTabSearchDom() {
    if ($('tabSearchBackdrop')) return;
    const wrap = document.createElement('div');
    wrap.id = 'tabSearchBackdrop';
    wrap.className = 'tab-search-backdrop';
    wrap.onclick = closeTabSearch;
    wrap.innerHTML = `<div class="tab-search-card" onclick="event.stopPropagation()">
      <div class="tab-search-input-wrap">
        ${ph('magnifying-glass', 15)}
        <input id="tabSearchInput" class="tab-search-input" type="text" placeholder="Search open and recently closed tabs…" autocomplete="off" spellcheck="false" />
        <button class="icon-btn xs subtle" type="button" title="Close" onclick="closeTabSearch()">${ph('x', 13)}</button>
      </div>
      <div id="tabSearchList" class="tab-search-list"></div>
    </div>`;
    document.body.appendChild(wrap);
    const input = $('tabSearchInput');
    input.addEventListener('input', () => { tabSearchIdx = 0; renderTabSearch(); });
    input.addEventListener('keydown', (e) => {
      if (e.key === 'ArrowDown') {
        e.preventDefault();
        if (tabSearchMatches.length) { tabSearchIdx = (tabSearchIdx + 1) % tabSearchMatches.length; renderTabSearch(); }
      } else if (e.key === 'ArrowUp') {
        e.preventDefault();
        if (tabSearchMatches.length) { tabSearchIdx = (tabSearchIdx - 1 + tabSearchMatches.length) % tabSearchMatches.length; renderTabSearch(); }
      } else if (e.key === 'Enter') {
        e.preventDefault();
        pickTabSearch(tabSearchIdx);
      } else if (e.key === 'Escape') {
        e.preventDefault();
        closeTabSearch();
      }
    });
  }

  function openTabSearch() {
    ensureTabSearchDom();
    hideAllOverlays();
    tabSearchIdx = 0;
    const input = $('tabSearchInput');
    input.value = '';
    $('tabSearchBackdrop').classList.add('open');
    setOverlay(true);
    renderTabSearch();
    setTimeout(() => input.focus(), 20);
  }

  function closeTabSearch() {
    const el = $('tabSearchBackdrop');
    if (el) el.classList.remove('open');
    if (!document.querySelector('.modal-backdrop.open, .menu-backdrop.open, .dossier-backdrop.open')) setOverlay(false);
  }

  function renderTabSearch() {
    const list = $('tabSearchList');
    if (!list || !lastState) return;
    const q = (($('tabSearchInput') && $('tabSearchInput').value) || '').trim().toLowerCase();
    const match = (t) => !q || (t.title || '').toLowerCase().includes(q) || (t.url || '').toLowerCase().includes(q);
    const open = (lastState.tabs || []).filter(match).map((t) => ({ kind: 'open', id: t.id, title: t.title || t.url || 'New Tab', url: t.url || 'dab://home', is_private: t.is_private, is_pinned: t.is_pinned }));
    const closed = (lastState.closed_tabs || []).filter(match).map((c) => ({ kind: 'closed', title: c.title || c.url, url: c.url }));
    tabSearchMatches = [...open, ...closed];
    if (tabSearchIdx >= tabSearchMatches.length) tabSearchIdx = Math.max(0, tabSearchMatches.length - 1);
    if (!tabSearchMatches.length) {
      list.innerHTML = `<div class="tab-search-empty">No matching tabs</div>`;
      return;
    }
    let idx = 0;
    let html = '';
    if (open.length) {
      html += `<div class="tab-search-label">Open tabs (${open.length})</div>`;
      html += open.map((it) => {
        const cur = idx++;
        const icoName = it.is_private ? 'detective' : (it.is_pinned ? 'push-pin' : 'browsers');
        return `<button type="button" class="tab-search-item ${cur === tabSearchIdx ? 'active' : ''}" onclick="pickTabSearch(${cur})">
          ${ph(icoName, 14)}
          <span class="tab-search-meta"><strong>${escapeHtml(it.title)}</strong><span>${escapeHtml(hostOf(it.url) || it.url)}</span></span>
        </button>`;
      }).join('');
    }
    if (closed.length) {
      html += `<div class="tab-search-label">Recently closed</div>`;
      html += closed.map((it) => {
        const cur = idx++;
        return `<button type="button" class="tab-search-item ${cur === tabSearchIdx ? 'active' : ''}" onclick="pickTabSearch(${cur})">
          ${ph('clock-counter-clockwise', 14)}
          <span class="tab-search-meta"><strong>${escapeHtml(it.title)}</strong><span>${escapeHtml(hostOf(it.url) || it.url)}</span></span>
        </button>`;
      }).join('');
    }
    list.innerHTML = html;
  }

  function pickTabSearch(idx) {
    const it = tabSearchMatches[idx];
    if (!it) return;
    closeTabSearch();
    if (it.kind === 'open') send('switch_tab', { id: it.id });
    else send('navigate', { url: it.url });
  }
"##;
