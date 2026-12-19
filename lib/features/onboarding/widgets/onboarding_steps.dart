import 'package:flutter/material.dart';
import 'package:phosphoricons_flutter/phosphoricons_flutter.dart';
import '../../browser/models/search_engine.dart';
import '../../settings/models/appearance_settings_model.dart';
import 'onboarding_animations.dart';
import 'onboarding_components.dart';
import 'onboarding_icons.dart';

/// Step 1: Welcome Screen ("Dab Browser").
class WelcomeStepView extends StatelessWidget {
  final bool isDark;
  final VoidCallback onGetStarted;
  final VoidCallback? onRestoreBackup;

  const WelcomeStepView({
    super.key,
    required this.isDark,
    required this.onGetStarted,
    this.onRestoreBackup,
  });

  @override
  Widget build(BuildContext context) {
    final fg = isDark ? Colors.white : const Color(0xFF0F172A);
    final muted = isDark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);
    final iconBg = isDark ? const Color(0xFF1A2130) : const Color(0xFFF1F5F9);
    final iconBorder = isDark ? const Color(0xFF272E3F) : const Color(0xFFE2E8F0);

    return OnboardingStepMotion(
      builder: (context, anim) => Column(
        children: [
          Expanded(
            child: LayoutBuilder(
              builder: (context, constraints) => SingleChildScrollView(
                padding: const EdgeInsets.fromLTRB(24, 16, 24, 12),
                child: ConstrainedBox(
                  constraints: BoxConstraints(
                    minHeight: (constraints.maxHeight - 28).clamp(0.0, double.infinity),
                  ),
                  child: Column(
                    mainAxisAlignment: MainAxisAlignment.center,
                    children: [
                      BouncyReveal(
                        animation: anim,
                        start: 0.00,
                        end: 0.46,
                        offsetY: 16,
                        // Fade/slide only: scaling the hero re-rasterises its
                        // blurred shadow on every entrance frame.
                        beginScale: 1.0,
                        child: DabAppLogoWidget(isDark: isDark),
                      ),
                      const SizedBox(height: 24),
                      BouncyLetterTitle(
                        animation: anim,
                        text: 'Dab Browser',
                        start: 0.10,
                        end: 0.62,
                        style: TextStyle(fontSize: 30, fontWeight: FontWeight.w700, color: fg),
                      ),
                      const SizedBox(height: 10),
                      BouncyReveal(
                        animation: anim,
                        start: 0.20,
                        end: 0.64,
                        offsetY: 16,
                        beginScale: 0.96,
                        child: Text(
                          'A faster, cleaner, more private way to browse the web.',
                          textAlign: TextAlign.center,
                          style: TextStyle(fontSize: 14, height: 1.45, color: muted),
                        ),
                      ),
                      const SizedBox(height: 24),
                      BouncyReveal(
                        animation: anim,
                        start: 0.28,
                        end: 0.70,
                        offsetY: 20,
                        beginScale: 0.95,
                        child: OnboardingSectionCard(
                          isDark: isDark,
                          children: [
                            BouncyReveal(
                              animation: anim,
                              start: 0.36,
                              end: 0.78,
                              offsetY: 14,
                              beginScale: 0.94,
                              child: _featureRow(
                                iconBg: iconBg,
                                iconBorder: iconBorder,
                                leading: UBlockShieldIcon(
                                  size: 20,
                                  shieldColor: fg,
                                  textColor: isDark ? const Color(0xFF1A2130) : Colors.white,
                                ),
                                label: 'uBlock Origin built-in',
                                fg: fg,
                              ),
                            ),
                            BouncyReveal(
                              animation: anim,
                              start: 0.43,
                              end: 0.84,
                              offsetY: 14,
                              beginScale: 0.94,
                              child: _featureRow(
                                iconBg: iconBg,
                                iconBorder: iconBorder,
                                leading: TorrentSwirlIcon(size: 20, color: fg),
                                label: 'Direct torrent downloads',
                                fg: fg,
                              ),
                            ),
                            BouncyReveal(
                              animation: anim,
                              start: 0.50,
                              end: 0.90,
                              offsetY: 14,
                              beginScale: 0.94,
                              child: _featureRow(
                                iconBg: iconBg,
                                iconBorder: iconBorder,
                                leading: Container(
                                  width: 20,
                                  height: 16,
                                  decoration: BoxDecoration(
                                    color: fg,
                                    borderRadius: BorderRadius.circular(4),
                                  ),
                                  alignment: Alignment.center,
                                  child: Icon(
                                    PhosphorIcons.playFill,
                                    size: 10,
                                    color: isDark ? const Color(0xFF1A2130) : Colors.white,
                                  ),
                                ),
                                label: 'YouTube downloader built-in',
                                fg: fg,
                              ),
                            ),
                          ],
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
          ),
          Padding(
            padding: const EdgeInsets.fromLTRB(24, 8, 24, 16),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                BouncyReveal(
                  animation: anim,
                  start: 0.56,
                  end: 0.92,
                  offsetY: 12,
                  beginScale: 0.92,
                  child: OnboardingPageIndicator(count: 6, currentPage: 0, isDark: isDark),
                ),
                const SizedBox(height: 14),
                BouncyReveal(
                  animation: anim,
                  start: 0.60,
                  end: 0.98,
                  offsetY: 18,
                  beginScale: 0.94,
                  child: _primaryButton(label: 'Get started', isDark: isDark, onPressed: onGetStarted),
                ),
                if (onRestoreBackup != null) ...[
                  const SizedBox(height: 10),
                  BouncyReveal(
                    animation: anim,
                    start: 0.64,
                    end: 1.0,
                    offsetY: 14,
                    beginScale: 0.96,
                    child: SizedBox(
                      width: double.infinity,
                      height: 46,
                      child: TextButton.icon(
                        onPressed: onRestoreBackup,
                        style: TextButton.styleFrom(
                          foregroundColor: muted,
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
                        ),
                        icon: const Icon(PhosphorIcons.floppyDisk, size: 17),
                        label: const Text(
                          'Restore from backup',
                          style: TextStyle(fontSize: 14, fontWeight: FontWeight.w600),
                        ),
                      ),
                    ),
                  ),
                ],
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _featureRow({
    required Color iconBg,
    required Color iconBorder,
    required Widget leading,
    required String label,
    required Color fg,
  }) {
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
      child: Row(
        children: [
          Container(
            width: 34,
            height: 34,
            decoration: BoxDecoration(
              color: iconBg,
              borderRadius: BorderRadius.circular(9),
              border: Border.all(color: iconBorder),
            ),
            alignment: Alignment.center,
            child: leading,
          ),
          const SizedBox(width: 14),
          Expanded(
            child: Text(label, style: TextStyle(fontSize: 13.5, fontWeight: FontWeight.w500, color: fg)),
          ),
        ],
      ),
    );
  }
}

/// Step 2: Ad Blocking Opt-In ("Block ads & trackers").
class AdBlockingStepView extends StatelessWidget {
  final bool isDark;
  final bool isInstalling;
  final VoidCallback onEnable;
  final VoidCallback onNotNow;
  final VoidCallback? onBack;

  const AdBlockingStepView({
    super.key,
    required this.isDark,
    required this.isInstalling,
    required this.onEnable,
    required this.onNotNow,
    this.onBack,
  });

  @override
  Widget build(BuildContext context) {
    final fg = isDark ? Colors.white : const Color(0xFF0F172A);
    final muted = isDark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);
    final badgeBg = isDark ? const Color(0xFF1A2130) : const Color(0xFFEEF2F6);
    final badgeBorder = isDark ? const Color(0xFF272E3F) : const Color(0xFFE2E8F0);

    return OnboardingStepMotion(
      builder: (context, anim) => Column(
        children: [
          OnboardingHeaderBar(title: 'Ad blocking', isDark: isDark, onBack: onBack),
          Expanded(
            child: SingleChildScrollView(
              padding: const EdgeInsets.fromLTRB(24, 14, 24, 12),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  BouncyReveal(
                    animation: anim,
                    start: 0.00,
                    end: 0.38,
                    offsetY: 12,
                    beginScale: 0.96,
                    child: Text(
                      'STEP 2 OF 6',
                      style: TextStyle(
                        fontSize: 11.5,
                        fontWeight: FontWeight.w700,
                        letterSpacing: 0.9,
                        color: muted,
                      ),
                    ),
                  ),
                  const SizedBox(height: 14),
                  BouncyReveal(
                    animation: anim,
                    start: 0.06,
                    end: 0.50,
                    offsetY: 20,
                    beginScale: 0.72,
                    child: Container(
                      width: 80,
                      height: 80,
                      decoration: BoxDecoration(
                        color: badgeBg,
                        shape: BoxShape.circle,
                        border: Border.all(color: badgeBorder),
                      ),
                      alignment: Alignment.center,
                      child: UBlockShieldIcon(
                        size: 42,
                        shieldColor: fg,
                        textColor: badgeBg,
                      ),
                    ),
                  ),
                  const SizedBox(height: 16),
                  BouncyReveal(
                    animation: anim,
                    start: 0.14,
                    end: 0.56,
                    offsetY: 18,
                    beginScale: 0.94,
                    child: Text(
                      'Block ads & trackers',
                      style: TextStyle(fontSize: 26, fontWeight: FontWeight.w700, color: fg),
                    ),
                  ),
                  const SizedBox(height: 8),
                  BouncyReveal(
                    animation: anim,
                    start: 0.20,
                    end: 0.62,
                    offsetY: 16,
                    beginScale: 0.96,
                    child: Text(
                      'Dab strips intrusive ads, pop-ups and trackers on every site. Pages load faster and use less data.',
                      style: TextStyle(fontSize: 13.5, height: 1.45, color: muted),
                    ),
                  ),
                  const SizedBox(height: 16),
                  BouncyReveal(
                    animation: anim,
                    start: 0.26,
                    end: 0.68,
                    offsetY: 20,
                    beginScale: 0.95,
                    child: OnboardingSectionCard(
                      isDark: isDark,
                      children: [
                        BouncyReveal(
                          animation: anim,
                          start: 0.32,
                          end: 0.72,
                          offsetY: 12,
                          beginScale: 0.95,
                          child: _checkRow('No intrusive ads or pop-ups', fg, isDark),
                        ),
                        BouncyReveal(
                          animation: anim,
                          start: 0.38,
                          end: 0.78,
                          offsetY: 12,
                          beginScale: 0.95,
                          child: _checkRow('Faster page loads, less data', fg, isDark),
                        ),
                        BouncyReveal(
                          animation: anim,
                          start: 0.44,
                          end: 0.84,
                          offsetY: 12,
                          beginScale: 0.95,
                          child: _checkRow('Tracker blocking on every site', fg, isDark),
                        ),
                      ],
                    ),
                  ),
                  const SizedBox(height: 12),
                  BouncyReveal(
                    animation: anim,
                    start: 0.48,
                    end: 0.86,
                    offsetY: 14,
                    beginScale: 0.96,
                    child: OnboardingInfoBanner(
                      text: 'You can enable or disable ad blocking later in Settings › Extensions.',
                      isDark: isDark,
                    ),
                  ),
                ],
              ),
            ),
          ),
          Padding(
            padding: const EdgeInsets.fromLTRB(24, 8, 24, 14),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                BouncyReveal(
                  animation: anim,
                  start: 0.54,
                  end: 0.90,
                  offsetY: 12,
                  beginScale: 0.92,
                  child: OnboardingPageIndicator(count: 6, currentPage: 1, isDark: isDark),
                ),
                const SizedBox(height: 12),
                BouncyReveal(
                  animation: anim,
                  start: 0.58,
                  end: 0.94,
                  offsetY: 16,
                  beginScale: 0.94,
                  child: _primaryButton(
                    label: 'Enable ad blocking',
                    isDark: isDark,
                    onPressed: isInstalling ? null : onEnable,
                  ),
                ),
                const SizedBox(height: 10),
                BouncyReveal(
                  animation: anim,
                  start: 0.64,
                  end: 1.00,
                  offsetY: 16,
                  beginScale: 0.94,
                  child: BouncyPress(
                    child: SizedBox(
                      width: double.infinity,
                      height: 48,
                      child: OutlinedButton(
                        onPressed: isInstalling ? null : onNotNow,
                        style: OutlinedButton.styleFrom(
                          foregroundColor: fg,
                          side: BorderSide(
                            color: isDark ? const Color(0xFF272E3F) : const Color(0xFFCBD5E1),
                          ),
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16)),
                        ),
                        child: const Text('Not now', style: TextStyle(fontSize: 15, fontWeight: FontWeight.w600)),
                      ),
                    ),
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _checkRow(String text, Color fg, bool isDark) {
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 13),
      child: Row(
        children: [
          Container(
            width: 22,
            height: 22,
            decoration: BoxDecoration(color: fg, shape: BoxShape.circle),
            alignment: Alignment.center,
            child: Icon(
              PhosphorIcons.checkBold,
              size: 12,
              color: isDark ? const Color(0xFF0C0E14) : Colors.white,
            ),
          ),
          const SizedBox(width: 14),
          Expanded(
            child: Text(text, style: TextStyle(fontSize: 13.5, fontWeight: FontWeight.w500, color: fg)),
          ),
        ],
      ),
    );
  }
}

/// Step 3: Search Engine Selection ("Choose your default search").
/// Google is the first option and default selection.
class SearchEngineStepView extends StatelessWidget {
  final bool isDark;
  final SearchEngine selectedEngine;
  final ValueChanged<SearchEngine> onSelectEngine;
  final VoidCallback onContinue;
  final VoidCallback? onBack;

  const SearchEngineStepView({
    super.key,
    required this.isDark,
    required this.selectedEngine,
    required this.onSelectEngine,
    required this.onContinue,
    this.onBack,
  });

  static const _engines = [
    (SearchEngine.google, 'G', 'google.com'),
    (SearchEngine.duckDuckGo, 'D', 'duckduckgo.com'),
    (SearchEngine.bing, 'B', 'bing.com'),
    (SearchEngine.brave, '▲', 'search.brave.com'),
    (SearchEngine.startpage, 'S', 'startpage.com'),
  ];

  @override
  Widget build(BuildContext context) {
    final fg = isDark ? Colors.white : const Color(0xFF0F172A);
    final muted = isDark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);

    return OnboardingStepMotion(
      builder: (context, anim) => Column(
        children: [
          OnboardingHeaderBar(title: 'Search engine', isDark: isDark, onBack: onBack),
          Expanded(
            child: SingleChildScrollView(
              padding: const EdgeInsets.fromLTRB(24, 14, 24, 12),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  BouncyReveal(
                    animation: anim,
                    start: 0.00,
                    end: 0.36,
                    offsetY: 12,
                    beginScale: 0.96,
                    child: Text(
                      'STEP 3 OF 6',
                      style: TextStyle(
                        fontSize: 11.5,
                        fontWeight: FontWeight.w700,
                        letterSpacing: 0.9,
                        color: muted,
                      ),
                    ),
                  ),
                  const SizedBox(height: 12),
                  BouncyReveal(
                    animation: anim,
                    start: 0.08,
                    end: 0.48,
                    offsetY: 18,
                    beginScale: 0.94,
                    child: Text(
                      'Choose your default search',
                      style: TextStyle(fontSize: 25, fontWeight: FontWeight.w700, color: fg),
                    ),
                  ),
                  const SizedBox(height: 8),
                  BouncyReveal(
                    animation: anim,
                    start: 0.14,
                    end: 0.54,
                    offsetY: 14,
                    beginScale: 0.96,
                    child: Text(
                      'Pick the engine that powers your address bar searches.',
                      style: TextStyle(fontSize: 13.5, height: 1.4, color: muted),
                    ),
                  ),
                  const SizedBox(height: 18),
                  BouncyReveal(
                    animation: anim,
                    start: 0.20,
                    end: 0.62,
                    offsetY: 20,
                    beginScale: 0.95,
                    child: OnboardingSectionCard(
                      isDark: isDark,
                      children: [
                        for (var i = 0; i < _engines.length; i++)
                          BouncyReveal(
                            animation: anim,
                            start: 0.24 + i * 0.055,
                            end: 0.64 + i * 0.055,
                            offsetY: 12,
                            beginScale: 0.95,
                            child: OnboardingEngineRow(
                              engine: _engines[i].$1,
                              letter: _engines[i].$2,
                              domain: _engines[i].$3,
                              isSelected: selectedEngine == _engines[i].$1,
                              isDark: isDark,
                              onTap: () => onSelectEngine(_engines[i].$1),
                            ),
                          ),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ),
          Padding(
            padding: const EdgeInsets.fromLTRB(24, 8, 24, 14),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                BouncyReveal(
                  animation: anim,
                  start: 0.52,
                  end: 0.88,
                  offsetY: 12,
                  beginScale: 0.92,
                  child: OnboardingPageIndicator(count: 6, currentPage: 2, isDark: isDark),
                ),
                const SizedBox(height: 12),
                BouncyReveal(
                  animation: anim,
                  start: 0.56,
                  end: 0.94,
                  offsetY: 16,
                  beginScale: 0.94,
                  child: _primaryButton(label: 'Continue', isDark: isDark, onPressed: onContinue),
                ),
                const SizedBox(height: 10),
                BouncyReveal(
                  animation: anim,
                  start: 0.64,
                  end: 1.00,
                  offsetY: 12,
                  beginScale: 0.96,
                  child: Center(
                    child: Text(
                      'You can change this later in Settings › Search engine.',
                      textAlign: TextAlign.center,
                      style: TextStyle(fontSize: 12, color: muted),
                    ),
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

/// Step 6: Setup Complete ("You're all set").
class FinishSetupStepView extends StatelessWidget {
  final bool isDark;
  final bool adBlockingEnabled;
  final SearchEngine selectedEngine;
  final ToolbarPosition toolbarPosition;
  final ThemeMode themeMode;
  final VoidCallback onStartBrowsing;
  final VoidCallback? onBack;

  const FinishSetupStepView({
    super.key,
    required this.isDark,
    required this.adBlockingEnabled,
    required this.selectedEngine,
    this.toolbarPosition = ToolbarPosition.bottom,
    this.themeMode = ThemeMode.system,
    required this.onStartBrowsing,
    this.onBack,
  });

  @override
  Widget build(BuildContext context) {
    final fg = isDark ? Colors.white : const Color(0xFF0F172A);
    final muted = isDark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);

    return OnboardingStepMotion(
      builder: (context, anim) => Column(
        children: [
          OnboardingHeaderBar(title: 'Setup complete', isDark: isDark, onBack: onBack),
          Expanded(
            child: LayoutBuilder(
              builder: (context, constraints) => SingleChildScrollView(
                padding: const EdgeInsets.fromLTRB(24, 14, 24, 12),
                child: ConstrainedBox(
                  constraints: BoxConstraints(
                    minHeight: (constraints.maxHeight - 26).clamp(0.0, double.infinity),
                  ),
                  child: Column(
                    mainAxisAlignment: MainAxisAlignment.center,
                    children: [
                      BouncyReveal(
                        animation: anim,
                        start: 0.00,
                        end: 0.48,
                        offsetY: 22,
                        beginScale: 0.65,
                        child: Container(
                          width: 84,
                          height: 84,
                          decoration: BoxDecoration(color: fg, shape: BoxShape.circle),
                          alignment: Alignment.center,
                          child: Icon(
                            PhosphorIcons.checkBold,
                            size: 36,
                            color: isDark ? const Color(0xFF0C0E14) : Colors.white,
                          ),
                        ),
                      ),
                      const SizedBox(height: 20),
                      BouncyReveal(
                        animation: anim,
                        start: 0.12,
                        end: 0.56,
                        offsetY: 18,
                        beginScale: 0.94,
                        child: Text(
                          "You're all set",
                          textAlign: TextAlign.center,
                          style: TextStyle(fontSize: 28, fontWeight: FontWeight.w700, color: fg),
                        ),
                      ),
                      const SizedBox(height: 10),
                      BouncyReveal(
                        animation: anim,
                        start: 0.20,
                        end: 0.62,
                        offsetY: 14,
                        beginScale: 0.96,
                        child: Text(
                          'Dab is ready to go. Here is what we set up for you.',
                          textAlign: TextAlign.center,
                          style: TextStyle(fontSize: 14, height: 1.45, color: muted),
                        ),
                      ),
                      const SizedBox(height: 20),
                      BouncyReveal(
                        animation: anim,
                        start: 0.28,
                        end: 0.70,
                        offsetY: 20,
                        beginScale: 0.95,
                        child: OnboardingSectionCard(
                          isDark: isDark,
                          children: [
                            BouncyReveal(
                              animation: anim,
                              start: 0.36,
                              end: 0.76,
                              offsetY: 12,
                              beginScale: 0.95,
                              child: _summaryRow(
                                label: 'Ad blocking',
                                value: adBlockingEnabled ? 'Enabled' : 'Not enabled',
                                fg: fg,
                                muted: muted,
                              ),
                            ),
                            BouncyReveal(
                              animation: anim,
                              start: 0.44,
                              end: 0.84,
                              offsetY: 12,
                              beginScale: 0.95,
                              child: _summaryRow(
                                label: 'Search engine',
                                value: selectedEngine.displayName,
                                fg: fg,
                                muted: muted,
                              ),
                            ),
                            BouncyReveal(
                              animation: anim,
                              start: 0.49,
                              end: 0.88,
                              offsetY: 12,
                              beginScale: 0.95,
                              child: _summaryRow(
                                label: 'Toolbar position',
                                value: toolbarPosition.label,
                                fg: fg,
                                muted: muted,
                              ),
                            ),
                            BouncyReveal(
                              animation: anim,
                              start: 0.54,
                              end: 0.92,
                              offsetY: 12,
                              beginScale: 0.95,
                              child: _summaryRow(
                                label: 'Theme',
                                value: _themeModeLabel(themeMode),
                                fg: fg,
                                muted: muted,
                              ),
                            ),
                          ],
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
          ),
          Padding(
            padding: const EdgeInsets.fromLTRB(24, 8, 24, 14),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                BouncyReveal(
                  animation: anim,
                  start: 0.52,
                  end: 0.88,
                  offsetY: 12,
                  beginScale: 0.92,
                  child: OnboardingPageIndicator(count: 6, currentPage: 5, isDark: isDark),
                ),
                const SizedBox(height: 12),
                BouncyReveal(
                  animation: anim,
                  start: 0.58,
                  end: 0.95,
                  offsetY: 16,
                  beginScale: 0.94,
                  child: _primaryButton(label: 'Start browsing', isDark: isDark, onPressed: onStartBrowsing),
                ),
                const SizedBox(height: 10),
                BouncyReveal(
                  animation: anim,
                  start: 0.64,
                  end: 1.00,
                  offsetY: 12,
                  beginScale: 0.96,
                  child: Text(
                    'Tip: open Settings anytime to fine-tune your browser.',
                    textAlign: TextAlign.center,
                    style: TextStyle(fontSize: 12, color: muted),
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  String _themeModeLabel(ThemeMode mode) {
    switch (mode) {
      case ThemeMode.system:
        return 'System default';
      case ThemeMode.light:
        return 'Light mode';
      case ThemeMode.dark:
        return 'Dark mode';
    }
  }

  Widget _summaryRow({
    required String label,
    required String value,
    required Color fg,
    required Color muted,
  }) {
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 16),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          Text(label, style: TextStyle(fontSize: 14, fontWeight: FontWeight.w500, color: fg)),
          Text(value, style: TextStyle(fontSize: 14, fontWeight: FontWeight.w600, color: muted)),
        ],
      ),
    );
  }
}

Widget _primaryButton({
  required String label,
  required bool isDark,
  required VoidCallback? onPressed,
}) {
  return BouncyPress(
    child: SizedBox(
      width: double.infinity,
      height: 52,
      child: FilledButton(
        onPressed: onPressed,
        style: FilledButton.styleFrom(
          backgroundColor: isDark ? Colors.white : const Color(0xFF0F172A),
          foregroundColor: isDark ? const Color(0xFF0C0E14) : Colors.white,
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16)),
        ),
        child: Text(label, style: const TextStyle(fontSize: 15, fontWeight: FontWeight.w700)),
      ),
    ),
  );
}
