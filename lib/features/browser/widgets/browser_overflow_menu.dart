import 'dart:async';
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:phosphoricons_flutter/phosphoricons_flutter.dart';
import '../../../theme/tokens/app_motion.dart';
import '../../../theme/tokens/app_radius.dart';
import '../../../theme/tokens/app_spacing.dart';
import '../../../theme/tokens/app_typography.dart';
import '../../../theme/widgets/bouncy_motion.dart';
import '../../settings/services/app_version_service.dart';
import '../utils/platform_view_rendering.dart';

/// Actions exposed by the browser's menu.
enum BrowserMenuAction {
  forward(PhosphorIcons.arrowRight, 'Forward'),
  refresh(PhosphorIcons.arrowClockwise, 'Refresh'),
  newTab(PhosphorIcons.plus, 'New tab'),
  newPrivateTab(PhosphorIcons.detective, 'New private tab'),
  downloads(PhosphorIcons.downloadSimple, 'Downloads'),
  bookmark(PhosphorIcons.star, 'Bookmark'),
  darkMode(PhosphorIcons.moon, 'Dark'),
  findInPage(PhosphorIcons.magnifyingGlassPlus, 'Find in page'),
  desktopMode(PhosphorIcons.desktop, 'Desktop mode'),
  fullScreen(PhosphorIcons.arrowsOut, 'Full screen'),
  saveAsPdf(PhosphorIcons.filePdf, 'Save as PDF'),
  printPage(PhosphorIcons.printer, 'Print'),
  share(PhosphorIcons.shareNetwork, 'Share'),
  addToHomeScreen(PhosphorIcons.appWindow, 'Add to Home screen'),
  history(PhosphorIcons.clockCounterClockwise, 'History'),
  bookmarks(PhosphorIcons.bookmarksSimple, 'Bookmarks'),
  updateAvailable(PhosphorIcons.arrowCircleUp, 'Update available'),
  settings(PhosphorIcons.gearSix, 'Settings');

  const BrowserMenuAction(this.icon, this.label);
  final IconData icon;
  final String label;
}

/// In-tree browser menu overlay. Rendering the menu inside the browser's
/// existing Flutter scene avoids allocating a new Navigator route/overlay over
/// GeckoView, which was the source of the first-open hitch on classic HC.
class BrowserMenuOverlay extends StatefulWidget {
  final bool canGoForward;
  final bool isAppFullScreen;
  final bool isHome;
  final bool isDesktopMode;
  final bool isBookmarked;
  final bool openFromTop;
  final double bottom;
  final double top;
  final VoidCallback onDismiss;
  final ValueChanged<BrowserMenuAction> onSelected;
  final ValueListenable<bool>? isOpenListenable;

  const BrowserMenuOverlay({
    super.key,
    required this.canGoForward,
    required this.isAppFullScreen,
    required this.isHome,
    required this.isDesktopMode,
    this.isBookmarked = false,
    this.openFromTop = false,
    required this.onDismiss,
    required this.onSelected,
    this.bottom = 73.0,
    this.top = 73.0,
    this.isOpenListenable,
  });

  @override
  State<BrowserMenuOverlay> createState() => _BrowserMenuOverlayState();
}

