part of 'browser_screen.dart';

/// Tab pools, selection, session restore and the tabs sheet.
mixin _BrowserTabsMixin on _BrowserCoreMixin, _BrowserChromeMixin, State<BrowserScreen> {
  Future<void> _consumePendingExternalUrl() async {
    try {
      final url = await _channel.invokeMethod<String>('consumePendingExternalUrl');
      if (mounted && url != null && url.trim().isNotEmpty) {
        WidgetsBinding.instance.addPostFrameCallback((_) {
          if (mounted) _handleExternalUrl(url.trim());
        });
      }
    } catch (_) {}
  }

  void _handleExternalUrl(String url) {
    if (UrlHelper.isDownloadable(url)) {
      _promptDownload(url);
    } else if (UrlHelper.isDisplayableWebUrl(url)) {
      _openInNewTab(url, isPrivate: false);
    }
  }

  Future<void> _consumePendingShortcutAction() async {
    try {
      final action = await _channel.invokeMethod<String>('consumePendingShortcutAction');
      if (action != null && action.isNotEmpty) _handleShortcutAction(action);
    } catch (_) {}
  }

  void _handleShortcutAction(String action) {
    if (!_sessionRestored) {
      _pendingShortcutAction = action;
      return;
    }
    switch (action) {
      case 'new_tab':
        _newTab(false, true);
        break;
      case 'new_private_tab':
        _newTab(true, true);
        break;
    }
  }

  Future<void> _initAndRestoreSession() async {
    await Future.wait([
      HomepageSettingsService.instance.init(),
      TabSettingsService.instance.init(),
      RecentSearchesService.instance.init(),
    ]);
    final autoCloseDays = TabSettingsService.instance.settings.autoClosePeriod.days;
    final snapshot = await TabPersistenceService.instance.loadSession(
      autoCloseAfterDays: autoCloseDays,
    );
    if (!mounted) return;
    setState(() {
      final hasExternalOrUserTab = _normalTabs.any((t) => !t.isHome);
      final restoredTabs = <BrowserTabSession>[];
      for (final rec in snapshot.tabs) {
        // Never restore external schemes or transient engine documents.
        if (!UrlHelper.isDisplayableWebUrl(rec.url)) continue;
        final tab = BrowserTabSession(
          id: _nextTabId(),
          persistKey: rec.id.isNotEmpty ? rec.id : null,
          controller: GeckoBrowserController(),
          url: rec.url,
          lastAccessedAtMs: rec.lastAccessedAtMs,
        )
          ..title = rec.title
          ..isDesktopMode = rec.isDesktopMode
          ..shouldRestoreSessionState = true;
        _normalTabs.add(tab);
        restoredTabs.add(tab);
      }
      unawaited(
        GeckoBrowserHostBridge.pruneSessionStates([
          for (final t in restoredTabs) t.persistKey,
        ]),
      );

      if (!hasExternalOrUserTab) {
        final hs = HomepageSettingsService.instance.settings;
        if (hs.startupMode == StartupMode.continueLast && restoredTabs.isNotEmpty) {
          final target = snapshot.activeTabUrl != null
              ? restoredTabs.firstWhere(
                  (t) => t.url == snapshot.activeTabUrl,
                  orElse: () => restoredTabs.last,
                )
              : restoredTabs.last;
          // Drop the initial blank placeholder home tab so restored tabs remain the session.
          _normalTabs.removeWhere((t) => t.isHome && t.id == _activeTabId);
          if (_normalTabs.isEmpty) _createTab();
          target.lastAccessedAtMs = DateTime.now().millisecondsSinceEpoch;
          _activeTabId = target.id;
          _urlController.text = target.url;
        } else {
          final startupUrl = hs.resolvedStartupUrl;
          if (startupUrl != null && startupUrl.isNotEmpty) {
            _activeTab
              ..url = startupUrl
              ..requestedUrl = UrlHelper.isDisplayableWebUrl(startupUrl) ? startupUrl : ''
              ..lastAccessedAtMs = DateTime.now().millisecondsSinceEpoch;
            _urlController.text = startupUrl;
          }
        }
      }
      _activeTab.isLoaded = true;
      _sessionRestored = true;
      debugPrint(
        '[Tabs] restored ${restoredTabs.length}/${snapshot.tabs.length} '
        '(startupMode=${HomepageSettingsService.instance.settings.startupMode.name}, '
        'autoCloseDays=$autoCloseDays)',
      );
    });
    final pendingAction = _pendingShortcutAction;
    if (pendingAction != null) {
      _pendingShortcutAction = null;
      _handleShortcutAction(pendingAction);
    }
  }

  void _selectTab(String id, [bool? isPrivate]) {
    if (_isFindInPageVisible) {
      _isFindInPageVisible = false;
      _activeTab.controller.clearFindInPage();
    }
    final oldTab = _activeTab;
    _lastCheckedVideoId = null;
    if (id == _lastTabIdBeforeNewTab) {
      _lastTabIdBeforeNewTab = null;
    } else if (id != oldTab.id) {
      _lastTabIdBeforeNewTab = null;
    }
    setState(() {
      if (isPrivate != null) _updatePrivateMode(isPrivate);
      _activeTabId = id;
      _activeTab
        ..isLoaded = true
        ..lastAccessedAtMs = DateTime.now().millisecondsSinceEpoch;
      _urlController.text = _activeTab.isHome ? '' : _activeTab.url;
      _detectedMedia..clear()..addAll(_activeTab.isHome ? const [] : MediaSnifferService.instance.buildGenericItemsForPage(_activeTab.url, pageTitle: _activeTab.title));
    });
    _syncLoadProgress();
    _syncChromeMetrics(force: true);
    if (oldTab.id != _activeTab.id) {
      if (!oldTab.isHome) oldTab.controller.setActive(false);
      if (!_activeTab.isHome) _activeTab.controller.setActive(true);
      if (!_isPrivateMode) _persistTabs();
    }
    _setChromeVisible(true);
  }

  void _newTab([bool? isPrivate, bool focusAddressBar = true]) {
    if (_isFindInPageVisible) {
      _isFindInPageVisible = false;
      _activeTab.controller.clearFindInPage();
    }
    final oldTab = _activeTab;
    _lastCheckedVideoId = null;
    final priv = isPrivate ?? _isPrivateMode;
    _lastTabIdBeforeNewTab = (!oldTab.isHome && oldTab.isPrivate == priv)
        ? oldTab.id
        : null;
    setState(() {
      _updatePrivateMode(priv);
      final pool = priv ? _privateTabs : _normalTabs;
      // Only reuse an untouched blank Home tab (never one that previously held
      // a live GeckoSession, which could briefly show its old page).
      final existingHome = pool.cast<BrowserTabSession?>().firstWhere(
            (t) => t != null && t.isHome && !t.isLoaded,
            orElse: () => null,
          );
      _activeTabId = (existingHome ?? _createTab(_homeUrl, priv, null, oldTab.id)).id;
      _urlController.text = '';
      _detectedMedia.clear();
    });
    _syncLoadProgress();
    _syncChromeMetrics(force: true);
    if (oldTab.id != _activeTab.id && !oldTab.isHome) oldTab.controller.setActive(false);
    _setChromeVisible(true);
    if (focusAddressBar) {
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) {
          unawaited(_openSearchOverlayFromNewTab());
        }
      });
    }
  }

  Future<void> _openSearchOverlayFromNewTab() async {
    final result = await BrowserSearchOverlay.show(
      context,
      initialText: '',
      isHome: true,
      isPrivate: _isPrivateMode,
      initialEngine: _selectedEngine,
      onVoiceSearch: _invokeVoiceSearch,
    );
    if (!mounted || result == null || result.trim().isEmpty) return;
    final trimmed = result.trim();
    final lower = trimmed.toLowerCase();
    final customUrl = SearchEngineSettingsService.instance.settings.customEngineUrl;
    final safeSearch = SearchEngineSettingsService.instance.settings.safeSearchMode;
    final resolvedUrl = UrlHelper.resolveInput(
      trimmed,
      _selectedEngine,
      customQueryUrl: customUrl,
      safeSearchMode: safeSearch,
    );
    if (resolvedUrl.isEmpty) return;
    final isDirectUrl = lower.startsWith('http://') ||
        lower.startsWith('https://') ||
        lower.startsWith('file://') ||
        lower.startsWith('about:') ||
        resolvedUrl == 'http://$trimmed' ||
        resolvedUrl == 'https://$trimmed';
    if (!isDirectUrl && !_isPrivateMode) {
      unawaited(RecentSearchesService.instance.recordSearch(trimmed));
    }
    if (UrlHelper.isDownloadable(resolvedUrl)) {
      unawaited(_promptDownload(resolvedUrl));
      return;
    }
    if (Uri.tryParse(resolvedUrl) == null) return;
    unawaited(_activeTab.controller.loadUrl(resolvedUrl));
    setState(() {
      _activeTab
        ..isLoaded = true
        ..error = null
        ..pageError = null
        ..url = resolvedUrl
        ..requestedUrl = resolvedUrl
        ..lastAccessedAtMs = DateTime.now().millisecondsSinceEpoch;
      _urlController.text = resolvedUrl;
      _detectedMedia.clear();
    });
    _setChromeVisible(true);
    if (!_isPrivateMode) _persistTabs();
  }

  void _handleNativeNewTabRequested(Map<String, dynamic> payload) {
    final tabId = (payload['tabId'] as String? ?? '').trim();
    final url = (payload['url'] as String? ?? '').trim();
    if (tabId.isEmpty || url.isEmpty) return;
    final parentTabId = payload['parentTabId'] as String?;
    final parentIsPrivate = payload['parentIsPrivate'] as bool? ?? _isPrivateMode;
    final isPrivate = payload['isPrivate'] as bool? ?? parentIsPrivate;
    final isDesktopMode = payload['isDesktopMode'] as bool? ?? _isTabletViewport();
    final allExisting = [..._normalTabs, ..._privateTabs];
    if (allExisting.any((t) => t.id == tabId)) return;

    if (_isFindInPageVisible) {
      _isFindInPageVisible = false;
      _activeTab.controller.clearFindInPage();
    }
    final oldTab = _activeTab;
    _lastCheckedVideoId = null;
    _lastTabIdBeforeNewTab = null;

    final tab = BrowserTabSession(
      id: tabId,
      controller: GeckoBrowserController(),
      url: url,
      isPrivate: isPrivate,
      parentTabId: parentTabId,
      parentIsPrivate: parentIsPrivate,
    )
      ..isDesktopMode = isDesktopMode
      ..isLoaded = true;

    setState(() {
      _updatePrivateMode(isPrivate);
      final pool = isPrivate ? _privateTabs : _normalTabs;
      final afterIdx = parentTabId == null ? -1 : pool.indexWhere((t) => t.id == parentTabId);
      if (afterIdx >= 0 && afterIdx < pool.length - 1) {
        pool.insert(afterIdx + 1, tab);
      } else {
        pool.add(tab);
      }
      if (isPrivate) _notifyPrivateCount();
      _activeTabId = tab.id;
      _urlController.text = url;
      _detectedMedia.clear();
    });
    _syncLoadProgress();
    _syncChromeMetrics(force: true);
    if (oldTab.id != tab.id && !oldTab.isHome) oldTab.controller.setActive(false);
    _setChromeVisible(true);
    if (!isPrivate) _persistTabs();
  }

  void _handleNativeCloseTabRequested(String tabId) {
    final normMatch = _normalTabs.any((t) => t.id == tabId);
    final privMatch = _privateTabs.any((t) => t.id == tabId);
    if (!normMatch && !privMatch) return;
    _closeTab(tabId, privMatch, true);
  }

  void _openInNewTab(
    String url, {
    bool? isPrivate,
    bool? isDesktopMode,
    String? parentTabId,
    bool? parentIsPrivate,
    bool switchToTab = true,
  }) {
    if (url.trim().isEmpty) return;
    if (switchToTab && _isFindInPageVisible) {
      _isFindInPageVisible = false;
      _activeTab.controller.clearFindInPage();
    }
    final oldTab = _activeTab;
    if (switchToTab) {
      _lastCheckedVideoId = null;
      _lastTabIdBeforeNewTab = null;
    }
    final priv = isPrivate ?? _isPrivateMode;
    late BrowserTabSession createdTab;
    setState(() {
      if (switchToTab) _updatePrivateMode(priv);
      createdTab = _createTab(url, priv, isDesktopMode, oldTab.id)
        ..isLoaded = switchToTab
        ..parentTabId = parentTabId
        ..parentIsPrivate = parentIsPrivate ?? oldTab.isPrivate;
      if (switchToTab) {
        _activeTabId = createdTab.id;
        _urlController.text = url;
        _detectedMedia.clear();
      }
    });
    if (switchToTab) {
      _syncLoadProgress();
      _syncChromeMetrics(force: true);
      if (oldTab.id != createdTab.id && !oldTab.isHome) oldTab.controller.setActive(false);
      _setChromeVisible(true);
    } else if (mounted) {
      BrowserToast.show(
        context,
        message: priv ? 'Opened in private tab' : 'Opened in new tab',
        icon: priv ? PhosphorIcons.detective : PhosphorIcons.tabs,
        actionLabel: 'Switch',
        duration: const Duration(seconds: 3),
        onAction: () => _selectTab(createdTab.id, priv),
      );
    }
    if (!priv) _persistTabs();
  }

  void _closeTab(String id, [bool? isPrivate, bool silent = false]) {
    _lastCheckedVideoId = null;
    RecentlyClosedTab? closedRecord;
    final wasActiveClose = id == _activeTabId;
    setState(() {
      final priv = isPrivate ?? _isPrivateMode;
      final pool = priv ? _privateTabs : _normalTabs;
      final idx = pool.indexWhere((t) => t.id == id);
      if (idx < 0) return;
      final closed = pool.removeAt(idx);
      if (!priv && !closed.isHome) {
        unawaited(GeckoBrowserHostBridge.deleteSessionState(closed.persistKey));
      }
      if (!silent && !priv && !closed.isHome && closed.url.isNotEmpty) {
        closedRecord = RecentlyClosedTab(
          url: closed.url,
          title: closed.title,
          isDesktopMode: closed.isDesktopMode,
        );
      }
      if (priv) _notifyPrivateCount();
      final parentPool = closed.parentIsPrivate ? _privateTabs : _normalTabs;
      final hasLiveParent = wasActiveClose &&
          closed.parentTabId != null &&
          parentPool.any((t) => t.id == closed.parentTabId);
      if (hasLiveParent) {
        _updatePrivateMode(closed.parentIsPrivate);
        _activeTabId = closed.parentTabId!;
      } else if (priv && pool.isEmpty && _isPrivateMode) {
        // Closing the last private tab leaves private mode.
        _updatePrivateMode(false);
        if (_normalTabs.isEmpty) _createTab();
        _activeTabId = _normalTabs.last.id;
      } else if (priv == _isPrivateMode && (wasActiveClose || !pool.any((t) => t.id == _activeTabId))) {
        // Only touch the active tab when the closed tab belongs to the
        // active pool; closing a background tab from the other pool must not
        // steal the active tab id or switch modes.
        if (pool.isEmpty) {
          _activeTabId = _createTab().id;
        } else {
          _activeTabId = pool[idx < pool.length ? idx : pool.length - 1].id;
        }
      }
      final newActive = _activeTab;
      final wasAlreadyLoaded = newActive.isLoaded;
      newActive
        ..isLoaded = true
        ..lastAccessedAtMs = DateTime.now().millisecondsSinceEpoch;
      _urlController.text = newActive.isHome ? '' : newActive.url;
      _detectedMedia.clear();
      if (!priv) _persistTabs();
      if (!wasAlreadyLoaded) {
        // Newly promoted tab will attach itself once GeckoBrowserView finishes ensureSession.
        _tabViewCache.remove(newActive.id);
      }
    });
    _syncLoadProgress();
    _syncChromeMetrics(force: true);
    _pruneTabViewCache();
    if (!_activeTab.isHome) _activeTab.controller.setActive(true);
    _setChromeVisible(true);
    if (closedRecord != null && mounted) {
      final rec = closedRecord!;
      BrowserToast.show(
        context,
        message: 'Closed "${rec.displayTitle}"',
        icon: PhosphorIcons.tabs,
        actionLabel: 'Undo',
        top: _isTabsSheetOpen ? true : null,
        duration: const Duration(seconds: 3),
        onAction: () {
          if (_isTabsSheetOpen && mounted) {
            Navigator.of(context).maybePop();
          }
          _reopenClosedTab(rec);
        },
      );
    }
  }

  void _reopenClosedTab(RecentlyClosedTab rec) {
    _openInNewTab(rec.url, isPrivate: false, isDesktopMode: rec.isDesktopMode);
  }

  void _closeAllNormalTabs() {
    _lastCheckedVideoId = null;
    setState(() {
      _normalTabs.clear();
      unawaited(GeckoBrowserHostBridge.pruneSessionStates(const []));
      if (!_isPrivateMode) {
        _activeTabId = _createTab().id;
        _activeTab.isLoaded = true;
        _urlController.text = '';
      }
      _detectedMedia.clear();
      _persistTabs();
    });
    _syncLoadProgress();
    _syncChromeMetrics(force: true);
    _pruneTabViewCache();
    _setChromeVisible(true);
  }

  void _closeAllPrivateTabs() {
    _lastCheckedVideoId = null;
    setState(() {
      _privateTabs.clear();
      _notifyPrivateCount();
      if (_isPrivateMode) {
        _updatePrivateMode(false);
        if (_normalTabs.isEmpty) _createTab();
        _activeTabId = _normalTabs.last.id;
        _activeTab.isLoaded = true;
        _urlController.text = _activeTab.isHome ? '' : _activeTab.url;
      }
      _detectedMedia.clear();
    });
    // The removed private tab may have been mid-load; do not let its last
    // progress value keep the loading bar visible over the normal tab.
    _syncLoadProgress();
    _syncChromeMetrics(force: true);
    _pruneTabViewCache();
    _setChromeVisible(true);
    // Only dismiss the native privacy mask immediately if the activity is
    // currently resumed. When closed from the notification while minimized,
    // Flutter's background frame callback still runs before the surface is
    // recreated; leave the mask in place until AppLifecycleState.resumed.
    final lifecycle = WidgetsBinding.instance.lifecycleState;
    if (lifecycle == null || lifecycle == AppLifecycleState.resumed) {
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) unawaited(_notifyBrowserUiFrameReady());
      });
    }
  }

  Future<void> _notifyBrowserUiFrameReady() async {
    try {
      await _channel.invokeMethod<void>('browserUiFrameReady');
    } catch (_) {}
  }

  Future<void> _openTabsSheet() async {
    FocusManager.instance.primaryFocus?.unfocus();
    final playingTabId = await GeckoBrowserHostBridge.getPlayingTabId();
    if (!mounted) return;
    for (final t in _normalTabs) {
      t.isPlayingMedia = t.id == playingTabId;
    }
    for (final t in _privateTabs) {
      t.isPlayingMedia = t.id == playingTabId;
    }
    _isTabsSheetOpen = true;
    try {
      await BrowserShortcutHelper.openTabsSheet(
        context,
        normalTabs: [for (final t in _normalTabs) if (!t.isHome) t.info(isActive: !_isPrivateMode && t.id == _activeTabId)],
        privateTabs: [for (final t in _privateTabs) if (!t.isHome) t.info(isActive: _isPrivateMode && t.id == _activeTabId)],
        initialSegment: _isPrivateMode ? 1 : 0,
        onSelect: (id, priv) => _selectTab(id, priv),
        onClose: (id, priv) => _closeTab(id, priv),
        onNewTab: (priv) => _newTab(priv),
        onCloseAll: (priv) => priv ? _closeAllPrivateTabs() : _closeAllNormalTabs(),
      );
    } finally {
      _isTabsSheetOpen = false;
    }
  }
}
