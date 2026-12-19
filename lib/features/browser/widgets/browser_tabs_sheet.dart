import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:phosphoricons_flutter/phosphoricons_flutter.dart';
import '../../../theme/tokens/app_typography.dart';
import '../../../theme/widgets/bouncy_motion.dart';
import '../models/browser_tab.dart';
import 'tab_favicon.dart';

/// Modal bottom sheet for managing tabs with independent normal and private pools.
/// Complies with rules.md §13, §29.2 (< 250 lines).
class BrowserTabsSheet extends StatefulWidget {
  final List<BrowserTabInfo> normalTabs;
  final List<BrowserTabInfo> privateTabs;
  final int initialSegment;
  final void Function(String id, bool isPrivate) onSelect;
  final void Function(String id, bool isPrivate) onClose;
  final void Function(bool isPrivate) onNewTab;
  final void Function(bool isPrivate)? onCloseAll;

  const BrowserTabsSheet({
    super.key,
    required this.normalTabs,
    required this.privateTabs,
    this.initialSegment = 0,
    required this.onSelect,
    required this.onClose,
    required this.onNewTab,
    this.onCloseAll,
  });

  @override
  State<BrowserTabsSheet> createState() => _BrowserTabsSheetState();
}

class _BrowserTabsSheetState extends State<BrowserTabsSheet> {
  late final List<BrowserTabInfo> _normalTabs;
  late final List<BrowserTabInfo> _privateTabs;
  late int _seg;

  @override
  void initState() {
    super.initState();
    // Newest tabs at the top; the first-opened tab ends up at the bottom.
    _normalTabs = widget.normalTabs.reversed.toList();
    _privateTabs = widget.privateTabs.reversed.toList();
    _seg = widget.initialSegment.clamp(0, 1);
  }

  Future<void> _confirmCloseAll(bool isPriv) async {
    final pool = isPriv ? _privateTabs : _normalTabs;
    if (pool.isEmpty) return;
    final dark = Theme.of(context).brightness == Brightness.dark || isPriv;
    final bg = dark ? const Color(0xFF161B26) : Colors.white;
    final fg = dark ? Colors.white : const Color(0xFF0F172A);
    final muted = dark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);