class _BrowserMenuOverlayState extends State<BrowserMenuOverlay>
    with SingleTickerProviderStateMixin {
  late final AnimationController _controller;
  late final Animation<double> _motion;

  @override
  void initState() {
    super.initState();
    _controller = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 160),
      value: widget.isOpenListenable?.value ?? true ? 1.0 : 0.0,
    );
    _motion = CurvedAnimation(
      parent: _controller,
      curve: Curves.easeOutCubic,
    );
    widget.isOpenListenable?.addListener(_onOpenChanged);
  }

  @override
  void didUpdateWidget(covariant BrowserMenuOverlay oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.isOpenListenable != widget.isOpenListenable) {
      oldWidget.isOpenListenable?.removeListener(_onOpenChanged);
      widget.isOpenListenable?.addListener(_onOpenChanged);
    }
  }

  @override
  void dispose() {
    widget.isOpenListenable?.removeListener(_onOpenChanged);
    _controller.dispose();
    super.dispose();
  }

  void _onOpenChanged() {
    final open = widget.isOpenListenable?.value ?? false;
    final skip = !PlatformViewRendering.useHcpp ||
        (mounted && MediaQuery.disableAnimationsOf(context));
    if (skip) {
      _controller.value = open ? 1.0 : 0.0;
    } else if (open) {
      _controller.forward(from: 0.0);
    } else {
      _controller.value = 0.0;
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final card = _BrowserMenuCard(
      isDark: theme.brightness == Brightness.dark,
      colorScheme: theme.colorScheme,
      canGoForward: widget.canGoForward,
      isAppFullScreen: widget.isAppFullScreen,
      isHome: widget.isHome,
      isDesktopMode: widget.isDesktopMode,
      isBookmarked: widget.isBookmarked,
      onAction: widget.onSelected,
    );

    final animatedCard = FadeTransition(
      opacity: _motion,
      child: SlideTransition(
        position: Tween<Offset>(
          begin: Offset(0, widget.openFromTop ? -0.08 : 0.10),
          end: Offset.zero,
        ).animate(_motion),
        child: ScaleTransition(
          alignment: widget.openFromTop ? Alignment.topRight : Alignment.bottomRight,
          scale: Tween<double>(begin: 0.94, end: 1.0).animate(_motion),
          child: card,
        ),
      ),
    );

    final bottomPadding = MediaQuery.paddingOf(context).bottom;
    return LayoutBuilder(
      builder: (context, constraints) {
        final maxCardHeight = (widget.openFromTop
                ? constraints.maxHeight - widget.top - bottomPadding - 12.0
                : constraints.maxHeight - widget.bottom - 8.0)
            .clamp(160.0, constraints.maxHeight);
        return Stack(
          children: [
            Positioned.fill(
              child: GestureDetector(
                behavior: HitTestBehavior.opaque,
                onTap: widget.onDismiss,
                child: const ColoredBox(
                  color: Colors.transparent,
                ),
              ),
            ),
            Positioned(
              left: 12.0,
              right: 12.0,
              top: widget.openFromTop ? widget.top : null,
              bottom: widget.openFromTop ? null : widget.bottom,
              child: Align(
                alignment: widget.openFromTop ? Alignment.topRight : Alignment.bottomRight,
                child: ConstrainedBox(
                  constraints: BoxConstraints(
                    maxWidth: 420.0,
                    maxHeight: maxCardHeight,
                  ),
                  child: animatedCard,
                ),
              ),
            ),
          ],
        );
      },
    );
  }
}

/// Material 3 Expressive popup menu trigger anchored to the bottom bar Menu button.
/// Animates floating above the bottom bar without obscuring the menu button.
/// Complies with rules.md §13, §25.1, §25.2, §25.7, and §29.2 (< 250 lines).
class BrowserMenuPopup extends StatelessWidget {
  final ValueChanged<BrowserMenuAction> onSelected;
  final Widget child;
  final bool canGoForward;
  final bool isAppFullScreen;
  final bool isHome;
  final bool isDesktopMode;

  const BrowserMenuPopup({
    super.key,
    required this.onSelected,
    required this.child,
    this.canGoForward = false,
    this.isAppFullScreen = false,
    this.isHome = false,
    this.isDesktopMode = false,
  });

  /// Opens the animated browser menu floating directly above the Menu button.
  static Future<BrowserMenuAction?> show(
    BuildContext context, {
    required ValueChanged<BrowserMenuAction> onSelected,
    bool canGoForward = false,
    bool isAppFullScreen = false,
    bool isHome = false,
    bool isDesktopMode = false,
  }) {
    final renderBox = context.findRenderObject() as RenderBox?;
    final size = MediaQuery.sizeOf(context);
    final buttonRect = renderBox != null
        ? renderBox.localToGlobal(Offset.zero) & renderBox.size
        : Rect.fromLTWH(size.width * 0.8, size.height - 64, size.width * 0.2, 64);
    final theme = Theme.of(context);

    return Navigator.of(context).push<BrowserMenuAction>(
      _BrowserMenuRoute(
        buttonRect: buttonRect,
        onSelected: onSelected,
        canGoForward: canGoForward,
        isAppFullScreen: isAppFullScreen,
        isHome: isHome,
        isDesktopMode: isDesktopMode,
        isDark: theme.brightness == Brightness.dark,
        colorScheme: theme.colorScheme,
      ),
    );
  }

  /// Builds and paints the menu route once, nearly invisibly, so the first
  /// real open does not pay the cold route/overlay/first-glyph cost.
  static Future<void> prewarm(
    BuildContext context, {
    required bool canGoForward,
    required bool isHome,
    required bool isDesktopMode,
    required bool isAppFullScreen,
  }) async {
    if (PlatformViewRendering.useHcpp) return;
    final size = MediaQuery.sizeOf(context);
    final theme = Theme.of(context);
    final navigator = Navigator.of(context);
    final route = _BrowserMenuRoute(
      buttonRect: Rect.fromLTWH(size.width - 236, size.height - 80, 224, 64),
      onSelected: (_) {},
      canGoForward: canGoForward,
      isAppFullScreen: isAppFullScreen,
      isHome: isHome,
      isDesktopMode: isDesktopMode,
      isDark: theme.brightness == Brightness.dark,
      colorScheme: theme.colorScheme,
      prewarm: true,
    );
    unawaited(navigator.push(route));
    await Future<void>.delayed(const Duration(milliseconds: 48));
    if (navigator.canPop()) navigator.pop();
  }

