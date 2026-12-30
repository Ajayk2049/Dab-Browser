part of 'browser_screen.dart';

/// Address-bar navigation, menus, page actions and context-menu commands.
mixin _BrowserNavigationMixin
    on _BrowserCoreMixin, _BrowserChromeMixin, _BrowserTabsMixin, State<BrowserScreen> {
  void _handleSubmit(String rawInput) {
    if (rawInput == _homeUrl || rawInput == 'dab.app/home' || rawInput.trim().isEmpty) return _loadHome();
    final trimmed = rawInput.trim();
    final lower = trimmed.toLowerCase();
    final customUrl = SearchEngineSettingsService.instance.settings.customEngineUrl;
    final safeSearch = SearchEngineSettingsService.instance.settings.safeSearchMode;
    final resolvedUrl = UrlHelper.resolveInput(
      rawInput,
      _selectedEngine,
      customQueryUrl: customUrl,
      safeSearchMode: safeSearch,
    );
    if (resolvedUrl.isEmpty) return;
    if (UrlHelper.isDownloadable(resolvedUrl)) {
      _promptDownload(resolvedUrl);
      return;
    }
    if (Uri.tryParse(resolvedUrl) == null) return;
    final isDirectUrl = lower.startsWith('http://') ||
        lower.startsWith('https://') ||
        lower.startsWith('file://') ||
        lower.startsWith('about:') ||
        lower.startsWith('chrome://') ||
        lower.startsWith('view-source:') ||
        resolvedUrl == 'http://$trimmed' ||
        resolvedUrl == 'https://$trimmed';
    if (!isDirectUrl && !_isPrivateMode) {
      unawaited(RecentSearchesService.instance.recordSearch(trimmed));
    }
    _activeTab.controller.loadUrl(resolvedUrl);
    _lastCheckedVideoId = null;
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

  void _loadHome() {
    _lastCheckedVideoId = null;
    setState(() {
      _activeTab
        ..url = _homeUrl
        ..requestedUrl = ''
        ..title = 'Home'
        ..error = null
        ..pageError = null
        ..isLoading = false
        ..canGoForward = false
        ..parentTabId = null;
      _urlController.text = '';
      _detectedMedia.clear();
      if (!_isPrivateMode) _persistTabs();
    });
    _syncLoadProgress();
    _setChromeVisible(true);
  }

  Future<void> _showContextMenu(BrowserContextElement element) async {
    final action = await BrowserContextMenuSheet.show(context, element: element, isPrivateMode: _isPrivateMode);
    if (!mounted || action == null) return;
    final switchToTab = TabSettingsService.instance.settings.openInNewTabBehavior ==
        OpenInNewTabBehavior.switchToTab;
    switch (action) {
      case BrowserContextAction.openInNewTab:
        _openInNewTab(
          element.linkUri,
          parentTabId: _activeTab.id,
          parentIsPrivate: _activeTab.isPrivate,
          switchToTab: switchToTab,
        );
        break;
      case BrowserContextAction.openInPrivateTab:
        _openInNewTab(
          element.linkUri,
          isPrivate: true,
          parentTabId: _activeTab.id,
          parentIsPrivate: _activeTab.isPrivate,
          switchToTab: switchToTab,
        );
        break;
      case BrowserContextAction.copyLinkAddress:
        await Clipboard.setData(ClipboardData(text: element.linkUri));
        _showToast('Link address copied');
        break;
      case BrowserContextAction.copyLinkText:
        await Clipboard.setData(ClipboardData(text: element.textContent.trim()));
        _showToast('Link text copied');
        break;
      case BrowserContextAction.downloadLink:
        unawaited(_promptDownload(element.linkUri));
        break;
      case BrowserContextAction.shareLink:
        BrowserShortcutHelper.sharePage(element.linkUri, element.displayTitle);
        break;
      case BrowserContextAction.openMediaInNewTab:
        _openInNewTab(
          element.srcUri,
          parentTabId: _activeTab.id,
          parentIsPrivate: _activeTab.isPrivate,
          switchToTab: switchToTab,
        );
        break;
      case BrowserContextAction.saveMedia:
        unawaited(_promptDownload(element.srcUri));
        break;
      case BrowserContextAction.copyImage:
        unawaited(_copyImageToClipboard(element.srcUri));
        break;
      case BrowserContextAction.copyMediaAddress:
        await Clipboard.setData(ClipboardData(text: element.srcUri));
        _showToast(element.isImage ? 'Image address copied' : 'Media address copied');
        break;
      case BrowserContextAction.shareMedia:
        BrowserShortcutHelper.sharePage(element.srcUri, element.displayTitle);
        break;
    }
  }

  Future<AppLinkPromptDecision?> _showAppLinkPrompt(AppLinkPromptRequest request) async {
    if (!mounted) return null;
    final decision = await AppLinkPromptSheet.show(context, request: request);
    if (decision != null && decision.makeDefault) {
      await BrowserBehaviorSettingsService.instance.setAppLinksMode(
        decision.openInApp ? AppLinksMode.always : AppLinksMode.browser,
      );
    }
    return decision ?? const AppLinkPromptDecision(openInApp: false, makeDefault: false);
  }

  Future<void> _copyImageToClipboard(String url) async {
    try {
      final ok = await _channel.invokeMethod<bool>('copyImageToClipboard', {'url': url}) ?? false;
      _showToast(ok ? 'Image copied to clipboard' : 'Unable to copy image');
    } catch (_) {
      _showToast('Unable to copy image');
    }
  }

  Future<T?> _pushPausedRoute<T>(String route) async {
    if (!_activeTab.isHome) {
      unawaited(_activeTab.controller.setRoutePaused(true));
    }
    final res = await context.push<T>(route);
    if (mounted && !_activeTab.isHome) {
      unawaited(_activeTab.controller.setRoutePaused(false));
    }
    return res;
  }

  void _openInternalTab(String internalUrl) {
    _urlFocusNode.unfocus();
    final existing = _activeTabs.where((t) => t.url == internalUrl).firstOrNull;
    if (existing != null) {
      _selectTab(existing.id);
      return;
    }
    _newTab(null, false);
    setState(() => _activeTab.url = internalUrl);
  }

  Future<void> _openBookmarks() async {
    if (ResponsiveLayout.isTablet(context)) {
      _openInternalTab('dab://bookmarks');
      return;
    }
    final u = await _pushPausedRoute<String>('/bookmarks');
    if (u != null && u.isNotEmpty) _handleSubmit(u);
  }

  Future<void> _openHistory() async {
    if (ResponsiveLayout.isTablet(context)) {
      _openInternalTab('dab://history');
      return;
    }
    final u = await _pushPausedRoute<String>('/history');
    if (u != null && u.isNotEmpty) _handleSubmit(u);
  }

  Future<void> _openSettings() async {
    // Settings is always a standalone screen, on phones and tablets alike.
    // Keeping it as a browser tab on tablets left the tab strip/address bar
    // (and the previous page's GeckoView) composited around the settings
    // panes, which bleed through after rotation.
    final u = await _pushPausedRoute<String>('/settings');
    if (u != null && u.isNotEmpty) _handleSubmit(u);
  }

  Future<void> _openDownloads() async {
    if (ResponsiveLayout.isTablet(context)) {
      _openInternalTab('dab://downloads');
      return;
    }
    await _pushPausedRoute<void>('/downloads');
  }

  void _toggleDesktopMode() {
    if (_activeTab.isHome) return;
    final next = !_activeTab.isDesktopMode;
    setState(() => _activeTab.isDesktopMode = next);
    _activeTab.controller.setDesktopMode(next);
  }

  void _swipeSwitchTab(int delta) {
    final webTabs = _activeTabs.where((t) => !t.isHome).toList();
    if (webTabs.length <= 1) return;
    final idx = webTabs.indexWhere((t) => t.id == _activeTabId);
    if (idx < 0) return;
    final nextIdx = idx + delta;
    if (nextIdx < 0 || nextIdx >= webTabs.length) return;
    _selectTab(webTabs[nextIdx].id);
  }

  void _toggleQuickDarkMode() {
    final isCurrentlyDark = Theme.of(context).brightness == Brightness.dark;
    final nextMode = isCurrentlyDark ? ThemeMode.light : ThemeMode.dark;
    unawaited(AppearanceSettingsService.instance.setThemeMode(nextMode));
    unawaited(
      WebExtensionService.instance.setForceDark(
        enabled: nextMode == ThemeMode.dark,
        preferredColorScheme: nextMode.name,
      ),
    );
  }

  void _handleMenuAction(BrowserMenuAction action) {
    if (action == BrowserMenuAction.forward) {
      if (_activeTab.canGoForward) _activeTab.controller.goForward();
    } else if (action == BrowserMenuAction.refresh) {
      if (!_activeTab.isHome) {
        setState(() => _activeTab.pageError = null);
        unawaited(_activeTab.controller.retry());
      }
    } else if (action == BrowserMenuAction.newTab) {
      _newTab();
    } else if (action == BrowserMenuAction.newPrivateTab) {
      if (_activeTab.isHome && !_isPrivateMode) {
        final prevId = _activeTab.id;
        _newTab(true, false);
        _closeTab(prevId, false);
      } else {
        _newTab(true, true);
      }
    } else if (action == BrowserMenuAction.downloads) {
      unawaited(_openDownloads());
    } else if (action == BrowserMenuAction.bookmark) {
      if (!_activeTab.isHome) _toggleBookmark();
    } else if (action == BrowserMenuAction.darkMode) {
      _toggleQuickDarkMode();
    } else if (action == BrowserMenuAction.findInPage) {
      if (_activeTab.isHome) {
        _showToast('Open a webpage to find text', icon: PhosphorIcons.magnifyingGlassPlus);
      } else {
        setState(() {
          _isFindInPageVisible = true;
          _findCurrent = 0;
          _findTotal = 0;
        });
        _setChromeVisible(true);
      }
    } else if (action == BrowserMenuAction.desktopMode) {
      _toggleDesktopMode();
    } else if (action == BrowserMenuAction.fullScreen) {
      _toggleAppFullScreen();
    } else if (action == BrowserMenuAction.saveAsPdf) {
      unawaited(_saveActivePageAsPdf());
    } else if (action == BrowserMenuAction.printPage) {
      unawaited(_printActivePage());
    } else if (action == BrowserMenuAction.share) {
      _sharePage();
    } else if (action == BrowserMenuAction.addToHomeScreen) {
      unawaited(_addActivePageToHomeScreen());
    } else if (action == BrowserMenuAction.updateAvailable) {
      unawaited(context.push('/settings/update', extra: AppVersionService.instance.latestInfo));
    } else if (action == BrowserMenuAction.settings) {
      unawaited(_openSettings());
    } else if (action == BrowserMenuAction.bookmarks) {
      unawaited(_openBookmarks());
    } else if (action == BrowserMenuAction.history) {
      unawaited(_openHistory());
    }
  }

  Future<void> _saveActivePageAsPdf() async {
    if (_activeTab.isHome || _activeTab.url.isEmpty) return;
    _showToast('Saving page as PDF...');
    final fileName = await _activeTab.controller.saveAsPdf();
    if (!mounted) return;
    _showToast(fileName != null ? 'Saved $fileName to Downloads' : 'Unable to save page as PDF');
  }

  Future<void> _printActivePage() async {
    if (_activeTab.isHome || _activeTab.url.isEmpty) return;
    final ok = await _activeTab.controller.printPage();
    if (!mounted) return;
    if (!ok) _showToast('Unable to open print preview');
  }

  Future<void> _addActivePageToHomeScreen() async {
    if (_activeTab.isHome || _activeTab.url.isEmpty) return;
    try {
      final status = await _channel.invokeMethod<String>('addToHomeScreen', {
        'url': _activeTab.url,
        'title': _activeTab.title,
      });
      if (!mounted) return;
      if (status == 'requested') {
        _showToast('Shortcut prompt sent to home screen');
      } else if (status == 'unsupported') {
        _showToast('Your launcher does not support pinned shortcuts');
      } else {
        _showToast('Unable to create shortcut');
      }
    } catch (_) {
      _showToast('Unable to create shortcut');
    }
  }

  void _toggleBookmark() => BrowserShortcutHelper.toggleBookmark(context, _activeTab);
  void _sharePage() => BrowserShortcutHelper.sharePage(_activeTab.url, _activeTab.title);
  void _openPageSecurity() => PageSecuritySheet.show(context, url: _activeTab.url, title: _activeTab.title);

  Future<void> _startVoiceSearch() async {
    final query = await _invokeVoiceSearch();
    if (!mounted || query == null) return;
    _handleSubmit(query);
  }

  Future<void> _openSearchOverlay({
    required bool fromHome,
    double initialTopOffset = 0,
  }) async {
    final shouldPause = !_activeTab.isHome && !_activeTab.isInternalPage;
    if (shouldPause) {
      unawaited(_activeTab.controller.setRoutePaused(true));
    }
    final result = await BrowserSearchOverlay.show(
      context,
      initialText: fromHome ? '' : _urlController.text,
      isHome: fromHome,
      isPrivate: _isPrivateMode,
      initialEngine: _selectedEngine,
      initialTopOffset: initialTopOffset,
      initialScale: fromHome ? 0.96 : 0.94,
      onVoiceSearch: _invokeVoiceSearch,
    );
    if (mounted && shouldPause && !_activeTab.isHome) {
      unawaited(_activeTab.controller.setRoutePaused(false));
    }
    if (mounted && result != null && result.trim().isNotEmpty) {
      _handleSubmit(result);
    }
  }
}
