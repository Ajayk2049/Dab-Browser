part of 'browser_screen.dart';

/// Shared state and helpers used by every browser-screen concern.
///
/// This mixin owns the tab pools, controllers, notifiers and the small
/// cross-cutting helpers (persistence, cache pruning, toasts) that the
/// chrome, media, navigation and view mixins all need.
mixin _BrowserCoreMixin on State<BrowserScreen> {
  late final TextEditingController _urlController;
  late final FocusNode _urlFocusNode;
  late final AnimationController _chromeController;
  late final Animation<double> _chromeAnimation;
  final List<BrowserTabSession> _normalTabs = [], _privateTabs = [];
  final List<DetectedMedia> _detectedMedia = [];

  /// Reuse tab platform-view widgets while their structural inputs are
  /// unchanged. Page progress/title/media events then cost one small chrome
  /// rebuild instead of rebuilding every mounted GeckoView.
  final Map<String, _CachedTabView> _tabViewCache = {};
  final ValueNotifier<double?> _loadProgressNotifier = ValueNotifier<double?>(null);
  final ValueNotifier<int> _mediaVersionNotifier = ValueNotifier<int>(0);
  Timer? _mediaSyncTimer;
  Timer? _persistTabsTimer;
  bool _isPrivateMode = false, _isFindInPageVisible = false, _isFullScreen = false, _isAppFullScreen = false;
  bool _isChromeVisible = true, _isAddressBarFocused = false, _isTabsSheetOpen = false;
  bool _sessionRestored = false;
  String? _lastTabIdBeforeNewTab;
  String? _pendingShortcutAction;
  final ValueNotifier<bool> _menuOpenNotifier = ValueNotifier<bool>(false);
  final ValueNotifier<bool> _menuCardMountedNotifier = ValueNotifier<bool>(false);
  final ValueNotifier<bool> _menuPaintWarmupNotifier = ValueNotifier<bool>(false);
  bool get _isMenuOpen => _menuOpenNotifier.value;
  Widget? _menuOverlayWidget;
  String _menuOverlayKey = '';
  late String _activeTabId;
  String? _lastCheckedVideoId;
  String? _detectingVideoId;
  bool _isDetectingMedia = false;
  int _tabSequence = 0, _findCurrent = 0, _findTotal = 0;
  final String _tabIdEpoch = DateTime.now().microsecondsSinceEpoch.toRadixString(36);
  String _nextTabId() => 'tab-$_tabIdEpoch-${_tabSequence++}';
  String _findQuery = '';
  double? _fullscreenAspect;
  String? _fullscreenOrientation;
  bool? _lastChromeMetricsKeyboardOpen;
  String? _lastChromeMetricsToolbarPosition;
  int? _lastChromeMetricsSurfaceColor;

  SearchEngine get _selectedEngine => SearchEngineSettingsService.instance.settings.defaultEngine;
  List<BrowserTabSession> get _activeTabs => _isPrivateMode ? _privateTabs : _normalTabs;

  /// Keeps the native window shield in sync with the current tab pool.
  void _updatePrivateMode(bool active) {
    if (_isPrivateMode == active) return;
    _isPrivateMode = active;
    unawaited(_syncPrivateModeToNative(active));
  }

  Future<void> _syncPrivateModeToNative(bool active) async {
    try {
      await _channel.invokeMethod<void>('setPrivateSessionActive', {'active': active});
    } catch (_) {}
  }
  BrowserTabSession get _activeTab => _activeTabs.firstWhere(
        (t) => t.id == _activeTabId,
        orElse: () => _activeTabs.isNotEmpty ? _activeTabs.first : _createTab(_homeUrl, _isPrivateMode),
      );

  bool _isTabletViewport() {
    final views = WidgetsBinding.instance.platformDispatcher.views;
    if (views.isEmpty) return false;
    final view = views.first;
    final logicalSize = view.physicalSize / view.devicePixelRatio;
    return logicalSize.shortestSide >= 600;
  }

  BrowserTabSession _createTab([String url = _homeUrl, bool isPrivate = false, bool? isDesktopMode, String? insertAfterId]) {
    final desktop = isDesktopMode ?? _isTabletViewport();
    final tab = BrowserTabSession(id: _nextTabId(), controller: GeckoBrowserController(), url: url, isPrivate: isPrivate)
      ..isDesktopMode = desktop;
    final pool = isPrivate ? _privateTabs : _normalTabs;
    final afterIdx = insertAfterId == null ? -1 : pool.indexWhere((t) => t.id == insertAfterId);
    if (afterIdx >= 0 && afterIdx < pool.length - 1) {
      pool.insert(afterIdx + 1, tab);
    } else {
      pool.add(tab);
    }
    if (isPrivate) {
      _notifyPrivateCount();
    }
    return tab;
  }

  void _persistTabs() {
    if (!_sessionRestored) return;
    _persistTabsTimer?.cancel();
    TabPersistenceService.instance.saveSession(
      [
        for (final t in _normalTabs)
          if (!t.isHome && UrlHelper.isDisplayableWebUrl(t.url))
            TabPersistenceRecord(
              id: t.persistKey,
              url: t.url,
              title: t.title,
              lastAccessedAtMs: t.lastAccessedAtMs,
              isDesktopMode: t.isDesktopMode,
            ),
      ],
      activeTabUrl: _isPrivateMode || _activeTab.isHome || !UrlHelper.isDisplayableWebUrl(_activeTab.url) ? null : _activeTab.url,
    );
  }

  void _schedulePersistTabs() {
    if (_isPrivateMode) return;
    _persistTabsTimer?.cancel();
    _persistTabsTimer = Timer(const Duration(milliseconds: 150), () {
      if (mounted && !_isPrivateMode) _persistTabs();
    });
  }

  void _notifyPrivateCount() => _channel.invokeMethod('updatePrivateNotification', {'count': _privateTabs.length});

  void _syncLoadProgress() {
    _loadProgressNotifier.value = _activeTab.isLoading ? _activeTab.progress.clamp(0.05, 1.0) : null;
  }

  /// Push the current keyboard/theme metrics to the active GeckoView host.
  void _syncChromeMetrics({bool force = false}) {
    if (!mounted) return;
    final mq = MediaQuery.of(context);
    final keyboardOpen = mq.viewInsets.bottom > 0;
    final pos = ResponsiveLayout.isTablet(context)
        ? 'tablet'
        : AppearanceSettingsService.instance.toolbarPosition.name;
    final surfaceColor = Theme.of(context).colorScheme.surface.toARGB32();
    if (!force &&
        _lastChromeMetricsKeyboardOpen == keyboardOpen &&
        _lastChromeMetricsToolbarPosition == pos &&
        _lastChromeMetricsSurfaceColor == surfaceColor) {
      return;
    }
    _lastChromeMetricsKeyboardOpen = keyboardOpen;
    _lastChromeMetricsToolbarPosition = pos;
    _lastChromeMetricsSurfaceColor = surfaceColor;
    // Sync only the active web tab to avoid waking background PlatformViews.
    if (!_activeTab.isHome && !_activeTab.isInternalPage) {
      unawaited(
        _activeTab.controller.setChromeMetrics(
          keyboardOpen: keyboardOpen,
          toolbarPosition: pos,
          surfaceColor: surfaceColor,
        ),
      );
    }
  }

  void _syncForceDark() {
    if (!mounted) return;
    final mode = AppearanceSettingsService.instance.themeMode;
    final isDark = mode == ThemeMode.dark ||
        (mode == ThemeMode.system &&
            MediaQuery.platformBrightnessOf(context) == Brightness.dark);
    unawaited(
      WebExtensionService.instance.setForceDark(
        enabled: isDark,
        preferredColorScheme: mode.name,
      ),
    );
  }

  void _syncData() {
    // Only home content changed; keep live GeckoView widgets cached.
    _tabViewCache.removeWhere((_, cached) => cached.isHome);
    _syncChromeMetrics();
    _syncForceDark();
    if (mounted) setState(() {});
  }

  void _showToast(String message, {IconData? icon}) {
    if (!mounted) return;
    BrowserToast.show(context, message: message, icon: icon);
  }

  Future<void> _promptDownload(String url) async => BrowserShortcutHelper.promptDownload(context, url);

  Future<String?> _invokeVoiceSearch() async {
    try {
      final spoken = await _channel.invokeMethod<String>('startVoiceSearch');
      final query = spoken?.trim() ?? '';
      return query.isEmpty ? null : query;
    } on PlatformException catch (e) {
      if (!mounted) return null;
      if (e.code == 'UNAVAILABLE') {
        _showToast('Voice search is not available on this device', icon: PhosphorIcons.microphoneSlash);
      } else {
        _showToast('Could not start voice search', icon: PhosphorIcons.microphoneSlash);
      }
      return null;
    } catch (_) {
      if (!mounted) return null;
      _showToast('Could not start voice search', icon: PhosphorIcons.microphoneSlash);
      return null;
    }
  }

  void _pruneTabViewCache() {
    final liveIds = <String>{
      for (final t in _normalTabs) t.id,
      for (final t in _privateTabs) t.id,
    };
    _tabViewCache.removeWhere((id, _) => !liveIds.contains(id));
  }
}

/// Structural inputs that require rebuilding a tab's platform-view widget.
class _CachedTabView {
  final Widget view;
  final bool isActive;
  final bool isLoaded;
  final bool isHome;
  final bool isDesktopMode;
  final bool hasError;
  final bool keyboardOpen;
  final bool isFullScreen;
  final double bottomInset;
  final double devicePixelRatio;

  const _CachedTabView({
    required this.view,
    required this.isActive,
    required this.isLoaded,
    required this.isHome,
    required this.isDesktopMode,
    required this.hasError,
    required this.keyboardOpen,
    required this.isFullScreen,
    required this.bottomInset,
    this.devicePixelRatio = 1.0,
  });
}
