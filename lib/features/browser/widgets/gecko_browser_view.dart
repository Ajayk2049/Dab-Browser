import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../../settings/services/appearance_settings_service.dart';
import '../models/app_link_prompt_request.dart';
import '../models/browser_context_element.dart';
import 'gecko_browser_controller.dart';

export 'gecko_browser_controller.dart';
export 'gecko_browser_host.dart';

/// Headless per-tab binder that keeps a tab's native [GeckoSession] and
/// `com.dab/gecko_session_<tabId>` [MethodChannel] alive without allocating
/// a separate [PlatformView] per tab.
class GeckoBrowserView extends StatefulWidget {
  final String tabId;
  final String? persistKey;
  final bool restoreSavedState;
  final String initialUrl;
  final GeckoBrowserController controller;
  final bool isPrivate;
  final bool isActive;
  final bool isDesktopMode;
  final ValueChanged<String>? onPageStarted;
  final ValueChanged<bool>? onPageFinished;
  final ValueChanged<int>? onProgressChanged;
  final ValueChanged<String>? onLocationChanged;
  final ValueChanged<String>? onTitleChanged;
  final ValueChanged<bool>? onCanGoBack;
  final ValueChanged<bool>? onCanGoForward;
  final ValueChanged<String>? onDownloadPrompt;
  final void Function(String url, String title, String type)? onMediaDetected;
  final void Function(int current, int total)? onFinderResult;
  final void Function(String uri, int code, String errorKey, String categoryName)? onWebResourceError;
  final ValueChanged<BrowserContextElement>? onContextMenu;
  final ValueChanged<String>? onSearchSelectedText;
  final ValueChanged<bool>? onFullScreen;
  final ValueChanged<bool>? onChromeVisibilityChanged;
  final void Function(String host, String permission)? onSitePermissionGranted;
  final Future<AppLinkPromptDecision?> Function(AppLinkPromptRequest request)? onAppLinkPrompt;

  const GeckoBrowserView({
    super.key,
    required this.tabId,
    this.persistKey,
    this.restoreSavedState = false,
    required this.initialUrl,
    required this.controller,
    this.isPrivate = false,
    this.isActive = true,
    this.isDesktopMode = false,
    this.onPageStarted,
    this.onPageFinished,
    this.onProgressChanged,
    this.onLocationChanged,
    this.onTitleChanged,
    this.onCanGoBack,
    this.onCanGoForward,
    this.onDownloadPrompt,
    this.onMediaDetected,
    this.onFinderResult,
    this.onWebResourceError,
    this.onContextMenu,
    this.onSearchSelectedText,
    this.onFullScreen,
    this.onChromeVisibilityChanged,
    this.onSitePermissionGranted,
    this.onAppLinkPrompt,
  });

  @override
  State<GeckoBrowserView> createState() => _GeckoBrowserViewState();
}

class _GeckoBrowserViewState extends State<GeckoBrowserView> {
  MethodChannel? _channel;

  static final Set<_GeckoBrowserViewState> _liveStates = {};

  static void _applyFontSizeFactor(double factor) {
    for (final state in List<_GeckoBrowserViewState>.of(_liveStates)) {
      if (state.mounted) state.widget.controller.setFontSizeFactor(factor);
    }
  }

  @override
  void initState() {
    super.initState();
    _liveStates.add(this);
    AppearanceSettingsService.onFontSizeFactorChanged = _applyFontSizeFactor;
    widget.controller.bindSession(widget.tabId);
    _channel = MethodChannel('com.dab/gecko_session_${widget.tabId}')
      ..setMethodCallHandler(_handleMethodCall);
    GeckoBrowserHostBridge.ensureSession(
      tabId: widget.tabId,
      isPrivate: widget.isPrivate,
      isDesktopMode: widget.isDesktopMode,
      fontSizeFactor: AppearanceSettingsService.instance.fontSizeFactor,
      initialUrl: widget.initialUrl,
      persistKey: widget.isPrivate ? null : widget.persistKey,
      restoreSavedState: !widget.isPrivate && widget.restoreSavedState,
    ).then((_) {
      if (mounted && widget.isActive) {
        GeckoBrowserHostBridge.attachTab(widget.tabId);
      }
    });
  }