  @override
  Widget build(BuildContext context) {
    return Builder(
      builder: (ctx) => InkWell(
        borderRadius: BorderRadius.circular(AppRadius.m3Sm),
        onTap: () => show(
          ctx,
          onSelected: onSelected,
          canGoForward: canGoForward,
          isAppFullScreen: isAppFullScreen,
          isHome: isHome,
          isDesktopMode: isDesktopMode,
        ),
        child: child,
      ),
    );
  }
}

class _BrowserMenuRoute extends PopupRoute<BrowserMenuAction> {
  final Rect buttonRect;
  final ValueChanged<BrowserMenuAction> onSelected;
  final bool canGoForward;
  final bool isAppFullScreen;
  final bool isHome;
  final bool isDesktopMode;
  final bool isDark;
  final ColorScheme colorScheme;
  final bool prewarm;

  _BrowserMenuRoute({
    required this.buttonRect,
    required this.onSelected,
    required this.canGoForward,
    required this.isAppFullScreen,
    required this.isHome,
    required this.isDesktopMode,
    required this.isDark,
    required this.colorScheme,
    this.prewarm = false,
  });

  @override
  Color? get barrierColor => prewarm
      ? const Color(0x01000000)
      : Colors.transparent;
  @override
  bool get barrierDismissible => !prewarm;
  @override
  String? get barrierLabel => 'Dismiss menu';
  @override
  Duration get transitionDuration => PlatformViewRendering.useHcpp
      ? const Duration(milliseconds: 220)
      : Duration.zero;
  @override
  Duration get reverseTransitionDuration => PlatformViewRendering.useHcpp
      ? const Duration(milliseconds: 110)
      : Duration.zero;

  @override
  Widget buildTransitions(
    BuildContext context,
    Animation<double> animation,
    Animation<double> secondaryAnimation,
    Widget child,
  ) {
    // Classic HC synchronizes the whole Flutter surface with GeckoView on
    // every animated frame. Snap menu overlays there instead of animating;
    // HCPP keeps the short fade/scale.
    if (!PlatformViewRendering.useHcpp) return child;

    final size = MediaQuery.sizeOf(context);
    const menuWidth = 224.0;
    const rightMargin = 12.0;
    final menuLeft = (size.width - rightMargin - menuWidth).clamp(0.0, size.width);
    final originX = ((buttonRect.center.dx - menuLeft) / menuWidth).clamp(0.0, 1.0);

    return FadeTransition(
      opacity: CurvedAnimation(
        parent: animation,
        curve: const Interval(0.0, 0.55, curve: Curves.easeOut),
        reverseCurve: Curves.easeIn,
      ),
      child: ScaleTransition(
        alignment: Alignment(originX * 2 - 1, 1.0),
        scale: Tween<double>(begin: 0.86, end: 1.0).animate(
          CurvedAnimation(
            parent: animation,
            curve: AppMotion.spring,
            reverseCurve: Curves.easeInCubic,
          ),
        ),
        child: child,
      ),
    );
  }

  @override
  Widget buildPage(
    BuildContext context,
    Animation<double> animation,
    Animation<double> secondaryAnimation,
  ) {
    final size = MediaQuery.sizeOf(context);
    final padding = MediaQuery.paddingOf(context);
    final openDownward = buttonRect.top < size.height * 0.45;
    final maxCardHeight = (openDownward
            ? size.height - (buttonRect.bottom + 8.0) - padding.bottom - 12.0
            : buttonRect.top - 8.0 - padding.top - 8.0)
        .clamp(160.0, size.height);
    final page = Stack(
      children: [
        Positioned(
          top: openDownward ? buttonRect.bottom + 8.0 : null,
          bottom: openDownward ? null : size.height - buttonRect.top + 8.0,
          right: 12.0,
          width: 224.0,
          child: ConstrainedBox(
            constraints: BoxConstraints(maxHeight: maxCardHeight),
            child: _BrowserMenuCard(
              isDark: isDark,
              colorScheme: colorScheme,
              canGoForward: canGoForward,
              isAppFullScreen: isAppFullScreen,
              isHome: isHome,
              isDesktopMode: isDesktopMode,
              onAction: (a) {
                Navigator.of(context).pop();
                // Let the menu route leave the tree before building a heavy
                // destination (settings/downloads); otherwise both build in
                // the same frame and cause a visible hitch.
                WidgetsBinding.instance.addPostFrameCallback((_) => onSelected(a));
              },
            ),
          ),
        ),
      ],
    );
    if (!prewarm) return page;
    // Nearly invisible warm-up paint; IgnorePointer keeps it inert.
    return IgnorePointer(
      child: ExcludeSemantics(
        child: Opacity(opacity: 0.01, child: page),
      ),
    );
  }
}

