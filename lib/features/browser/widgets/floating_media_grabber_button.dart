import 'package:flutter/material.dart';
import 'package:phosphoricons_flutter/phosphoricons_flutter.dart';
import '../../../theme/tokens/app_radius.dart';

/// Floating draggable, edge-snapping media grabber pill overlaid on the webpage.
/// Remembers its user-chosen side/vertical offset so it never permanently hides page controls.
/// Adheres strictly to monochrome design principles and rules.md §13, §29.2 (< 200 lines).
class FloatingMediaGrabberButton extends StatefulWidget {
  final int count;
  final bool loading;
  final bool forceVisible;
  final Animation<double>? chromeAnimation;
  final double bottomBarHeight;

  /// System navigation-bar inset, so the pill rests above the gesture area
  /// instead of under the system buttons when the chrome is hidden.
  final double bottomInset;
  final VoidCallback onTap;
  final Listenable? refreshListenable;
  final int Function()? countBuilder;
  final bool Function()? forceVisibleBuilder;

  const FloatingMediaGrabberButton({
    super.key,
    required this.count,
    required this.onTap,
    this.loading = false,
    this.forceVisible = false,
    this.chromeAnimation,
    this.bottomBarHeight = 65.0,
    this.bottomInset = 0.0,
    this.refreshListenable,
    this.countBuilder,
    this.forceVisibleBuilder,
  });

  @override
  State<FloatingMediaGrabberButton> createState() => _FloatingMediaGrabberButtonState();
}

class _FloatingMediaGrabberButtonState extends State<FloatingMediaGrabberButton> {
  // Remember user placement across tabs during the session.
  static bool _snapRight = true;
  static double _bottomOffsetExtra = 0.0;

  double? _dragLeft;
  double? _dragBottom;

  @override
  Widget build(BuildContext context) {
    final screen = MediaQuery.sizeOf(context);
    final maxBottom = (screen.height - 160.0).clamp(80.0, double.infinity);
    final restingBottom = (16.0 + widget.bottomInset + _bottomOffsetExtra).clamp(
      16.0 + widget.bottomInset,
      maxBottom,
    );
    final left = _dragLeft;
    final bottom = _dragBottom ?? restingBottom;

    final inner = widget.refreshListenable != null
        ? ListenableBuilder(
            listenable: widget.refreshListenable!,
            builder: (context, _) => _buildAnimatedContent(
              context,
              activeCount: widget.countBuilder?.call() ?? widget.count,
              activeForceVisible: widget.forceVisibleBuilder?.call() ?? widget.forceVisible,
            ),
          )
        : _buildAnimatedContent(
            context,
            activeCount: widget.count,
            activeForceVisible: widget.forceVisible,
          );

    if (inner is SizedBox) return inner;

    return Positioned(
      left: left ?? (_snapRight ? null : 16.0),
      right: left == null && _snapRight ? 16.0 : null,
      bottom: bottom,
      child: GestureDetector(
        onPanStart: (_) {
          setState(() {
            _dragLeft = _snapRight ? screen.width - 84.0 : 16.0;
            _dragBottom = restingBottom;
          });
        },
        onPanUpdate: (details) {
          setState(() {
            _dragLeft = ((_dragLeft ?? 16.0) + details.delta.dx).clamp(8.0, screen.width - 64.0);
            _dragBottom = ((_dragBottom ?? restingBottom) - details.delta.dy).clamp(
              16.0 + widget.bottomInset,
              maxBottom,
            );
          });
        },
        onPanEnd: (_) {
          final currentLeft = _dragLeft ?? (screen.width - 84.0);
          final currentBottom = _dragBottom ?? restingBottom;
          setState(() {
            _snapRight = currentLeft + 32.0 >= screen.width / 2.0;
            _bottomOffsetExtra = (currentBottom - (16.0 + widget.bottomInset)).clamp(0.0, maxBottom);
            _dragLeft = null;
            _dragBottom = null;
          });
        },
        child: inner,
      ),
    );
  }

  Widget _buildAnimatedContent(
    BuildContext context, {
    required int activeCount,
    required bool activeForceVisible,
  }) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final isVisible = activeForceVisible || activeCount > 0 || widget.loading;

    final bg = isDark ? const Color(0xFF161B26) : Colors.white;
    final border = isDark ? const Color(0xFF272E3F) : const Color(0xFFE2E8F0);
    final iconColor = isDark ? Colors.white : const Color(0xFF0F172A);
    final badgeBg = isDark ? Colors.white : const Color(0xFF0F172A);
    final badgeFg = isDark ? const Color(0xFF0F172A) : Colors.white;

    if (!isVisible) return const SizedBox.shrink();

    final pill = RepaintBoundary(
        child: Material(
          color: Colors.transparent,
          child: InkWell(
            onTap: widget.onTap,
            borderRadius: BorderRadius.circular(AppRadius.pill),
            child: Container(
              height: 48,
              padding: const EdgeInsets.symmetric(horizontal: 14),
              decoration: BoxDecoration(
                color: bg,
                borderRadius: BorderRadius.circular(AppRadius.pill),
                border: Border.all(color: border, width: 1.5),
              ),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Icon(
                    PhosphorIcons.downloadSimple,
                    size: 20,
                    color: iconColor,
                  ),
                  if (widget.loading || activeCount > 0) const SizedBox(width: 8),
                  if (widget.loading)
                    Text(
                      'Finding streams…',
                      style: TextStyle(
                        fontFamily: 'Inter',
                        fontSize: 12,
                        fontWeight: FontWeight.w600,
                        color: iconColor,
                      ),
                    )
                  else if (activeCount > 0)
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 2),
                      decoration: BoxDecoration(
                        color: badgeBg,
                        borderRadius: BorderRadius.circular(AppRadius.pill),
                      ),
                      child: Text(
                        activeCount > 9 ? '9+' : '$activeCount',
                        style: TextStyle(
                          fontFamily: 'Inter',
                          fontSize: 11,
                          fontWeight: FontWeight.w800,
                          color: badgeFg,
                        ),
                      ),
                    ),
                ],
              ),
            ),
          ),
        ),
      );
    final anim = widget.chromeAnimation;
    if (anim == null || widget.bottomBarHeight <= 0) return pill;
    return SlideTransition(
      position: Tween<Offset>(
        begin: Offset.zero,
        // Pill height is fixed at 48 dp; scale the fractional offset so it
        // rides above the bottom bar while moving in lockstep.
        end: Offset(0, -widget.bottomBarHeight / 48.0),
      ).animate(anim),
      child: pill,
    );
  }
}
