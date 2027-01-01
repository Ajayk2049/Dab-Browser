import 'package:flutter/services.dart';

/// Bridges the single shared [GeckoPlatformView] (`com.dab/geckoview_<id>`)
/// and the native [GeckoSessionManager] (`com.dab/gecko_sessions`).
class GeckoBrowserHostBridge {
  GeckoBrowserHostBridge._();

  static const MethodChannel _sessionsChannel = MethodChannel('com.dab/gecko_sessions');
  static MethodChannel? _hostChannel;
  static int? _hostViewId;
  static String? attachedTabId;

  static void setSessionEventHandler({
    void Function(Map<String, dynamic> payload)? onNewTabRequested,
    void Function(String tabId)? onCloseTabRequested,
  }) {
    if (onNewTabRequested == null && onCloseTabRequested == null) {
      _sessionsChannel.setMethodCallHandler(null);
      return;
    }
    _sessionsChannel.setMethodCallHandler((call) async {
      switch (call.method) {
        case 'onNewTabRequested':
          final args = call.arguments;
          if (args is Map) {
            onNewTabRequested?.call(Map<String, dynamic>.from(args));
          }
          break;
        case 'onCloseTabRequested':
          final args = call.arguments;
          if (args is Map) {
            final tabId = args['tabId'] as String? ?? '';
            if (tabId.isNotEmpty) onCloseTabRequested?.call(tabId);
          }
          break;
      }
    });
  }

  static void attachHost(int viewId) {
    _hostViewId = viewId;
    _hostChannel = MethodChannel('com.dab/geckoview_$viewId');
  }

  static void detachHost(int viewId) {
    if (_hostViewId != viewId) return;
    _hostViewId = null;
    _hostChannel = null;
    attachedTabId = null;
  }

  static Future<void> ensureSession({
    required String tabId,
    required bool isPrivate,
    required bool isDesktopMode,
    required double fontSizeFactor,
    required String initialUrl,
    String? persistKey,
    bool restoreSavedState = false,
  }) async {
    try {
      await _sessionsChannel.invokeMethod('ensureSession', {
        'tabId': tabId,
        'isPrivate': isPrivate,
        'isDesktopMode': isDesktopMode,
        'fontSizeFactor': fontSizeFactor,
        'initialUrl': initialUrl,
        if (!isPrivate && persistKey != null && persistKey.isNotEmpty) 'persistKey': persistKey,
        if (!isPrivate && restoreSavedState) 'restoreSavedState': true,
      });
    } catch (_) {}
  }

  static Future<void> deleteSessionState(String persistKey) async {
    if (persistKey.isEmpty) return;
    try {
      await _sessionsChannel.invokeMethod('deleteSessionState', {'persistKey': persistKey});
    } catch (_) {}
  }

  static Future<void> pruneSessionStates(List<String> keepKeys) async {
    try {
      await _sessionsChannel.invokeMethod('pruneSessionStates', {'keepKeys': keepKeys});
    } catch (_) {}
  }

  static Future<void> closeSession(String tabId) async {
    if (attachedTabId == tabId) attachedTabId = null;
    try {
      await _sessionsChannel.invokeMethod('closeSession', {'tabId': tabId});
    } catch (_) {}
  }

  static Future<String?> getPlayingTabId() async {
    try {
      final res = await _sessionsChannel.invokeMethod<String>('getPlayingTabId');
      return (res != null && res.isNotEmpty) ? res : null;
    } catch (_) {
      return null;
    }
  }

  static Future<void> attachTab(String? tabId) async {
    if (tabId == null || tabId.isEmpty) {
      await detachTab();
      return;
    }
    attachedTabId = tabId;
    try {
      await _hostChannel?.invokeMethod('attachTab', {'tabId': tabId});
    } catch (_) {}
  }

  static Future<void> detachTab() async {
    attachedTabId = null;
    try {
      await _hostChannel?.invokeMethod('detachTab');
    } catch (_) {}
  }

  static Future<void> setChromeVisible(bool visible) async {
    try {
      await _hostChannel?.invokeMethod('setChromeVisible', {'visible': visible});
    } catch (_) {}
  }