    final confirmed = await showDialog<bool>(
      context: context,
      builder: (ctx) => AlertDialog(
        backgroundColor: bg,
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(20)),
        title: Text(
          isPriv ? 'Close all private tabs?' : 'Close all tabs?',
          style: TextStyle(fontWeight: FontWeight.w700, color: fg, fontSize: 18),
        ),
        content: Text(
          'This will close all ${pool.length} open ${isPriv ? 'private ' : ''}${pool.length == 1 ? 'tab' : 'tabs'}.',
          style: TextStyle(color: muted, fontSize: 13.5),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(ctx).pop(false),
            child: Text('Cancel', style: TextStyle(color: muted)),
          ),
          FilledButton(
            onPressed: () => Navigator.of(ctx).pop(true),
            style: FilledButton.styleFrom(
              backgroundColor: const Color(0xFFEF4444),
              foregroundColor: Colors.white,
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(12)),
            ),
            child: const Text('Close all'),
          ),
        ],
      ),
    );
    if (confirmed != true || !mounted) return;

    final ids = pool.map((t) => t.id).toList();
    setState(() => pool.clear());
    if (widget.onCloseAll != null) {
      widget.onCloseAll!(isPriv);
    } else {
      for (final id in ids) {
        widget.onClose(id, isPriv);
      }
    }
    if (mounted) Navigator.of(context).pop();
  }

  void _handleClose(String id, bool isPriv) {
    setState(() {
      if (isPriv) {
        _privateTabs.removeWhere((t) => t.id == id);
      } else {
        _normalTabs.removeWhere((t) => t.id == id);
      }
    });
    widget.onClose(id, isPriv);
    final remaining = isPriv ? _privateTabs : _normalTabs;
    if (remaining.isEmpty && mounted) {
      Navigator.of(context).pop();
    }
  }

  @override
  Widget build(BuildContext context) {
    final dark = Theme.of(context).brightness == Brightness.dark;
    final isPriv = _seg == 1;
    final currentTabs = isPriv ? _privateTabs : _normalTabs;
    final bg = dark || isPriv ? const Color(0xFF131620) : const Color(0xFFFFFFFF);
    final border = dark || isPriv ? const Color(0xFF1E2433) : const Color(0xFFE2E8F0);
    final handle = dark || isPriv ? const Color(0xFF334155) : const Color(0xFFCBD5E1);
    // Keep one stable compact sheet height for empty, normal and private segments.
    // Extra tabs scroll inside the fixed viewport instead of growing the sheet.
    final sheetHeight = math.min(MediaQuery.sizeOf(context).height * 0.75, 420.0);
    final isDarkSheet = dark || isPriv;

    return AnnotatedRegion<SystemUiOverlayStyle>(
      value: SystemUiOverlayStyle(
        systemNavigationBarColor: bg,
        systemNavigationBarIconBrightness: isDarkSheet ? Brightness.light : Brightness.dark,
        systemNavigationBarDividerColor: Colors.transparent,
        systemNavigationBarContrastEnforced: false,
      ),
      child: SizedBox(
        height: sheetHeight,
        child: ClipRRect(
          borderRadius: const BorderRadius.vertical(top: Radius.circular(24)),
          child: DecoratedBox(
            decoration: BoxDecoration(
              color: bg,
              border: Border(top: BorderSide(color: border)),
            ),
            child: SafeArea(
              top: false,
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Padding(
                    padding: const EdgeInsets.symmetric(vertical: 12),
                    child: Container(
                      width: 36,
                      height: 4,
                      decoration: BoxDecoration(color: handle, borderRadius: BorderRadius.circular(2)),
                    ),
                  ),
                  Padding(
                    padding: const EdgeInsets.symmetric(horizontal: 16),
                    child: Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        _SegControl(
                          dark: isDarkSheet,
                          normalCount: _normalTabs.length,
                          privateCount: _privateTabs.length,
                          seg: _seg,
                          onSeg: (i) => setState(() => _seg = i),
                        ),
                        if (currentTabs.isNotEmpty)
                          Row(
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              TabSheetNewTabBtn(dark: isDarkSheet, onTap: () => widget.onNewTab(isPriv)),
                              const SizedBox(width: 6),
                              _buildMoreMenu(isPriv, isDarkSheet),
                            ],
                          ),
                      ],
                    ),
                  ),
                  const SizedBox(height: 14),
                  Flexible(
                    child: AnimatedSwitcher(
                      duration: const Duration(milliseconds: 220),
                      switchInCurve: Curves.easeOutCubic,
                      switchOutCurve: Curves.easeInCubic,
                      transitionBuilder: (child, animation) => FadeTransition(
                        opacity: animation,
                        child: SlideTransition(
                          position: Tween<Offset>(
                            begin: Offset(isPriv ? 0.06 : -0.06, 0),
                            end: Offset.zero,
                          ).animate(animation),
                          child: child,
                        ),
                      ),
                      child: currentTabs.isEmpty
                          ? KeyedSubtree(
                              key: ValueKey('tabs_empty_$isPriv'),
                              child: _buildEmptyState(isPriv, isDarkSheet),
                            )
                          : StaggeredPopInScope(
                              key: ValueKey('tabs_list_$isPriv'),
                              overGeckoView: true,
                              child: ListView.separated(
                                padding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
                                itemCount: currentTabs.length,
                                separatorBuilder: (_, _) => const SizedBox(height: 10),
                                itemBuilder: (_, i) => StaggeredPopInItem(
                                  index: i,
                                  child: TabItemTile(
                                    tab: currentTabs[i],
                                    dark: isDarkSheet,
                                    onSelect: () => widget.onSelect(currentTabs[i].id, isPriv),
                                    onClose: () => _handleClose(currentTabs[i].id, isPriv),
                                  ),
                                ),
                              ),
                            ),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildMoreMenu(bool isPriv, bool isDark) {
    final fg = isDark ? Colors.white : const Color(0xFF0F172A);
    final menuBg = isDark ? const Color(0xFF1A202E) : Colors.white;
    return PopupMenuButton<String>(
      tooltip: 'Tab options',
      color: menuBg,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
      onSelected: (value) {
        if (value == 'close_all') {
          _confirmCloseAll(isPriv);
        }
      },
      itemBuilder: (_) => [
        PopupMenuItem<String>(
          value: 'close_all',
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              const Icon(PhosphorIcons.xCircle, size: 18, color: Color(0xFFEF4444)),
              const SizedBox(width: 10),
              Text(
                isPriv ? 'Close all private tabs' : 'Close all tabs',
                style: TextStyle(fontSize: 13.5, fontWeight: FontWeight.w600, color: fg),
              ),
            ],
          ),
        ),
      ],
      child: SizedBox(
        width: 34,
        height: 34,
        child: Center(
          child: Icon(PhosphorIcons.dotsThreeVerticalBold, size: 20, color: fg),
        ),
      ),
    );
  }

  Widget _buildEmptyState(bool isPriv, bool isDark) {
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 32),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Container(
            width: 56,
            height: 56,
            decoration: BoxDecoration(
              color: isDark ? const Color(0xFF1E2433) : const Color(0xFFF1F5F9),
              shape: BoxShape.circle,
            ),
            child: Icon(isPriv ? PhosphorIcons.detective : PhosphorIcons.browsers, size: 28, color: isDark ? Colors.white : const Color(0xFF0F172A)),
          ),
          const SizedBox(height: 14),
          Text(
            isPriv ? 'Private Browsing' : 'No open tabs',
            style: AppTypography.displaySm.copyWith(
              fontWeight: FontWeight.bold,
              color: isDark ? Colors.white : const Color(0xFF0F172A),
            ),
          ),
          const SizedBox(height: 6),
          Text(
            isPriv
                ? "Pages in private tabs aren't saved in your history and disappear when closed."
                : 'Open a new tab to start browsing.',
            textAlign: TextAlign.center,
            style: AppTypography.bodySm.copyWith(color: const Color(0xFF94A3B8)),
          ),
          const SizedBox(height: 20),
          TabSheetNewTabBtn(dark: isDark, onTap: () => widget.onNewTab(isPriv)),
        ],
      ),
    );
  }
}

class _SegControl extends StatelessWidget {
  final bool dark;
  final int normalCount;
  final int privateCount;
  final int seg;
  final ValueChanged<int> onSeg;

  const _SegControl({
    required this.dark,
    required this.normalCount,
    required this.privateCount,
    required this.seg,
    required this.onSeg,
  });

  @override
  Widget build(BuildContext context) {
    final bg = dark ? const Color(0xFF1A1F2C) : const Color(0xFFF1F5F9);
    final brd = dark ? const Color(0xFF272E3F) : const Color(0xFFE2E8F0);
    return Container(
      height: 38,
      padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 3),
      decoration: BoxDecoration(color: bg, borderRadius: BorderRadius.circular(18), border: Border.all(color: brd)),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          TabSheetSegmentBtn('Tabs', PhosphorIcons.browsers, normalCount, seg == 0, dark, () => onSeg(0)),
          const SizedBox(width: 4),
          TabSheetSegmentBtn('Private', PhosphorIcons.detective, privateCount > 0 ? privateCount : null, seg == 1, dark, () => onSeg(1)),
        ],
      ),
    );
  }
}
