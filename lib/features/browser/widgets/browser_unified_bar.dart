import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:phosphoricons_flutter/phosphoricons_flutter.dart';
import '../../../theme/tokens/app_radius.dart';
import '../../../theme/tokens/app_typography.dart';
import '../../../theme/widgets/bouncy_motion.dart';
import '../../settings/services/app_version_service.dart';
import '../models/search_engine.dart';
import 'browser_address_bar.dart';

/// Unified single-bar mobile browser chrome:
/// `[ URL / Search pill (swipe horizontally to switch tabs) ] [ New Tab (when !isHome) ] [ Tabs ] [ Menu ]`
class BrowserUnifiedBar extends StatefulWidget {
  final TextEditingController controller;
  final FocusNode focusNode;
  final ValueChanged<String> onSubmitted;
  final bool isBookmarked;
  final VoidCallback? onToggleBookmark;
  final VoidCallback? onOpenPageInfo;
  final VoidCallback onReload;
  final VoidCallback? onStop;
  final bool isLoading;
  final SearchEngine selectedEngine;
  final ValueChanged<SearchEngine>? onEngineChanged;
  final bool isHome;
  final bool isPrivate;
  final ValueChanged<bool>? onFocusChanged;
  final VoidCallback? onOpenSearchOverlay;
  final ValueChanged<double>? onOpenSearchOverlayWithOffset;
  final VoidCallback onNewTab;
  final int tabCount;
  final VoidCallback onOpenTabs;
  final VoidCallback onMenu;
  final ValueChanged<int>? onSwipeTab;
  final bool isBottom;
  final double bottomInset;
  final double topInset;

  const BrowserUnifiedBar({
    super.key,
    required this.controller,
    required this.focusNode,
    required this.onSubmitted,
    this.isBookmarked = false,
    this.onToggleBookmark,
    this.onOpenPageInfo,
    required this.onReload,
    this.onStop,
    this.isLoading = false,
    this.selectedEngine = SearchEngine.google,
    this.onEngineChanged,
    this.isHome = false,
    this.isPrivate = false,
    this.onFocusChanged,
    this.onOpenSearchOverlay,
    this.onOpenSearchOverlayWithOffset,
    required this.onNewTab,
    this.tabCount = 1,
    required this.onOpenTabs,
    required this.onMenu,
    this.onSwipeTab,
    this.isBottom = true,
    this.bottomInset = 0,
    this.topInset = 0,
  });

  /// Logical height of the bar excluding system insets.
  static const double barHeight = 64.0;

  @override
  State<BrowserUnifiedBar> createState() => _BrowserUnifiedBarState();
}

class _BrowserUnifiedBarState extends State<BrowserUnifiedBar> {
  double _dragDx = 0.0;
  Offset? _pointerDown;
  bool _isHorizontalDrag = false;

  void _onPointerDown(PointerDownEvent event) {
    if (widget.focusNode.hasFocus || widget.onSwipeTab == null || widget.tabCount <= 1) return;
    _pointerDown = event.position;
    _isHorizontalDrag = false;
  }

  void _onPointerMove(PointerMoveEvent event) {
    final start = _pointerDown;
    if (start == null || widget.focusNode.hasFocus || widget.onSwipeTab == null || widget.tabCount <= 1) return;
    final total = event.position - start;
    if (!_isHorizontalDrag) {
      if (total.dx.abs() > 12.0 && total.dx.abs() > total.dy.abs() * 1.2) {
        _isHorizontalDrag = true;
      } else {
        return;
      }
    }
    setState(() {
      _dragDx = total.dx.clamp(-76.0, 76.0);
    });
  }

  void _onPointerEnd([PointerEvent? _]) {
    final wasDragging = _isHorizontalDrag;
    final dx = _dragDx;
    _pointerDown = null;
    _isHorizontalDrag = false;
    if (_dragDx != 0.0) setState(() => _dragDx = 0.0);
    if (!wasDragging || widget.focusNode.hasFocus || widget.onSwipeTab == null || widget.tabCount <= 1) return;

    if (dx <= -56.0) {
      HapticFeedback.selectionClick();
      widget.onSwipeTab!(1);
    } else if (dx >= 56.0) {
      HapticFeedback.selectionClick();
      widget.onSwipeTab!(-1);
    }
  }