class _BrowserMenuCard extends StatelessWidget {
  final bool isDark;
  final ColorScheme colorScheme;
  final bool canGoForward;
  final bool isAppFullScreen;
  final bool isHome;
  final bool isDesktopMode;
  final bool isBookmarked;
  final ValueChanged<BrowserMenuAction> onAction;

  const _BrowserMenuCard({
    required this.isDark,
    required this.colorScheme,
    required this.canGoForward,
    required this.isAppFullScreen,
    required this.isHome,
    required this.isDesktopMode,
    this.isBookmarked = false,
    required this.onAction,
  });

  @override
  Widget build(BuildContext context) {
    final bg = isDark ? const Color(0xFF161B26) : const Color(0xFFFFFFFF);
    final border = isDark
        ? const Color(0xFF263042)
        : colorScheme.outlineVariant.withValues(alpha: 0.55);
    final dividerColor = isDark
        ? const Color(0xFF222A3A)
        : colorScheme.outlineVariant.withValues(alpha: 0.35);

    return ListenableBuilder(
      listenable: AppVersionService.instance,
      builder: (context, _) {
        final isUpdateAvailable = AppVersionService.instance.latestInfo?.updateAvailable ?? false;
        final card = Material(
          color: bg,
          elevation: isDark ? 6 : 4,
          shadowColor: Colors.black.withValues(alpha: isDark ? 0.45 : 0.14),
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(AppRadius.m3Lg),
            side: BorderSide(color: border),
          ),
          clipBehavior: Clip.antiAlias,
          child: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Padding(
                  padding: const EdgeInsets.fromLTRB(10, 12, 10, 10),
                  child: _buildQuickGrid([
                    _quickActionTile(
                      BrowserMenuAction.forward,
                      enabled: canGoForward,
                    ),
                    _quickActionTile(
                      BrowserMenuAction.refresh,
                      enabled: !isHome,
                    ),
                    _quickActionTile(
                      BrowserMenuAction.bookmark,
                      enabled: !isHome,
                      iconOverride: isBookmarked ? PhosphorIcons.starFill : PhosphorIcons.star,
                      colorOverride: isBookmarked ? const Color(0xFFEAB308) : null,
                    ),
                    _quickActionTile(BrowserMenuAction.downloads),
                    _quickActionTile(BrowserMenuAction.share, enabled: !isHome),
                    _quickActionTile(
                      BrowserMenuAction.darkMode,
                      iconOverride: isDark ? PhosphorIcons.moonFill : PhosphorIcons.moon,
                      labelOverride: isDark ? 'Light' : 'Dark',
                    ),
                  ]),
                ),
                Divider(height: 1, thickness: 1, color: dividerColor),
                _buildItem(BrowserMenuAction.newTab),
                _buildItem(BrowserMenuAction.newPrivateTab),
                _buildItem(BrowserMenuAction.findInPage, enabled: !isHome),
                if (!isHome) _buildItem(BrowserMenuAction.desktopMode),
                _buildItem(BrowserMenuAction.fullScreen),
                if (!isHome) ...[
                  _buildItem(BrowserMenuAction.saveAsPdf),
                  _buildItem(BrowserMenuAction.printPage),
                  _buildItem(BrowserMenuAction.addToHomeScreen),
                ],
                for (final a in const [
                  BrowserMenuAction.history,
                  BrowserMenuAction.bookmarks,
                ])
                  _buildItem(a),
                if (isUpdateAvailable) _buildItem(BrowserMenuAction.updateAvailable),
                _buildItem(BrowserMenuAction.settings),
              ],
            ),
          ),
        );

        if (PlatformViewRendering.useHcpp) return card;
        // No ripple animation over GeckoView on classic HC.
        return Theme(
          data: Theme.of(context).copyWith(splashFactory: NoSplash.splashFactory),
          child: card,
        );
      },
    );
  }

  Widget _buildQuickGrid(List<Widget> tiles) {
    const columns = 3;
    final rows = <Widget>[];
    for (var i = 0; i < tiles.length; i += columns) {
      final rowTiles = <Widget>[];
      for (var c = 0; c < columns; c++) {
        final idx = i + c;
        rowTiles.add(idx < tiles.length ? tiles[idx] : const Expanded(child: SizedBox.shrink()));
      }
      if (i > 0) rows.add(const SizedBox(height: 4));
      rows.add(Row(children: rowTiles));
    }
    return Column(mainAxisSize: MainAxisSize.min, children: rows);
  }

  Widget _quickActionTile(
    BrowserMenuAction action, {
    bool enabled = true,
    IconData? iconOverride,
    Color? colorOverride,
    String? labelOverride,
  }) {
    final fg = enabled
        ? (colorOverride ?? colorScheme.onSurface)
        : colorScheme.onSurface.withValues(alpha: 0.3);
    final labelColor = enabled
        ? colorScheme.onSurfaceVariant
        : colorScheme.onSurface.withValues(alpha: 0.3);
    return Expanded(
      child: BouncyTap(
        pressedScale: 0.94,
        overGeckoView: true,
        child: InkWell(
          borderRadius: BorderRadius.circular(AppRadius.m3Md),
          onTap: enabled ? () => onAction(action) : null,
          child: Padding(
            padding: const EdgeInsets.symmetric(vertical: 8, horizontal: 2),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(iconOverride ?? action.icon, size: 21, color: fg),
                const SizedBox(height: 5),
                Text(
                  labelOverride ?? action.label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: AppTypography.bodyXs.copyWith(
                    fontSize: 11,
                    fontWeight: FontWeight.w500,
                    color: labelColor,
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildItem(BrowserMenuAction action, {bool enabled = true}) {
    final iconColor = enabled ? colorScheme.onSurfaceVariant : colorScheme.onSurface.withValues(alpha: 0.3);
    final textColor = enabled ? colorScheme.onSurface : colorScheme.onSurface.withValues(alpha: 0.35);
    final isFullScreenAction = action == BrowserMenuAction.fullScreen;
    final isDesktopAction = action == BrowserMenuAction.desktopMode;
    final label = isFullScreenAction && isAppFullScreen
        ? 'Exit full screen'
        : (isDesktopAction && isDesktopMode ? 'Mobile mode' : action.label);
    final icon = isFullScreenAction && isAppFullScreen
        ? PhosphorIcons.arrowsIn
        : (isDesktopAction && isDesktopMode ? PhosphorIcons.deviceMobile : action.icon);
    final row = InkWell(
      onTap: enabled ? () => onAction(action) : null,
      child: SizedBox(
        height: 44,
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: AppSpacing.x3),
          child: Row(
            children: [
              Icon(icon, size: 20, color: iconColor),
              const SizedBox(width: AppSpacing.x3),
              Expanded(
                child: action == BrowserMenuAction.updateAvailable
                    ? Row(
                        mainAxisSize: MainAxisSize.min,
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Flexible(
                            child: Text(
                              label,
                              style: AppTypography.bodyMd.copyWith(
                                fontWeight: FontWeight.w500,
                                color: textColor,
                              ),
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                            ),
                          ),
                          const SizedBox(width: 3),
                          Transform.translate(
                            offset: const Offset(0, -1),
                            child: const _BlinkingRedDot(),
                          ),
                        ],
                      )
                    : Text(
                        label,
                        style: AppTypography.bodyMd.copyWith(
                          fontWeight: FontWeight.w500,
                          color: textColor,
                        ),
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                      ),
              ),
            ],
          ),
        ),
      ),
    );
    return BouncyTap(
      pressedScale: 0.97,
      overshoot: false,
      overGeckoView: true,
      child: row,
    );
  }
}

class _BlinkingRedDot extends StatefulWidget {
  const _BlinkingRedDot();

  @override
  State<_BlinkingRedDot> createState() => _BlinkingRedDotState();
}

class _BlinkingRedDotState extends State<_BlinkingRedDot> with SingleTickerProviderStateMixin {
  late final AnimationController _controller;

  @override
  void initState() {
    super.initState();
    _controller = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 800),
    )..repeat(reverse: true);
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return FadeTransition(
      opacity: Tween<double>(begin: 0.25, end: 1.0).animate(_controller),
      child: Container(
        width: 8,
        height: 8,
        decoration: const BoxDecoration(
          color: Color(0xFFEF4444),
          shape: BoxShape.circle,
        ),
      ),
    );
  }
}

/// Backwards-compatibility alias.
typedef BrowserOverflowMenu = BrowserMenuPopup;
