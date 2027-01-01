import 'dart:async';
import 'package:flutter/material.dart';
import 'package:phosphoricons_flutter/phosphoricons_flutter.dart';
import '../../../theme/tokens/app_radius.dart';
import '../../../theme/tokens/app_typography.dart';
import '../../settings/models/appearance_settings_model.dart';
import '../../settings/services/appearance_settings_service.dart';

/// Inverse-surface download feedback toast.
///
/// The filename is always clamped to two lines and the View action sits on the
/// right. Dark theme paints a white toast with a black button; light theme
/// paints a black toast with a white button.
///
/// Toolbar-aware: when a mobile bottom toolbar is active, it renders at the
/// top of the screen via the root overlay so it never collides with the bar.
class DownloadStartedToast {
  DownloadStartedToast._();

  static OverlayEntry? _activeTopEntry;

  static void _dismissTop() {
    _activeTopEntry?.remove();
    _activeTopEntry = null;
  }

  static bool _shouldShowAtTop(BuildContext context, {bool? explicitTop}) {
    if (explicitTop != null) return explicitTop;
    final isTablet = MediaQuery.sizeOf(context).shortestSide >= 600;
    return !isTablet &&
        AppearanceSettingsService.instance.toolbarPosition ==
            ToolbarPosition.bottom;
  }

  static Widget _buildContent({
    required IconData icon,
    required String statusLabel,
    required String fileName,
    required Color toastFg,
    required Color buttonBg,
    required Color buttonFg,
    required VoidCallback onViewPressed,
  }) {
    return Row(
      children: [
        Padding(
          padding: const EdgeInsets.only(left: 14),
          child: Icon(
            icon,
            size: 20,
            color: toastFg.withValues(alpha: 0.85),
          ),
        ),
        Expanded(
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 10),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  statusLabel,
                  key: const Key('download_toast_status'),
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: AppTypography.bodyXs.copyWith(
                    color: toastFg.withValues(alpha: 0.72),
                    fontWeight: FontWeight.w600,
                    fontSize: 10.5,
                    height: 1.2,
                  ),
                ),
                const SizedBox(height: 2),
                Text(
                  fileName,
                  key: const Key('download_toast_file_name'),
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                  style: AppTypography.bodySm.copyWith(
                    color: toastFg,
                    fontWeight: FontWeight.w700,
                    height: 1.25,
                  ),
                ),
              ],
            ),
          ),
        ),
        Padding(
          padding: const EdgeInsets.only(right: 8),
          child: SizedBox(
            height: 34,
            child: FilledButton(
              key: const Key('download_toast_view'),
              style: FilledButton.styleFrom(
                backgroundColor: buttonBg,
                foregroundColor: buttonFg,
                disabledBackgroundColor: buttonBg,
                disabledForegroundColor: buttonFg,
                padding: const EdgeInsets.symmetric(horizontal: 18),
                minimumSize: const Size(0, 34),
                tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                visualDensity: VisualDensity.compact,
                shape: const StadiumBorder(),
                textStyle: AppTypography.bodyXs.copyWith(
                  fontWeight: FontWeight.w700,
                  letterSpacing: 0.2,
                ),
              ),
              onPressed: onViewPressed,
              child: const Text('View'),
            ),
          ),
        ),
      ],
    );
  }

  static void show({
    required ScaffoldMessengerState messenger,
    required bool isDark,
    required String fileName,
    required VoidCallback onView,
    bool queued = false,
    bool autoQueued = false,
    bool completed = false,
    bool? top,
  }) {
    final toastBg = isDark ? Colors.white : const Color(0xFF0F172A);
    final toastFg = isDark ? const Color(0xFF0F172A) : Colors.white;
    final buttonBg = isDark ? const Color(0xFF0F172A) : Colors.white;
    final buttonFg = isDark ? Colors.white : const Color(0xFF0F172A);
    final statusLabel = completed
        ? 'Download completed'
        : (queued
            ? (autoQueued ? 'In queue • Waiting for open slot' : 'Added to queue')
            : 'Download started');
    final icon = completed
        ? PhosphorIcons.checkCircle
        : (queued ? PhosphorIcons.hourglass : PhosphorIcons.downloadSimple);

    final ctx = messenger.context;
    final showAtTop = _shouldShowAtTop(ctx, explicitTop: top);
    if (showAtTop) {
      final overlay = Overlay.maybeOf(ctx, rootOverlay: true);
      if (overlay != null) {
        messenger.hideCurrentSnackBar();
        _dismissTop();
        late OverlayEntry entry;
        entry = OverlayEntry(
          builder: (_) => _TopDownloadToast(
            toastBg: toastBg,
            toastFg: toastFg,
            duration: const Duration(seconds: 5),
            onDismissed: () {
              if (_activeTopEntry == entry) {
                entry.remove();
                _activeTopEntry = null;
              }
            },
            child: _buildContent(
              icon: icon,
              statusLabel: statusLabel,
              fileName: fileName,
              toastFg: toastFg,
              buttonBg: buttonBg,
              buttonFg: buttonFg,
              onViewPressed: () {
                _dismissTop();
                onView();
              },
            ),
          ),
        );
        _activeTopEntry = entry;
        overlay.insert(entry);
        return;
      }
    }

    _dismissTop();
    messenger
      ..hideCurrentSnackBar()
      ..showSnackBar(
        SnackBar(
          behavior: SnackBarBehavior.floating,
          backgroundColor: toastBg,
          elevation: 0,
          margin: const EdgeInsets.fromLTRB(16, 0, 16, 12),
          padding: EdgeInsets.zero,
          clipBehavior: Clip.antiAlias,
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(AppRadius.card),
            side: BorderSide(color: toastFg.withValues(alpha: 0.08)),
          ),
          duration: const Duration(seconds: 5),
          content: _buildContent(
            icon: icon,
            statusLabel: statusLabel,
            fileName: fileName,
            toastFg: toastFg,
            buttonBg: buttonBg,
            buttonFg: buttonFg,
            onViewPressed: () {
              messenger.hideCurrentSnackBar();
              onView();
            },
          ),
        ),
      );
  }
}