  @override
  Widget build(BuildContext context) {
    final colorScheme = Theme.of(context).colorScheme;
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final darkStyle = isDark || widget.isPrivate;

    final surfaceColor = darkStyle
        ? const Color(0xFF131620)
        : colorScheme.surfaceContainerLowest;
    final fg = darkStyle ? Colors.white : colorScheme.onSurface;
    final dividerColor = widget.isPrivate
        ? Colors.white.withValues(alpha: 0.45)
        : (isDark
            ? const Color(0xFF1E293B)
            : colorScheme.outlineVariant.withValues(alpha: 0.35));

    final addressBar = Listener(
      behavior: HitTestBehavior.translucent,
      onPointerDown: _onPointerDown,
      onPointerMove: _onPointerMove,
      onPointerUp: _onPointerEnd,
      onPointerCancel: _onPointerEnd,
      child: AnimatedContainer(
        duration: _dragDx == 0.0 ? const Duration(milliseconds: 160) : Duration.zero,
        curve: Curves.easeOutCubic,
        transform: Matrix4.translationValues(_dragDx * 0.45, 0, 0),
        child: BrowserAddressBar(
          controller: widget.controller,
          focusNode: widget.focusNode,
          onSubmitted: widget.onSubmitted,
          isBookmarked: widget.isBookmarked,
          onToggleBookmark: widget.onToggleBookmark,
          onOpenPageInfo: widget.onOpenPageInfo,
          onReload: widget.onReload,
          onStop: widget.onStop,
          isLoading: widget.isLoading,
          selectedEngine: widget.selectedEngine,
          onEngineChanged: widget.onEngineChanged,
          isHome: widget.isHome,
          isPrivate: widget.isPrivate,
          onFocusChanged: widget.onFocusChanged,
          onTapOverride: widget.onOpenSearchOverlay,
          onTapOverrideWithOffset: widget.onOpenSearchOverlayWithOffset,
          padding: const EdgeInsets.symmetric(horizontal: 2, vertical: 8),
        ),
      ),
    );

    return Container(
      decoration: BoxDecoration(
        color: surfaceColor,
        border: Border(
          top: widget.isBottom ? BorderSide(color: dividerColor, width: 0.8) : BorderSide.none,
          bottom: widget.isBottom ? BorderSide.none : BorderSide(color: dividerColor, width: 0.8),
        ),
      ),
      padding: EdgeInsets.only(
        top: widget.isBottom ? 0 : widget.topInset,
        bottom: widget.isBottom ? widget.bottomInset : 0,
      ),
      child: SizedBox(
        height: BrowserUnifiedBar.barHeight,
        child: Padding(
          padding: const EdgeInsets.only(left: 10, right: 6),
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.center,
            children: [
              Expanded(child: addressBar),
              if (!widget.isHome)
                BouncyTap(
                  pressedScale: 0.94,
                  overGeckoView: true,
                  child: SizedBox(
                    width: 38,
                    height: 44,
                    child: IconButton(
                      padding: EdgeInsets.zero,
                      tooltip: 'New tab',
                      onPressed: widget.onNewTab,
                      icon: Icon(
                        PhosphorIcons.plus,
                        size: 21,
                        color: fg,
                      ),
                    ),
                  ),
                ),
              BouncyTap(
                pressedScale: 0.94,
                overGeckoView: true,
                child: Tooltip(
                  message: widget.tabCount == 1 ? '1 tab' : '${widget.tabCount} tabs',
                  child: InkWell(
                    onTap: widget.onOpenTabs,
                    borderRadius: BorderRadius.circular(AppRadius.m3Sm),
                    child: SizedBox(
                      width: 38,
                      height: 44,
                      child: Center(
                        child: Container(
                          width: 24,
                          height: 24,
                          alignment: Alignment.center,
                          decoration: BoxDecoration(
                            borderRadius: BorderRadius.circular(7),
                            border: Border.all(color: fg.withValues(alpha: 0.82), width: 1.6),
                          ),
                          child: AnimatedTabCount(
                            count: widget.tabCount,
                            overGeckoView: true,
                            style: AppTypography.bodyXs.copyWith(
                              fontSize: 10.5,
                              fontWeight: FontWeight.w700,
                              color: fg,
                              height: 1,
                            ),
                          ),
                        ),
                      ),
                    ),
                  ),
                ),
              ),
              BouncyTap(
                pressedScale: 0.94,
                overGeckoView: true,
                child: ListenableBuilder(
                  listenable: AppVersionService.instance,
                  builder: (context, _) {
                    final hasUpdate = AppVersionService.instance.latestInfo?.updateAvailable ?? false;
                    return Tooltip(
                      message: 'Menu',
                      child: InkWell(
                        onTap: widget.onMenu,
                        borderRadius: BorderRadius.circular(AppRadius.m3Sm),
                        child: SizedBox(
                          width: 38,
                          height: 44,
                          child: Center(
                            child: Stack(
                              clipBehavior: Clip.none,
                              children: [
                                Icon(PhosphorIcons.dotsThreeVerticalBold, size: 22, color: fg),
                                if (hasUpdate)
                                  Positioned(
                                    right: -1,
                                    top: -2,
                                    child: Container(
                                      width: 7,
                                      height: 7,
                                      decoration: const BoxDecoration(
                                        color: Color(0xFFEF4444),
                                        shape: BoxShape.circle,
                                      ),
                                    ),
                                  ),
                              ],
                            ),
                          ),
                        ),
                      ),
                    );
                  },
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