  static Future<void> setRoutePaused(bool paused) async {
    try {
      await _hostChannel?.invokeMethod('setRoutePaused', {'paused': paused});
    } catch (_) {}
  }

  static Future<void> setChromeMetrics({
    required bool keyboardOpen,
    String toolbarPosition = 'bottom',
    int? surfaceColor,
  }) async {
    try {
      await _hostChannel?.invokeMethod('setChromeMetrics', {
        'keyboardOpen': keyboardOpen,
        'toolbarPosition': toolbarPosition,
        'surfaceColor': ?surfaceColor,
      });
    } catch (_) {}
  }
}

/// Controller for interacting with a tab's native [GeckoSession] and the shared
/// [GeckoPlatformView] host.
class GeckoBrowserController {
  MethodChannel? _sessionChannel;
  String? _tabId;

  void bindSession(String tabId) {
    _tabId = tabId;
    _sessionChannel = MethodChannel('com.dab/gecko_session_$tabId');
  }

  void unbindSession([String? tabId]) {
    if (tabId != null && _tabId != tabId) return;
    _tabId = null;
    _sessionChannel = null;
  }

  Future<void> setActive(bool active, {bool? priorityHigh}) async {
    final tabId = _tabId;
    if (active) {
      if (tabId != null) await GeckoBrowserHostBridge.attachTab(tabId);
    } else if (tabId != null && GeckoBrowserHostBridge.attachedTabId == tabId) {
      await GeckoBrowserHostBridge.detachTab();
    }
  }

  Future<void> loadUrl(String url) async =>
      _sessionChannel?.invokeMethod('loadUrl', {'url': url});

  Future<void> proceedInsecure(String url) async =>
      _sessionChannel?.invokeMethod('proceedInsecure', {'url': url});

  Future<void> restoreCommittedUrl(String url) async =>
      _sessionChannel?.invokeMethod('restoreCommittedUrl', {'url': url});

  Future<void> goBack() async => _sessionChannel?.invokeMethod('goBack');
  Future<void> goForward() async => _sessionChannel?.invokeMethod('goForward');
  Future<void> reload() async => _sessionChannel?.invokeMethod('reload');
  Future<void> retry() async => _sessionChannel?.invokeMethod('retry');
  Future<void> stop() async => _sessionChannel?.invokeMethod('stop');
  Future<void> exitFullScreen() async => _sessionChannel?.invokeMethod('exitFullScreen');

  Future<void> setFontSizeFactor(double factor) async =>
      _sessionChannel?.invokeMethod('setFontSizeFactor', {'factor': factor});

  Future<void> setDesktopMode(bool enabled) async =>
      _sessionChannel?.invokeMethod('setDesktopMode', {'enabled': enabled});

  Future<void> findInPage(String text, {bool forward = true}) async =>
      _sessionChannel?.invokeMethod('findInPage', {'text': text, 'forward': forward});

  Future<void> clearFindInPage() async =>
      _sessionChannel?.invokeMethod('clearFindInPage');

  Future<String?> saveAsPdf() async {
    try {
      return await _sessionChannel?.invokeMethod<String>('saveAsPdf');
    } catch (_) {
      return null;
    }
  }

  Future<bool> printPage() async {
    try {
      return await _sessionChannel?.invokeMethod<bool>('printPage') ?? false;
    } catch (_) {
      return false;
    }
  }

  Future<void> setChromeVisible(bool visible) async =>
      GeckoBrowserHostBridge.setChromeVisible(visible);

  Future<void> setRoutePaused(bool paused) async =>
      GeckoBrowserHostBridge.setRoutePaused(paused);

  Future<void> setChromeMetrics({
    required bool keyboardOpen,
    String toolbarPosition = 'bottom',
    int? surfaceColor,
  }) async =>
      GeckoBrowserHostBridge.setChromeMetrics(
        keyboardOpen: keyboardOpen,
        toolbarPosition: toolbarPosition,
        surfaceColor: surfaceColor,
      );
}