class _TopDownloadToast extends StatefulWidget {
  final Color toastBg;
  final Color toastFg;
  final Duration duration;
  final VoidCallback onDismissed;
  final Widget child;

  const _TopDownloadToast({
    required this.toastBg,
    required this.toastFg,
    required this.duration,
    required this.onDismissed,
    required this.child,
  });

  @override
  State<_TopDownloadToast> createState() => _TopDownloadToastState();
}

class _TopDownloadToastState extends State<_TopDownloadToast>
    with SingleTickerProviderStateMixin {
  late final AnimationController _controller;
  Timer? _timer;
  bool _closing = false;

  @override
  void initState() {
    super.initState();
    _controller = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 200),
      reverseDuration: const Duration(milliseconds: 150),
    )..forward();
    _timer = Timer(widget.duration, _close);
  }

  Future<void> _close() async {
    if (_closing || !mounted) return;
    _closing = true;
    _timer?.cancel();
    await _controller.reverse();
    if (mounted) widget.onDismissed();
  }

  @override
  void dispose() {
    _timer?.cancel();
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final topPad = MediaQuery.paddingOf(context).top;
    return Positioned(
      top: topPad + 12,
      left: 16,
      right: 16,
      child: Center(
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 420),
          child: SlideTransition(
            position: Tween<Offset>(
              begin: const Offset(0, -0.35),
              end: Offset.zero,
            ).animate(CurvedAnimation(parent: _controller, curve: Curves.easeOutCubic)),
            child: FadeTransition(
              opacity: CurvedAnimation(parent: _controller, curve: Curves.easeOut),
              child: Material(
                color: widget.toastBg,
                borderRadius: BorderRadius.circular(AppRadius.card),
                clipBehavior: Clip.antiAlias,
                elevation: 6,
                shadowColor: Colors.black.withValues(alpha: 0.25),
                child: DecoratedBox(
                  decoration: BoxDecoration(
                    borderRadius: BorderRadius.circular(AppRadius.card),
                    border: Border.all(color: widget.toastFg.withValues(alpha: 0.08)),
                  ),
                  child: widget.child,
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
