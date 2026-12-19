import 'package:flutter/animation.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';

/// Chooses the fastest available Android platform-view rendering strategy and
/// exposes a single policy for overlays that are drawn above GeckoView.
///
/// Classic Hybrid Composition synchronizes Flutter's surface with the native
/// view hierarchy every frame. Any Flutter animation above GeckoView (chrome,
/// menus, sheets, toasts, route transitions) therefore pays a full-frame
/// native/Flutter sync. HCPP (Android 14+/Vulkan/Impeller) lets SurfaceFlinger
/// composite both surfaces directly and keeps those animations cheap.
class PlatformViewRendering {
  PlatformViewRendering._();

  /// Set `DAB_DISABLE_HCPP=true` to force the legacy path for debugging.
  static const bool _disabledByBuild = bool.fromEnvironment('DAB_DISABLE_HCPP');

  static bool _hcppSupported = false;

  static bool get useHcpp => !_disabledByBuild && _hcppSupported;

  /// On classic HC, animations above GeckoView are replaced by an instant
  /// transition. That is always smoother than a visibly janky animation.
  static bool get useHeavyOverlayAnimations => useHcpp;

  /// A bottom-sheet/dialog animation style that snaps on classic HC.
  static AnimationStyle? get overlayAnimationStyle =>
      useHeavyOverlayAnimations ? null : AnimationStyle.noAnimation;

  static Future<void> initialize() async {
    if (kIsWeb || defaultTargetPlatform != TargetPlatform.android) return;
    if (_disabledByBuild) {
      if (kDebugMode) debugPrint('[PlatformView] HCPP disabled by build flag');
      return;
    }
    try {
      _hcppSupported = await _probeHcppSupport();
    } catch (_) {
      _hcppSupported = false;
    }
    if (kDebugMode) {
      debugPrint('[PlatformView] HCPP supported: $_hcppSupported');
    }
  }

  /// The very first startup frames are the busiest moment of the whole app,
  /// so a single short-timeout probe can silently fall back to classic HC
  /// on a device that actually supports HCPP. Retry once with a longer
  /// budget before giving up; the channel call itself is cheap once it
  /// completes, and a false negative here changes the compositing path for
  /// the whole session.
  static Future<bool> _probeHcppSupport() async {
    for (final budgetMs in const [150, 400]) {
      try {
        final supported = await HybridAndroidViewController.checkIfSupported()
            .timeout(Duration(milliseconds: budgetMs), onTimeout: () => false);
        if (supported) return true;
      } catch (_) {}
    }
    return false;
  }
}
