import 'package:flutter/material.dart';
import 'package:phosphoricons_flutter/phosphoricons_flutter.dart';
import '../../../shared/utils/responsive_layout.dart';
import '../../../theme/tokens/app_colors.dart';
import '../../../theme/tokens/app_radius.dart';
import '../../../theme/tokens/app_spacing.dart';
import '../../../theme/tokens/app_typography.dart';
import '../../../theme/widgets/bouncy_motion.dart';
import '../../settings/services/homepage_settings_service.dart';
import '../models/home_content_item.dart';
import 'quick_link_squircle.dart';

/// Monochrome start page featuring the app icon, name, time-of-day greeting,
/// search box with voice search mic action, and quick access shortcuts.
class BrowserHomeView extends StatefulWidget {
  final ValueChanged<String> onOpenUrl;
  final VoidCallback onAddQuickLink;
  final ValueChanged<QuickLink>? onRemoveQuickLink;
  final VoidCallback? onSearchTap;
  final ValueChanged<double>? onSearchBoxTap;
  final VoidCallback? onVoiceSearch;
  final List<QuickLink> quickLinks;
  final DateTime? now;

  const BrowserHomeView({
    super.key,
    required this.onOpenUrl,
    required this.onAddQuickLink,
    this.onRemoveQuickLink,
    this.onSearchTap,
    this.onSearchBoxTap,
    this.onVoiceSearch,
    this.quickLinks = QuickLink.defaults,
    this.now,
  });

  static String greetingForHour(int hour) {
    if (hour >= 5 && hour < 12) return 'Good morning';
    if (hour >= 12 && hour < 17) return 'Good afternoon';
    if (hour >= 17 && hour < 22) return 'Good evening';
    return 'Good night';
  }

  @override
  State<BrowserHomeView> createState() => _BrowserHomeViewState();
}

class _BrowserHomeViewState extends State<BrowserHomeView> {
  final GlobalKey _searchBoxKey = GlobalKey();

  void _handleSearchBoxTap() {
    if (widget.onSearchBoxTap != null) {
      var topOffset = 0.0;
      final box = _searchBoxKey.currentContext?.findRenderObject() as RenderBox?;
      if (box != null && box.hasSize) {
        final topPadding = MediaQuery.paddingOf(context).top;
        final boxGlobalY = box.localToGlobal(Offset.zero).dy;
        topOffset = (boxGlobalY - topPadding - AppSpacing.x3).clamp(0.0, 520.0);
      }
      widget.onSearchBoxTap!(topOffset);
      return;
    }
    widget.onSearchTap?.call();
  }

  @override
  Widget build(BuildContext context) {
    final colorScheme = Theme.of(context).colorScheme;
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final bgColor = isDark ? AppColors.homeBackgroundDark : AppColors.homeBackgroundLight;
    final borderColor = isDark
        ? const Color(0xFF1E293B).withValues(alpha: 0.75)
        : colorScheme.outlineVariant.withValues(alpha: 0.35);
    final greeting = BrowserHomeView.greetingForHour((widget.now ?? DateTime.now()).hour);

    return ListenableBuilder(
      listenable: HomepageSettingsService.instance,
      builder: (context, _) {
        final hs = HomepageSettingsService.instance.settings;

        return Container(
          color: bgColor,
          alignment: Alignment.topCenter,
          child: ConstrainedBox(
            constraints: const BoxConstraints(maxWidth: ResponsiveLayout.homeContentMaxWidth),
            child: StaggeredPopInScope(
              child: ListView(
                padding: const EdgeInsets.fromLTRB(
                  AppSpacing.x4,
                  AppSpacing.x8 + AppSpacing.x4,
                  AppSpacing.x4,
                  AppSpacing.x6,
                ),
                children: [
                  StaggeredPopInItem(
                    index: 0,
                    child: Center(child: _buildAppIcon(isDark, borderColor)),
                  ),
                  const SizedBox(height: AppSpacing.x4),
                  StaggeredPopInItem(
                    index: 1,
                    child: Column(
                      children: [
                        Text(
                          'Dab Browser',
                          textAlign: TextAlign.center,
                          style: AppTypography.displayMd.copyWith(
                            fontSize: 28,
                            fontWeight: FontWeight.w700,
                            letterSpacing: -0.5,
                            color: colorScheme.onSurface,
                          ),
                        ),
                        const SizedBox(height: AppSpacing.x1),
                        Text(
                          greeting,
                          textAlign: TextAlign.center,
                          style: AppTypography.bodyMd.copyWith(
                            color: colorScheme.onSurfaceVariant,
                            fontWeight: FontWeight.w400,
                          ),
                        ),
                      ],
                    ),
                  ),
                  const SizedBox(height: AppSpacing.x6),
                  StaggeredPopInItem(
                    index: 2,
                    child: _buildSearchBox(colorScheme, isDark, borderColor),
                  ),
                  if (hs.showTopSites) ...[
                    const SizedBox(height: AppSpacing.x6 + AppSpacing.x2),
                    StaggeredPopInItem(
                      index: 3,
                      child: _buildQuickLinksGrid(colorScheme, isDark, borderColor),
                    ),
                  ],
                ],
              ),
            ),
          ),
        );
      },
    );
  }

