part of 'browser_screen.dart';

/// Cached tab viewport and error/home view builders.
mixin _BrowserTabViewsMixin on
    _BrowserCoreMixin,
    _BrowserChromeMixin,
    _BrowserTabsMixin,
    _BrowserMediaMixin,
    _BrowserNavigationMixin,
    State<BrowserScreen> {
  Widget _cachedTabView(
    BrowserTabSession tab, {
    bool keyboardOpen = false,
    double bottomInset = 0,
    double devicePixelRatio = 1.0,
  }) {
    final isActive = tab.id == _activeTabId;
    final isHome = tab.isHome;
    final isInternal = tab.isInternalPage;
    final hasError = tab.pageError != null;
    final cached = _tabViewCache[tab.id];
    if (cached != null &&
        cached.isActive == isActive &&
        cached.isLoaded == tab.isLoaded &&
        cached.isHome == isHome &&
        !isInternal &&
        cached.isDesktopMode == tab.isDesktopMode &&
        cached.hasError == hasError &&
        (isHome || (cached.devicePixelRatio - devicePixelRatio).abs() < 0.001) &&
        (!isHome ||
            (cached.keyboardOpen == keyboardOpen &&
                cached.isFullScreen == _isFullScreen &&
                cached.bottomInset == bottomInset))) {
      return cached.view;
    }

    final view = _buildTabView(
      tab,
      keyboardOpen: keyboardOpen,
      bottomInset: bottomInset,
      devicePixelRatio: devicePixelRatio,
    );
    _tabViewCache[tab.id] = _CachedTabView(
      view: view,
      isActive: isActive,
      isLoaded: tab.isLoaded,
      isHome: isHome,
      isDesktopMode: tab.isDesktopMode,
      hasError: hasError,
      keyboardOpen: keyboardOpen,
      isFullScreen: _isFullScreen,
      bottomInset: bottomInset,
      devicePixelRatio: devicePixelRatio,
    );
    return view;
  }

  Widget _buildTabView(
    BrowserTabSession tab, {
    bool keyboardOpen = false,
    double bottomInset = 0,
    double devicePixelRatio = 1.0,
  }) {
    if (tab.isInternalPage) {
      final isTablet = ResponsiveLayout.isTablet(context);
      final isBottomBar = !isTablet &&
          AppearanceSettingsService.instance.toolbarPosition == ToolbarPosition.bottom;
      final topPad = isTablet
          ? _topBarHeight + TabletTabStrip.height
          : (isBottomBar ? 0.0 : BrowserUnifiedBar.barHeight);
      final bottomPad = keyboardOpen
          ? 0.0
          : ((!isTablet && isBottomBar)
              ? BrowserUnifiedBar.barHeight + bottomInset
              : bottomInset);
      Widget page;
      switch (tab.url) {
        case 'dab://settings':
          page = const SettingsScreen(embedded: true);
          break;
        case 'dab://downloads':
          page = const DownloadsScreen(embedded: true);
          break;
        case 'dab://bookmarks':
          page = const BookmarksScreen();
          break;
        case 'dab://history':
          page = const HistoryScreen();
          break;
        default:
          page = const SizedBox.shrink();
      }
      return Padding(
        key: ValueKey('${tab.id}_${tab.url}'),
        padding: EdgeInsets.only(top: topPad, bottom: bottomPad),
        child: page,
      );
    }
    if (tab.isHome) {
      final home = tab.isPrivate
          ? PrivateHomeView(onOpenUrl: _handleSubmit)
          : BrowserHomeView(
              onOpenUrl: _handleSubmit,
              onAddQuickLink: () => BrowserShortcutHelper.openAddQuickLink(context),
              onRemoveQuickLink: (item) => BrowserShortcutHelper.confirmRemoveQuickLink(context, item),
              onSearchBoxTap: (topOffset) => _openSearchOverlay(
                fromHome: true,
                initialTopOffset: topOffset,
              ),
              onVoiceSearch: _startVoiceSearch,
              quickLinks: QuickLinksService.instance.quickLinks,
            );
      if (_isFullScreen) return KeyedSubtree(key: ValueKey(tab.id), child: home);
      final isTablet = ResponsiveLayout.isTablet(context);
      final isBottomBar = !isTablet &&
          AppearanceSettingsService.instance.toolbarPosition == ToolbarPosition.bottom;
      return Padding(
        key: ValueKey(tab.id),
        padding: EdgeInsets.only(
          top: isTablet
              ? _topBarHeight + TabletTabStrip.height
              : (isBottomBar ? 0.0 : BrowserUnifiedBar.barHeight),
          bottom: keyboardOpen
              ? 0.0
              : ((!isTablet && isBottomBar)
                  ? BrowserUnifiedBar.barHeight + bottomInset
                  : bottomInset),
        ),
        child: home,
      );
    }
    if (!tab.isLoaded) return SizedBox.shrink(key: ValueKey(tab.id));
    final isActive = tab.id == _activeTabId;
    return Stack(
      key: ValueKey(tab.id),
      children: [
        BrowserTabViewport(
          key: ValueKey(tab.id),
            tab: tab,
            isActive: isActive,
            onUrlChanged: _onUrlUpdated,
            onDownloadPrompt: _promptDownload,
            onMediaDetected: _handleMediaDetected,
            onFinderResult: (cur, tot) => setState(() {
              _findCurrent = cur;
              _findTotal = tot;
            }),
            onContextMenu: _showContextMenu,
            onSearchSelectedText: (text) {
              final s = SearchEngineSettingsService.instance.settings;
              final searchUrl = UrlHelper.resolveInput(
                text,
                _selectedEngine,
                customQueryUrl: s.customEngineUrl,
                safeSearchMode: s.safeSearchMode,
              );
              if (searchUrl.isNotEmpty) {
                final switchToTab = TabSettingsService.instance.settings.openInNewTabBehavior ==
                    OpenInNewTabBehavior.switchToTab;
                _openInNewTab(
                  searchUrl,
                  parentTabId: tab.id,
                  parentIsPrivate: tab.isPrivate,
                  switchToTab: switchToTab,
                );
              }
            },
            onFullScreen: _setFullScreen,
            onChromeVisibilityChanged: _setChromeVisible,
            onLoadingProgressChanged: (progress) {
              // A disposed private tab can still deliver a queued progress
              // event; only the active tab may drive the loading bar.
              if (tab.id == _activeTabId) _loadProgressNotifier.value = progress;
            },
            onNavigationSettled: _schedulePersistTabs,
            onPageLoadStarted: _onPageReloadStarted,
            onAppLinkPrompt: _showAppLinkPrompt,
            onSync: () {
              if (_activeTab.pageError != null) _setChromeVisible(true);
              setState(() {});
            },
        ),
        if (tab.pageError != null)
          Builder(
            builder: (context) {
              final isTablet = ResponsiveLayout.isTablet(context);
              final isBottomBar = !isTablet &&
                  AppearanceSettingsService.instance.toolbarPosition == ToolbarPosition.bottom;
              final errorTopPad = _isFullScreen
                  ? 0.0
                  : (isTablet
                      ? _topBarHeight + TabletTabStrip.height
                      : (isBottomBar ? 0.0 : BrowserUnifiedBar.barHeight));
              final errorBottomPad = (_isFullScreen || keyboardOpen)
                  ? 0.0
                  : ((!isTablet && isBottomBar)
                      ? BrowserUnifiedBar.barHeight + bottomInset
                      : bottomInset);
              return Padding(
                padding: EdgeInsets.only(top: errorTopPad, bottom: errorBottomPad),
                child: BrowserErrorView(
                  error: tab.pageError!,
                  onReload: () {
                    setState(() => tab.pageError = null);
                    unawaited(tab.controller.retry());
                  },
                  onGoHome: _loadHome,
                  onProceedAnyway: tab.pageError!.isSecurityError
                      ? () {
                          final target = tab.pageError!.insecureFallbackUrl;
                          setState(() {
                            tab.pageError = null;
                            if (target.isNotEmpty) {
                              tab
                                ..url = target
                                ..requestedUrl = target;
                              if (isActive) _urlController.text = target;
                            }
                          });
                          tab.controller.proceedInsecure(target);
                        }
                      : null,
                ),
              );
            },
          ),
      ],
    );
  }
}