  @override
  void didUpdateWidget(covariant GeckoBrowserView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.isActive != widget.isActive && widget.isActive) {
      GeckoBrowserHostBridge.attachTab(widget.tabId);
    }
  }

  Future<dynamic> _handleMethodCall(MethodCall call) async {
    final args = (call.arguments as Map?) ?? const {};
    switch (call.method) {
      case 'onPageStart':
        widget.onPageStarted?.call(args['url'] as String? ?? '');
        break;
      case 'onPageStop':
        widget.onPageFinished?.call(args['success'] as bool? ?? true);
        break;
      case 'onProgressChange':
        widget.onProgressChanged?.call((args['progress'] as num?)?.toInt() ?? 0);
        break;
      case 'onLocationChange':
        widget.onLocationChanged?.call(args['url'] as String? ?? '');
        break;
      case 'onTitleChange':
        widget.onTitleChanged?.call(args['title'] as String? ?? '');
        break;
      case 'onCanGoBack':
        widget.onCanGoBack?.call(args['canGoBack'] as bool? ?? false);
        break;
      case 'onCanGoForward':
        widget.onCanGoForward?.call(args['canGoForward'] as bool? ?? false);
        break;
      case 'onDownloadPrompt':
        final url = args['url'] as String? ?? '';
        if (url.isNotEmpty) widget.onDownloadPrompt?.call(url);
        break;
      case 'onMediaDetected':
        final u = args['url'] as String? ?? '';
        final t = args['title'] as String? ?? '';
        final typ = args['type'] as String? ?? 'video';
        if (u.isNotEmpty) widget.onMediaDetected?.call(u, t, typ);
        break;
      case 'onFinderResult':
        widget.onFinderResult?.call(
          (args['current'] as num?)?.toInt() ?? 0,
          (args['total'] as num?)?.toInt() ?? 0,
        );
        break;
      case 'onWebResourceError':
        widget.onWebResourceError?.call(
          args['uri'] as String? ?? '',
          (args['code'] as num?)?.toInt() ?? 0,
          args['errorKey'] as String? ?? 'UNKNOWN',
          args['categoryName'] as String? ?? 'NETWORK',
        );
        break;
      case 'onContextMenu':
        widget.onContextMenu?.call(BrowserContextElement.fromMap(args));
        break;
      case 'onSearchSelectedText':
        final text = (args['text'] as String? ?? '').trim();
        if (text.isNotEmpty) widget.onSearchSelectedText?.call(text);
        break;
      case 'onFullScreen':
        widget.onFullScreen?.call(args['fullScreen'] as bool? ?? false);
        break;
      case 'onChromeVisibilityChanged':
        widget.onChromeVisibilityChanged?.call(args['visible'] as bool? ?? true);
        break;
      case 'onSitePermissionGranted':
        final host = args['host'] as String? ?? '';
        final perm = args['permission'] as String? ?? '';
        if (host.isNotEmpty && perm.isNotEmpty) {
          widget.onSitePermissionGranted?.call(host, perm);
        }
        break;
      case 'onAppLinkPrompt':
        final handler = widget.onAppLinkPrompt;
        if (handler == null) return null;
        final decision = await handler(AppLinkPromptRequest.fromMap(args));
        return decision?.toMap();
    }
  }

  @override
  void dispose() {
    debugPrint('[TabsClose] GeckoBrowserView.dispose tabId=${widget.tabId} isActive=${widget.isActive}');
    _liveStates.remove(this);
    _channel?.setMethodCallHandler(null);
    widget.controller.unbindSession(widget.tabId);
    GeckoBrowserHostBridge.closeSession(widget.tabId);
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => const SizedBox.shrink();
}
