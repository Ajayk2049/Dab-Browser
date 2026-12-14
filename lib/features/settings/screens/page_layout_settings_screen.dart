import 'package:flutter/material.dart';
import 'package:phosphoricons_flutter/phosphoricons_flutter.dart';
import '../services/browser_behavior_settings_service.dart';
import '../widgets/settings_app_bar.dart';
import '../widgets/settings_group_card.dart';

/// Controls how Dab handles pages that are wider than the mobile viewport.
class PageLayoutSettingsScreen extends StatefulWidget {
  const PageLayoutSettingsScreen({super.key});

  @override
  State<PageLayoutSettingsScreen> createState() =>
      _PageLayoutSettingsScreenState();
}

class _PageLayoutSettingsScreenState extends State<PageLayoutSettingsScreen> {
  Future<void> _toggle(bool next) => BrowserBehaviorSettingsService.instance
      .setPreventHorizontalOverflow(next);

  @override
  Widget build(BuildContext context) {
    final service = BrowserBehaviorSettingsService.instance;
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final scaffoldBg = isDark
        ? const Color(0xFF0C0E14)
        : const Color(0xFFF8FAFC);
    const headerColor = Color(0xFF64748B);

    return Scaffold(
      backgroundColor: scaffoldBg,
      appBar: SettingsAppBar(
        title: 'Page layout',
        showSearch: false,
        onBack: () => Navigator.of(context).maybePop(),
      ),
      body: ListenableBuilder(
        listenable: service,
        builder: (context, _) {
          return ListView(
            padding: const EdgeInsets.fromLTRB(16.0, 8.0, 16.0, 32.0),
            children: [
              _buildSectionHeader('PAGE RENDERING', headerColor),
              SettingsGroupCard(
                items: [
                  SettingsRowItem(
                    icon: PhosphorIcons.arrowsHorizontal,
                    title: 'Fit wide pages to screen',
                    subtitle:
                        'Scale pages down slightly so the whole page fits instead of scrolling sideways.',
                    trailing: _buildSwitch(
                      service.preventHorizontalOverflow,
                      isDark,
                      _toggle,
                    ),
                    onTap: () => _toggle(!service.preventHorizontalOverflow),
                  ),
                ],
              ),
              const SizedBox(height: 20.0),
              _buildSectionHeader('HOW IT WORKS', headerColor),
              _buildInfoCard(isDark),
            ],
          );
        },
      ),
    );
  }

  Widget _buildInfoCard(bool isDark) {
    final bg = isDark ? const Color(0xFF131722) : const Color(0xFFFFFFFF);
    final border = isDark ? const Color(0xFF272E3F) : const Color(0xFFE2E8F0);
    final textColor = isDark
        ? const Color(0xFF94A3B8)
        : const Color(0xFF64748B);
    return Container(
      padding: const EdgeInsets.all(16.0),
      decoration: BoxDecoration(
        color: bg,
        borderRadius: BorderRadius.circular(18.0),
        border: Border.all(color: border, width: 1.0),
      ),
      child: Text(
        'Only applies in Mobile mode. The page is scaled down just enough to '
        'fit, up to 70%. If a page would need to shrink further, it is left '
        'scrollable rather than clipped. Desktop mode pages are left '
        'untouched. Changes take effect after reloading a page.',
        style: TextStyle(
          fontFamily: 'Inter',
          fontSize: 13.0,
          height: 1.45,
          color: textColor,
        ),
      ),
    );
  }

  Widget _buildSectionHeader(String title, Color color) => Padding(
    padding: const EdgeInsets.only(left: 4.0, bottom: 8.0),
    child: Text(
      title,
      style: TextStyle(
        fontFamily: 'Inter',
        fontSize: 11.0,
        fontWeight: FontWeight.w600,
        letterSpacing: 0.5,
        color: color,
      ),
    ),
  );

  Widget _buildSwitch(bool value, bool isDark, ValueChanged<bool> onChanged) {
    return SizedBox(
      height: 24.0,
      child: Switch(
        value: value,
        onChanged: onChanged,
        activeThumbColor: isDark ? Colors.white : const Color(0xFF0F172A),
        activeTrackColor: isDark
            ? const Color(0xFF334155)
            : const Color(0xFFE2E8F0),
        inactiveThumbColor: isDark
            ? const Color(0xFF64748B)
            : const Color(0xFF94A3B8),
        inactiveTrackColor: isDark
            ? const Color(0xFF1E2433)
            : const Color(0xFFF1F5F9),
        materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
      ),
    );
  }
}
