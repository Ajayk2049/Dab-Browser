pub const SCRIPTS_DOSSIER_FILES: &str = r##"
  function dossierRenderTorrentFilesSummary() {
    if (!dossierState || dossierState.kind !== 'torrent') return;
    const files = dossierState.torrentFiles || [];
    const card = $('dossierTfilesCard');
    const ico = $('dossierTfilesIco');
    const title = $('dossierTfilesTitle');
    const sub = $('dossierTfilesSub');
    const caret = $('dossierTfilesCaret');
    if (!card || !ico || !title || !sub) return;
    if (dossierState.inspecting && !files.length) {
      card.disabled = true;
      ico.innerHTML = `<span class="grabber-spinner" style="width:14px;height:14px;"></span>`;
      title.textContent = 'Fetching torrent file list…';
      sub.textContent = 'Connecting to peers & trackers';
      if (caret) caret.hidden = true;
      return;
    }
    if (!files.length) {
      card.disabled = true;
      ico.innerHTML = ph('folder-open', 16);
      title.textContent = 'All torrent files will be downloaded';
      sub.textContent = 'Metadata resolves automatically after start';
      if (caret) caret.hidden = true;
      return;
    }
    const sel = dossierState.selectedIndices;
    const selFiles = files.filter((f) => sel.has(f.index));
    const selBytes = selFiles.reduce((acc, f) => acc + (Number(f.size_bytes) || 0), 0);
    card.disabled = false;
    ico.innerHTML = ph('folder-open', 16);
    title.textContent = selFiles.length === files.length
      ? `All ${files.length} files selected`
      : `${selFiles.length} of ${files.length} files selected`;
    sub.textContent = `${formatBytes(selBytes)} • Click to choose files`;
    if (caret) caret.hidden = false;
  }

  window.__dabUpdateTorrentInspect = function(info) {
    if (!dossierState || dossierState.kind !== 'torrent' || !info) return;
    if (info.source && info.source !== dossierState.url) return;
    dossierState.inspecting = false;
    if (info.ok && Array.isArray(info.files) && info.files.length) {
      dossierState.torrentFiles = info.files;
      dossierState.selectedIndices = new Set(info.files.map((f) => f.index));
      dossierState.totalBytes = info.files.reduce((acc, f) => acc + (Number(f.size_bytes) || 0), 0) || Number(info.total_bytes) || 0;
      if (!dossierState.userEditedName && info.name) {
        dossierState.fileName = String(info.name);
      }
    }
    dossierRenderTorrentFilesSummary();
    dossierSyncHeader();
    dossierApplyManifest();
  };

  function dossierRenderPickerList() {
    if (!dossierState) return;
    const files = dossierState.torrentFiles || [];
    const draft = dossierState.draftIndices;
    const selFiles = files.filter((f) => draft.has(f.index));
    const selBytes = selFiles.reduce((acc, f) => acc + (Number(f.size_bytes) || 0), 0);
    const sub = $('dossierPickerSub');
    if (sub) sub.textContent = `${selFiles.length} of ${files.length} selected • ${formatBytes(selBytes)}`;
    const allChk = $('dossierPickAllChk');
    if (allChk) allChk.checked = files.length > 0 && selFiles.length === files.length;
    const applyBtn = $('dossierPickerApplyBtn');
    if (applyBtn) {
      applyBtn.disabled = selFiles.length === 0;
      applyBtn.textContent = `Apply (${selFiles.length} selected • ${formatBytes(selBytes)})`;
    }
    const list = $('dossierPickerList');
    if (!list) return;
    list.innerHTML = files.map((f) => {
      const checked = draft.has(f.index);
      const pathStr = String(f.path || '');
      const showSub = pathStr && pathStr !== f.name;
      return `<label class="dossier-picker-row">
        <input type="checkbox" ${checked ? 'checked' : ''} onchange="toggleDossierFile(${f.index}, this.checked)" />
        <span class="dossier-picker-row-text">
          <strong>${escapeHtml(f.name)}</strong>
          ${showSub ? `<span>${escapeHtml(pathStr)}</span>` : ''}
        </span>
        <span class="dossier-picker-size">${formatBytes(f.size_bytes)}</span>
      </label>`;
    }).join('');
  }

  function openDossierFilePicker() {
    if (!dossierState || !dossierState.torrentFiles.length) return;
    dossierState.draftIndices = new Set(dossierState.selectedIndices);
    const mainScroll = document.querySelector('#downloadDossierModal .dossier-scroll');
    const mainActions = $('dossierMainActions');
    const pickerView = $('dossierPickerView');
    if (mainScroll) mainScroll.hidden = true;
    if (mainActions) mainActions.hidden = true;
    if (pickerView) pickerView.hidden = false;
    dossierRenderPickerList();
  }

  function closeDossierFilePicker() {
    const mainScroll = document.querySelector('#downloadDossierModal .dossier-scroll');
    const mainActions = $('dossierMainActions');
    const pickerView = $('dossierPickerView');
    if (pickerView) pickerView.hidden = true;
    if (mainScroll) mainScroll.hidden = false;
    if (mainActions) mainActions.hidden = false;
  }

  function toggleDossierFile(index, checked) {
    if (!dossierState) return;
    if (checked) dossierState.draftIndices.add(index);
    else dossierState.draftIndices.delete(index);
    dossierRenderPickerList();
  }

  function toggleDossierAllFiles(checked) {
    if (!dossierState) return;
    dossierState.draftIndices = checked
      ? new Set(dossierState.torrentFiles.map((f) => f.index))
      : new Set();
    dossierRenderPickerList();
  }

  function applyDossierFilePicker() {
    if (!dossierState || !dossierState.draftIndices.size) return;
    dossierState.selectedIndices = new Set(dossierState.draftIndices);
    dossierState.totalBytes = dossierState.torrentFiles
      .filter((f) => dossierState.selectedIndices.has(f.index))
      .reduce((acc, f) => acc + (Number(f.size_bytes) || 0), 0);
    dossierRenderTorrentFilesSummary();
    dossierApplyManifest();
    closeDossierFilePicker();
  }
"##;
