part of 'browser_screen.dart';

/// Screen layout, tab viewport composition and the overflow-menu overlay.
mixin _BrowserViewMixin on
    _BrowserCoreMixin,
    _BrowserChromeMixin,
    _BrowserTabsMixin,
    _BrowserMediaMixin,
    _BrowserNavigationMixin,
    _BrowserTabViewsMixin,
    State<BrowserScreen> {
  Widget _menuOverlay() {
    final padding = MediaQuery.paddingOf(context);
    final bottomInset = padding.bottom;
    final topInset = padding.top;
    // The menu must clear an open keyboard exactly like the bottom bar does.
    final keyboardInset = MediaQuery.viewInsetsOf(context).bottom;
    final isTablet = ResponsiveLayout.isTablet(context);
    final isBottomBar = !isTablet &&
        AppearanceSettingsService.instance.toolbarPosition == ToolbarPosition.bottom;
    final openFromTop = !isBottomBar;
    final isBookmarked = !_activeTab.isHome && BookmarksService.instance.isBookmarked(_activeTab.url);
    final key = '${_activeTab.canGoForward}|$_isAppFullScreen|${_activeTab.isHome}|${_activeTab.isDesktopMode}|$isBookmarked|$openFromTop|$bottomInset|$topInset|$keyboardInset';
    if (_menuOverlayWidget == null || _menuOverlayKey != key) {
      _menuOverlayKey = key;
      _menuOverlayWidget = BrowserMenuOverlay(
        canGoForward: _activeTab.canGoForward,
        isAppFullScreen: _isAppFullScreen,
        isHome: _activeTab.isHome,
        isDesktopMode: _activeTab.isDesktopMode,
        isBookmarked: isBookmarked,
        openFromTop: openFromTop,
        top: (isTablet ? _topBarHeight + TabletTabStrip.height : BrowserUnifiedBar.barHeight) + 6.0,
        bottom: keyboardInset + BrowserUnifiedBar.barHeight + (keyboardInset > 0 ? 0.0 : bottomInset) + 6.0,
        isOpenListenable: _menuOpenNotifier,
        onDismiss: _closeMenu,
        onSelected: (action) {
          _closeMenu();
          WidgetsBinding.instance.addPostFrameCallback((_) {
            if (mounted) _handleMenuAction(action);
          });
        },
      );
    }
    return _menuOverlayWidget!;
  }

  @override
  Widget build(BuildContext context) {
    final colorScheme = Theme.of(context).colorScheme;
    // Keep both pools mounted so switching normal/private does not tear down
    // the other pool's GeckoViews and reload every tab on return.
    final allTabs = [..._normalTabs, ..._privateTabs];
    final canReturnFromNewTab = _activeTab.isHome &&
        _lastTabIdBeforeNewTab != null &&
        _activeTabs.any((t) => t.id == _lastTabIdBeforeNewTab);
    final canDismissErrorToPrevious = _activeTab.pageError != null &&
        (_activeTab.lastCommittedUrl?.isNotEmpty ?? false) &&
        _activeTab.lastCommittedUrl != _activeTab.pageError!.uri;
    final hasLiveParentTab = !_activeTab.isHome &&
        _activeTab.parentTabId != null &&
        (_activeTab.parentIsPrivate ? _privateTabs : _normalTabs)
            .any((t) => t.id == _activeTab.parentTabId);
    final baseCanHandleBack = _isFullScreen ||
        _isAppFullScreen ||
        _isFindInPageVisible ||
        canDismissErrorToPrevious ||
        _activeTab.canGoBack ||
        hasLiveParentTab ||
        canReturnFromNewTab;
    final isCurrentBookmarked = BookmarksService.instance.isBookmarked(_activeTab.url);
    final keyboardOpen = MediaQuery.viewInsetsOf(context).bottom > 0;
    // The Gecko surface must never resize with the IME (surface resizes are
    // the root of the stale-frame overlay), so the Scaffold no longer avoids
    // the keyboard. Every Flutter overlay below owns the IME inset manually.
    final keyboardInset = keyboardOpen ? MediaQuery.viewInsetsOf(context).bottom : 0.0;
    final addressBarHasFocus = _urlFocusNode.hasFocus;
    final bottomBarKeyboardOffset = addressBarHasFocus ? keyboardInset : 0.0;
    final bottomInset = MediaQuery.paddingOf(context).bottom;
    final devicePixelRatio = MediaQuery.devicePixelRatioOf(context);
    final isTablet = ResponsiveLayout.isTablet(context);
    final isBottomBar = !isTablet &&
        AppearanceSettingsService.instance.toolbarPosition == ToolbarPosition.bottom;
    final effectiveBottomBarHeight = (isTablet || !isBottomBar) ? 0.0 : BrowserUnifiedBar.barHeight;
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final homeCanvas = isDark ? AppColors.homeBackgroundDark : AppColors.homeBackgroundLight;
    // The start page and the error page paint [homeCanvas] themselves, so the
    // status/address-bar strip must use the same color to avoid a visible seam.
    final usesCanvasBody = _activeTab.isHome || _activeTab.pageError != null;
    final barBgColor = _isPrivateMode ? AppColors.homeBackgroundDark : (usesCanvasBody ? homeCanvas : colorScheme.surface);
    final hideChrome = _isFullScreen;

    final activeWebTabId = (_activeTab.isHome || _activeTab.isInternalPage || !_activeTab.isLoaded)
        ? null
        : _activeTab.id;
    final hasAnyWebTab = allTabs.any((t) => !t.isHome && !t.isInternalPage && t.isLoaded);

    if (!_sessionRestored) {
      final splashBg = isDark ? AppColors.homeBackgroundDark : AppColors.homeBackgroundLight;
      return AnnotatedRegion<SystemUiOverlayStyle>(
        value: SystemUiOverlayStyle(
          statusBarColor: Colors.transparent,
          statusBarIconBrightness: isDark ? Brightness.light : Brightness.dark,
          statusBarBrightness: isDark ? Brightness.dark : Brightness.light,
          systemNavigationBarColor: splashBg,
          systemNavigationBarIconBrightness: isDark ? Brightness.light : Brightness.dark,
          systemNavigationBarDividerColor: Colors.transparent,
          systemNavigationBarContrastEnforced: false,
        ),
        child: Scaffold(
          backgroundColor: splashBg,
          body: const SizedBox.shrink(),
        ),
      );
    }

    final scaffold = Scaffold(
        backgroundColor: hideChrome ? Colors.black : barBgColor,
        resizeToAvoidBottomInset: false,
        body: SafeArea(
          top: !hideChrome,
          // The bottom bar owns the navigation-bar inset itself so its color
          // can extend to the physical screen edge (the inner SafeArea inside
          // BrowserUnifiedBar pads the bottom touch targets).
          bottom: false,
          left: !hideChrome,
          right: !hideChrome,
          child: Stack(
            children: [
              if (hasAnyWebTab)
                Positioned(
                  top: 0,
                  left: 0,
                  right: 0,
                  bottom: hideChrome ? 0.0 : bottomInset,
                  child: RepaintBoundary(
                    child: GeckoBrowserHostView(
                      key: ValueKey('gecko_host_${devicePixelRatio.toStringAsFixed(3)}'),
                      activeTabId: activeWebTabId,
                    ),
                  ),
                ),
              Positioned.fill(
                child: Padding(
                  // Flutter-rendered tab content (home, internal pages, error
                  // views) still avoids the keyboard exactly as before; the
                  // Gecko host below is exempt, which is the whole point.
                  padding: EdgeInsets.only(bottom: keyboardInset),
                  child: Stack(
                    children: [
                      // Use per-tab keyed Offstage slots instead of IndexedStack so
                      // closing a tab before the active tab never shifts an index
                      // integer or disrupts the active tab's widget/PlatformView layer.
                      for (final tab in allTabs)
                        Offstage(
                          key: ValueKey('tab_slot_${tab.id}'),
                          offstage: tab.id != _activeTab.id,
                          child: _cachedTabView(
                            tab,
                            keyboardOpen: keyboardOpen,
                            bottomInset: bottomInset,
                            devicePixelRatio: devicePixelRatio,
                          ),
                        ),
                    ],
                  ),
                ),
              ),
              if (!hideChrome && !_activeTab.isHome)
                FloatingMediaGrabberButton(
                  count: _detectedMedia.length,
                  loading: _isDetecting,
                  forceVisible: YoutubeGrabberService.extractVideoId(_activeTab.url) != null,
                  chromeAnimation: keyboardOpen ? null : _chromeAnimation,
                  bottomBarHeight: effectiveBottomBarHeight,
                  bottomInset: keyboardOpen ? bottomBarKeyboardOffset : bottomInset,
                  refreshListenable: _mediaVersionNotifier,
                  countBuilder: () => _detectedMedia.length,
                  forceVisibleBuilder: () => YoutubeGrabberService.extractVideoId(_activeTab.url) != null,
                  onTap: _openMediaGrabber,
                ),
              if (!hideChrome && isTablet)
                Positioned(
                  top: 0,
                  left: 0,
                  right: 0,
                  child: ClipRect(
                    child: SlideTransition(
                      position: _shouldPinChrome
                          ? const AlwaysStoppedAnimation<Offset>(Offset.zero)
                          : Tween<Offset>(
                              begin: const Offset(0, -1.0),
                              end: Offset.zero,
                            ).animate(_chromeAnimation),
                      child: RepaintBoundary(
                        child: ColoredBox(
                          color: barBgColor,
                          child: Column(
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              TabletTabStrip(
                                tabs: [
                                  for (final t in _activeTabs)
                                    if (!t.isHome) t.info(isActive: t.id == _activeTabId),
                                ],
                                activeTabId: _activeTabId,
                                isPrivate: _isPrivateMode,
                                onSelectTab: _selectTab,
                                onCloseTab: _closeTab,
                                onNewTab: () => _newTab(),
                                onTogglePrivate: () {
                                  final nextPrivate = !_isPrivateMode;
                                  final targetPool = nextPrivate ? _privateTabs : _normalTabs;
                                  if (targetPool.isEmpty) {
                                    _newTab(nextPrivate);
                                  } else {
                                    setState(() => _updatePrivateMode(nextPrivate));
                                    _selectTab(targetPool.first.id);
                                  }
                                },
                              ),
                              TabletNavigationBar(
                                canGoBack: _activeTab.canGoBack,
                                canGoForward: _activeTab.canGoForward,
                                isHome: _activeTab.isHome,
                                isPrivate: _isPrivateMode,
                                isAppFullScreen: _isAppFullScreen,
                                isDesktopMode: _activeTab.isDesktopMode,
                                canShare: !_activeTab.isHome && !_activeTab.isInternalPage && _activeTab.url.isNotEmpty,
                                onBack: () => _activeTab.controller.goBack(),
                                onForward: () => _activeTab.controller.goForward(),
                                onHome: _loadHome,
                                onShare: _sharePage,
                                onDownloads: _openDownloads,
                                onBookmarks: _openBookmarks,
                                onMenuAction: _handleMenuAction,
                                addressBar: BrowserAddressBar(
                                  controller: _urlController,
                                  focusNode: _urlFocusNode,
                                  onSubmitted: _handleSubmit,
                                  isBookmarked: !_activeTab.isHome && isCurrentBookmarked,
                                  onToggleBookmark: _activeTab.isHome ? null : _toggleBookmark,
                                  onOpenPageInfo: _openPageSecurity,
                                  onReload: () {
                                    if (!_activeTab.isHome) {
                                      setState(() => _activeTab.pageError = null);
                                      unawaited(_activeTab.controller.retry());
                                    }
                                  },
                                  onStop: _activeTab.isHome ? null : () => unawaited(_activeTab.controller.stop()),
                                  isLoading: _activeTab.isLoading,
                                  selectedEngine: _selectedEngine,
                                  onEngineChanged: (e) => SearchEngineSettingsService.instance.updateSettings((c) => c.copyWith(defaultEngine: e)),
                                  isHome: _activeTab.isHome,
                                  isPrivate: _isPrivateMode,
                                  onFocusChanged: (focused) {
                                    _isAddressBarFocused = focused;
                                    if (focused) _setChromeVisible(true);
                                  },
                                  onTapOverrideWithOffset: (topOffset) => unawaited(
                                    _openSearchOverlay(fromHome: _activeTab.isHome, initialTopOffset: topOffset),
                                  ),
                                ),
                              ),
                              ValueListenableBuilder<double?>(
                                valueListenable: _loadProgressNotifier,
                                builder: (context, loadProgress, _) {
                                  final isLoading = loadProgress != null || _activeTab.isLoading;
                                  if (!isLoading) return const SizedBox.shrink();
                                  final barValue = (loadProgress ?? (_activeTab.isLoading ? _activeTab.progress : 0.0)).clamp(0.05, 1.0);
                                  return RepaintBoundary(
                                    child: LinearProgressIndicator(
                                      value: barValue,
                                      minHeight: 2,
                                      color: colorScheme.primary,
                                      backgroundColor: colorScheme.surfaceContainerHighest,
                                    ),
                                  );
                                },
                              ),
                            ],
                          ),
                        ),
                      ),
                    ),
                  ),
                ),
              if (!hideChrome && !isTablet)
                Positioned(
                  top: isBottomBar ? null : 0,
                  // Ride above the keyboard only while editing the address bar;
                  // webpage inputs keep the bar behind the keyboard like Chrome/Firefox.
                  bottom: isBottomBar ? bottomBarKeyboardOffset : null,
                  left: 0,
                  right: 0,
                  child: ClipRect(
                    child: SlideTransition(
                      position: _shouldPinChrome
                          ? const AlwaysStoppedAnimation<Offset>(Offset.zero)
                          : Tween<Offset>(
                              begin: Offset(0, isBottomBar ? 1.0 : -1.0),
                              end: Offset.zero,
                            ).animate(_chromeAnimation),
                      child: RepaintBoundary(
                        child: Column(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            if (isBottomBar)
                              ValueListenableBuilder<double?>(
                                valueListenable: _loadProgressNotifier,
                                builder: (context, loadProgress, _) {
                                  final isLoading = loadProgress != null || _activeTab.isLoading;
                                  if (!isLoading) return const SizedBox.shrink();
                                  final barValue = (loadProgress ?? (_activeTab.isLoading ? _activeTab.progress : 0.0)).clamp(0.05, 1.0);
                                  return RepaintBoundary(
                                    child: LinearProgressIndicator(
                                      value: barValue,
                                      minHeight: 2,
                                      color: colorScheme.primary,
                                      backgroundColor: colorScheme.surfaceContainerHighest,
                                    ),
                                  );
                                },
                              ),
                            BrowserUnifiedBar(
                              controller: _urlController,
                              focusNode: _urlFocusNode,
                              onSubmitted: _handleSubmit,
                              isBookmarked: !_activeTab.isHome && isCurrentBookmarked,
                              onToggleBookmark: _activeTab.isHome ? null : _toggleBookmark,
                              onOpenPageInfo: _openPageSecurity,
                              onReload: () {
                                if (!_activeTab.isHome) {
                                  setState(() => _activeTab.pageError = null);
                                  unawaited(_activeTab.controller.retry());
                                }
                              },
                              onStop: _activeTab.isHome ? null : () => unawaited(_activeTab.controller.stop()),
                              isLoading: _activeTab.isLoading,
                              selectedEngine: _selectedEngine,
                              onEngineChanged: (e) => SearchEngineSettingsService.instance.updateSettings((c) => c.copyWith(defaultEngine: e)),
                              isHome: _activeTab.isHome,
                              isPrivate: _isPrivateMode,
                              onFocusChanged: (focused) {
                                _isAddressBarFocused = focused;
                                if (focused) _setChromeVisible(true);
                              },
                              onOpenSearchOverlayWithOffset: (topOffset) => unawaited(
                                _openSearchOverlay(fromHome: _activeTab.isHome, initialTopOffset: topOffset),
                              ),
                              onNewTab: () => _newTab(_isPrivateMode, false),
                              tabCount: _activeTabs.where((t) => !t.isHome).length,
                              onOpenTabs: _openTabsSheet,
                              onMenu: _openMenu,
                              onSwipeTab: _swipeSwitchTab,
                              isBottom: isBottomBar,
                              bottomInset: keyboardOpen ? 0.0 : bottomInset,
                            ),
                            if (!isBottomBar)
                              ValueListenableBuilder<double?>(
                                valueListenable: _loadProgressNotifier,
                                builder: (context, loadProgress, _) {
                                  final isLoading = loadProgress != null || _activeTab.isLoading;
                                  if (!isLoading) return const SizedBox.shrink();
                                  final barValue = (loadProgress ?? (_activeTab.isLoading ? _activeTab.progress : 0.0)).clamp(0.05, 1.0);
                                  return RepaintBoundary(
                                    child: LinearProgressIndicator(
                                      value: barValue,
                                      minHeight: 2,
                                      color: colorScheme.primary,
                                      backgroundColor: colorScheme.surfaceContainerHighest,
                                    ),
                                  );
                                },
                              ),
                          ],
                        ),
                      ),
                    ),
                  ),
                ),
              if (!hideChrome && _isFindInPageVisible)
                Positioned(
                  bottom: keyboardOpen ? keyboardInset : effectiveBottomBarHeight + bottomInset,
                  left: 0,
                  right: 0,
                  child: FindInPageBar(
                    currentMatch: _findCurrent,
                    totalMatches: _findTotal,
                    onQueryChanged: (q) {
                      _findQuery = q;
                      _activeTab.controller.findInPage(q, forward: true);
                    },
                    onNext: () => _findQuery.isNotEmpty ? _activeTab.controller.findInPage(_findQuery, forward: true) : null,
                    onPrevious: () => _findQuery.isNotEmpty ? _activeTab.controller.findInPage(_findQuery, forward: false) : null,
                    onClose: () {
                      setState(() => _isFindInPageVisible = false);
                      _activeTab.controller.clearFindInPage();
                    },
                  ),
                ),
              Positioned.fill(
                child: ListenableBuilder(
                  listenable: Listenable.merge([
                    _menuOpenNotifier,
                    _menuCardMountedNotifier,
                    _menuPaintWarmupNotifier,
                  ]),
                  builder: (context, _) {
                    if (!_menuCardMountedNotifier.value) {
                      return const SizedBox.shrink();
                    }
                    final isMenuOpen = _menuOpenNotifier.value;
                    final isWarming = _menuPaintWarmupNotifier.value;
                    return Offstage(
                      offstage: !isMenuOpen && !isWarming,
                      child: IgnorePointer(
                        ignoring: !isMenuOpen,
                        child: Opacity(
                          opacity: isMenuOpen ? 1.0 : 0.01,
                          child: _menuOverlay(),
                        ),
                      ),
                    );
                  },
                ),
              ),
            ],
          ),
        ),
      );
    final screen = ValueListenableBuilder<bool>(
      valueListenable: _menuOpenNotifier,
      child: scaffold,
      builder: (context, isMenuOpen, child) => PopScope(
        canPop: !(isMenuOpen || baseCanHandleBack),
        onPopInvokedWithResult: (didPop, _) {
          if (!didPop) {
            if (_isMenuOpen) {
              _closeMenu();
            } else if (_isFullScreen) {
              _activeTab.controller.exitFullScreen();
              _setFullScreen(false);
            } else if (_isAppFullScreen) {
              _toggleAppFullScreen();
            } else if (_isFindInPageVisible) {
              setState(() => _isFindInPageVisible = false);
              unawaited(_activeTab.controller.clearFindInPage());
            } else if (canDismissErrorToPrevious) {
              final prevUrl = _activeTab.lastCommittedUrl!;
              setState(() {
                _activeTab
                  ..pageError = null
                  ..error = null
                  ..isLoading = true
                  ..url = prevUrl
                  ..requestedUrl = prevUrl;
                _urlController.text = prevUrl;
              });
              _syncLoadProgress();
              _setChromeVisible(true);
              unawaited(_activeTab.controller.restoreCommittedUrl(prevUrl));
            } else if (_activeTab.canGoBack) {
              _activeTab.controller.goBack();
            } else if (hasLiveParentTab) {
              _closeTab(_activeTab.id, _activeTab.isPrivate, true);
            } else if (_lastTabIdBeforeNewTab != null) {
              final targetId = _lastTabIdBeforeNewTab!;
              _lastTabIdBeforeNewTab = null;
              if (_activeTabs.any((t) => t.id == targetId)) {
                _selectTab(targetId);
              }
            }
          }
        },
        child: child!,
      ),
    );
    // Keep the status/navigation icons legible now that the bars paint down to
    // the physical screen edges (private mode is dark even in a light theme).
    final darkSystemBars = isDark || _isPrivateMode;
    final systemBars = AnnotatedRegion<SystemUiOverlayStyle>(
      value: SystemUiOverlayStyle(
        statusBarColor: Colors.transparent,
        statusBarIconBrightness: darkSystemBars ? Brightness.light : Brightness.dark,
        statusBarBrightness: darkSystemBars ? Brightness.dark : Brightness.light,
        systemNavigationBarColor: darkSystemBars ? const Color(0xFF131620) : colorScheme.surfaceContainerLowest,
        systemNavigationBarIconBrightness: darkSystemBars ? Brightness.light : Brightness.dark,
        systemNavigationBarDividerColor: Colors.transparent,
        systemNavigationBarContrastEnforced: false,
      ),
      child: screen,
    );
    if (PlatformViewRendering.useHcpp) return systemBars;
    // No ripple/highlight animations over GeckoView on classic HC.
    return Theme(
      data: Theme.of(context).copyWith(splashFactory: NoSplash.splashFactory),
      child: systemBars,
    );
  }
}