  Widget _buildAppIcon(bool isDark, Color borderColor) {
    final bgColor = isDark ? const Color(0xFF131722) : Colors.white;
    final logo = Image.asset('assets/images/splash_icon.png', fit: BoxFit.contain);

    return Container(
      width: 68,
      height: 68,
      padding: const EdgeInsets.all(10),
      decoration: BoxDecoration(
        color: bgColor,
        borderRadius: BorderRadius.circular(20),
        border: Border.all(color: borderColor, width: 1.2),
        boxShadow: [
          BoxShadow(
            color: isDark
                ? Colors.black.withValues(alpha: 0.35)
                : const Color(0xFF0F172A).withValues(alpha: 0.06),
            blurRadius: 16,
            offset: const Offset(0, 6),
          ),
        ],
      ),
      child: isDark
          ? ColorFiltered(
              colorFilter: const ColorFilter.mode(Colors.white, BlendMode.srcIn),
              child: logo,
            )
          : logo,
    );
  }

  Widget _buildSearchBox(ColorScheme colorScheme, bool isDark, Color borderColor) {
    final pillBg = isDark ? const Color(0xFF131722) : colorScheme.surfaceContainerLowest;
    final iconColor = colorScheme.onSurfaceVariant;

    return Container(
      key: _searchBoxKey,
      height: 54,
      decoration: BoxDecoration(
        color: pillBg,
        borderRadius: BorderRadius.circular(AppRadius.pill),
        border: Border.all(color: borderColor, width: 1.0),
        boxShadow: [
          BoxShadow(
            color: isDark
                ? Colors.black.withValues(alpha: 0.28)
                : const Color(0xFF0F172A).withValues(alpha: 0.05),
            blurRadius: 14,
            offset: const Offset(0, 4),
          ),
        ],
      ),
      child: Material(
        color: Colors.transparent,
        child: Row(
          children: [
            Expanded(
              child: InkWell(
                onTap: _handleSearchBoxTap,
                borderRadius: const BorderRadius.horizontal(
                  left: Radius.circular(AppRadius.pill),
                ),
                child: SizedBox(
                  height: 54,
                  child: Row(
                    children: [
                      const SizedBox(width: AppSpacing.x4 + 2),
                      Icon(PhosphorIcons.magnifyingGlass, size: 20, color: iconColor),
                      const SizedBox(width: AppSpacing.x3),
                      Expanded(
                        child: Text(
                          'Search the internet',
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: AppTypography.bodyLg.copyWith(
                            fontSize: 15,
                            color: colorScheme.onSurfaceVariant,
                            fontWeight: FontWeight.w400,
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
            Padding(
              padding: const EdgeInsets.only(right: 6),
              child: BouncyTap(
                pressedScale: 0.92,
                child: IconButton(
                  tooltip: 'Voice search',
                  onPressed: widget.onVoiceSearch,
                  icon: Icon(PhosphorIcons.microphone, size: 21, color: colorScheme.onSurface),
                  style: IconButton.styleFrom(
                    minimumSize: const Size(42, 42),
                    tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                  ),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildQuickLinksGrid(ColorScheme colorScheme, bool isDark, Color borderColor) {
    final allItems = [
      ...widget.quickLinks,
      const QuickLink(id: 'add', title: 'Add', url: '', letter: '+'),
    ];

    return LayoutBuilder(
      builder: (context, constraints) {
        final columns = ResponsiveLayout.isTablet(context)
            ? (constraints.maxWidth / 96).floor().clamp(4, 8)
            : 4;
        final itemWidth = constraints.maxWidth / columns;
        return Wrap(
          runSpacing: AppSpacing.x4,
          children: [
            for (final item in allItems)
              SizedBox(
                width: itemWidth,
                child: Center(
                  child: QuickLinkSquircle(
                    item: item,
                    isDark: isDark,
                    borderColor: borderColor,
                    onTap: item.isAddButton ? widget.onAddQuickLink : () => widget.onOpenUrl(item.url),
                    onLongPress: item.isAddButton ? null : () => widget.onRemoveQuickLink?.call(item),
                  ),
                ),
              ),
          ],
        );
      },
    );
  }
}
