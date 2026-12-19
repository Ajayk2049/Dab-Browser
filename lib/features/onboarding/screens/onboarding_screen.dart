import 'dart:async';
import 'dart:math' as math;
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:go_router/go_router.dart';
import '../../browser/models/search_engine.dart';
import '../../settings/models/appearance_settings_model.dart';
import '../../settings/services/appearance_settings_service.dart';
import '../../settings/services/search_engine_settings_service.dart';
import '../../settings/services/web_extension_service.dart';
import '../../settings/widgets/backup_restore_sheets.dart';
import '../services/onboarding_service.dart';
import '../widgets/onboarding_steps.dart';
import '../widgets/theme_choice_step.dart';
import '../widgets/toolbar_position_step.dart';

/// 6-step first-run onboarding flow matching Browser_UI_mockup.fig.
/// Handles uBlock Origin opt-in, search engine, toolbar position and theme.
class OnboardingScreen extends StatefulWidget {
  const OnboardingScreen({super.key});

  @override
  State<OnboardingScreen> createState() => _OnboardingScreenState();
}

class _OnboardingScreenState extends State<OnboardingScreen>
    with SingleTickerProviderStateMixin {
  int _currentPage = 0;
  bool _navigatingBack = false;
  bool _isInstallingUBlock = false;
  bool _adBlockingEnabled = false;
  SearchEngine _selectedEngine = SearchEngine.google;
  ToolbarPosition _selectedToolbarPosition = ToolbarPosition.bottom;
  ThemeMode _selectedThemeMode = ThemeMode.system;

  late final AnimationController _themeRevealController;
  ThemeMode? _revealMode;
  bool _revealTargetDark = false;
  Offset _revealOrigin = Offset.zero;
  double _revealMaxRadius = 0;
  bool _revealCommitted = false;

  // The circle finishes expanding at this point; the remaining 32% of the
  // controller holds the full-screen overlay while MaterialApp's AnimatedTheme
  // catches up underneath, so removing the overlay is seamless.
  static const double _revealPhase = 0.68;

  static const String _ublockAmoUrl =
      'https://addons.mozilla.org/firefox/downloads/latest/ublock-origin/latest.xpi';

  @override
  void initState() {
    super.initState();
    final current = SearchEngineSettingsService.instance.settings.defaultEngine;
    _selectedEngine = current == SearchEngine.custom ? SearchEngine.google : current;
    _selectedToolbarPosition = AppearanceSettingsService.instance.toolbarPosition;
    _selectedThemeMode = AppearanceSettingsService.instance.themeMode;
    _themeRevealController = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 820),
    )
      ..addListener(_handleThemeRevealTick)
      ..addStatusListener(_handleThemeRevealStatus);
  }

  @override
  void dispose() {
    _themeRevealController.dispose();
    super.dispose();
  }

  void _nextPage() {
    if (_currentPage < 5) {
      setState(() {
        _navigatingBack = false;
        _currentPage++;
      });
    }
  }

  void _previousPage() {
    if (_currentPage > 0) {
      setState(() {
        _navigatingBack = true;
        _currentPage--;
      });
    }
  }

  Future<void> _handleRestoreFromBackup() async {
    final result = await BackupRestoreFlow.pickAndRestore(
      context,
      isOnboarding: true,
    );
    if (result == null || !mounted) return;
    final current = SearchEngineSettingsService.instance.settings.defaultEngine;
    setState(() {
      _selectedEngine = current == SearchEngine.custom ? SearchEngine.google : current;
      _selectedToolbarPosition = AppearanceSettingsService.instance.toolbarPosition;
      _selectedThemeMode = AppearanceSettingsService.instance.themeMode;
    });
    await OnboardingService.instance.completeOnboarding();
    if (mounted) {
      context.go('/');
    }
  }

  Future<void> _handleEnableAdBlocking() async {
    setState(() {
      _isInstallingUBlock = true;
      _adBlockingEnabled = true;
    });
    unawaited(
      WebExtensionService.instance.install(_ublockAmoUrl).then((_) {
        debugPrint('Onboarding: uBlock Origin background installation completed');
      }).catchError((Object e) {
        debugPrint('Onboarding: uBlock Origin background installation error: $e');
      }),
    );

    if (mounted) {
      setState(() => _isInstallingUBlock = false);
      _nextPage();
    }
  }

  void _handleSkipAdBlocking() {
    setState(() => _adBlockingEnabled = false);
    _nextPage();
  }

  Future<void> _handleSelectEngine(SearchEngine engine) async {
    setState(() => _selectedEngine = engine);
    await SearchEngineSettingsService.instance.updateSettings(
      (cur) => cur.copyWith(defaultEngine: engine),
    );
  }

  void _handleSearchContinue() {
    unawaited(
      SearchEngineSettingsService.instance.updateSettings(
        (cur) => cur.copyWith(defaultEngine: _selectedEngine),
      ),
    );
    _nextPage();
  }

  Future<void> _handleSelectToolbarPosition(ToolbarPosition position) async {
    setState(() => _selectedToolbarPosition = position);
    await AppearanceSettingsService.instance.setToolbarPosition(position);
  }

  bool _resolveThemeDark(ThemeMode mode) {
    switch (mode) {
      case ThemeMode.dark:
        return true;
      case ThemeMode.light:
        return false;
      case ThemeMode.system:
        return MediaQuery.platformBrightnessOf(context) == Brightness.dark;
    }
  }

  void _handleThemeRevealTick() {
    if (_revealCommitted || _revealMode == null) return;
    if (_themeRevealController.value >= _revealPhase) {
      _commitThemeReveal();
    }
  }

  void _handleThemeRevealStatus(AnimationStatus status) {
    if (status != AnimationStatus.completed || _revealMode == null) return;
    setState(() {
      _revealMode = null;
      _revealCommitted = false;
    });
  }

  void _commitThemeReveal() {
    _revealCommitted = true;
    final mode = _revealMode;
    if (mode == null) return;
    setState(() => _selectedThemeMode = mode);
    unawaited(AppearanceSettingsService.instance.setThemeMode(mode));
  }

  void _handleSelectThemeMode(ThemeMode mode, Offset origin) {
    if (_revealMode != null || mode == _selectedThemeMode) return;
    if (MediaQuery.disableAnimationsOf(context)) {
      setState(() => _selectedThemeMode = mode);
      unawaited(AppearanceSettingsService.instance.setThemeMode(mode));
      return;
    }

    final size = MediaQuery.sizeOf(context);
    final dx = math.max(origin.dx, size.width - origin.dx);
    final dy = math.max(origin.dy, size.height - origin.dy);
    setState(() {
      _revealMode = mode;
      _revealTargetDark = _resolveThemeDark(mode);
      _revealOrigin = origin;
      _revealMaxRadius = math.sqrt(dx * dx + dy * dy) + 12;
      _revealCommitted = false;
    });
    _themeRevealController.forward(from: 0.0);
  }

  Future<void> _handleFinishOnboarding() async {
    await SearchEngineSettingsService.instance.updateSettings(
      (cur) => cur.copyWith(defaultEngine: _selectedEngine),
    );
    await AppearanceSettingsService.instance.setToolbarPosition(_selectedToolbarPosition);
    await AppearanceSettingsService.instance.setThemeMode(_selectedThemeMode);
    await OnboardingService.instance.completeOnboarding();
    if (mounted) {
      context.go('/');
    }
  }

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final bg = isDark ? const Color(0xFF0C0E14) : const Color(0xFFF8FAFC);

    final Widget step = switch (_currentPage) {
      0 => WelcomeStepView(
          key: const ValueKey('onboarding_step_0'),
          isDark: isDark,
          onGetStarted: _nextPage,
          onRestoreBackup: _handleRestoreFromBackup,
        ),
      1 => AdBlockingStepView(
          key: const ValueKey('onboarding_step_1'),
          isDark: isDark,
          isInstalling: _isInstallingUBlock,
          onEnable: _handleEnableAdBlocking,
          onNotNow: _handleSkipAdBlocking,
          onBack: _previousPage,
        ),
      2 => SearchEngineStepView(
          key: const ValueKey('onboarding_step_2'),
          isDark: isDark,
          selectedEngine: _selectedEngine,
          onSelectEngine: _handleSelectEngine,
          onContinue: _handleSearchContinue,
          onBack: _previousPage,
        ),
      3 => ToolbarPositionStepView(
          key: const ValueKey('onboarding_step_3'),
          isDark: isDark,
          selectedPosition: _selectedToolbarPosition,
          onSelectPosition: _handleSelectToolbarPosition,
          onContinue: _nextPage,
          onBack: _previousPage,
        ),
      4 => _buildThemeStep(
          key: const ValueKey('onboarding_step_4'),
          isDark: isDark,
          selectedMode: _selectedThemeMode,
          interactive: true,
        ),
      _ => FinishSetupStepView(
          key: const ValueKey('onboarding_step_5'),
          isDark: isDark,
          adBlockingEnabled: _adBlockingEnabled,
          selectedEngine: _selectedEngine,
          toolbarPosition: _selectedToolbarPosition,
          themeMode: _selectedThemeMode,
          onStartBrowsing: _handleFinishOnboarding,
          onBack: _previousPage,
        ),
    };

    final revealMode = _revealMode;

    return PopScope(
      canPop: _currentPage == 0,
      onPopInvokedWithResult: (didPop, _) {
        if (!didPop && _currentPage > 0) {
          _previousPage();
        }
      },
      child: AnnotatedRegion<SystemUiOverlayStyle>(
      value: SystemUiOverlayStyle(
        statusBarColor: Colors.transparent,
        statusBarIconBrightness: isDark ? Brightness.light : Brightness.dark,
        statusBarBrightness: isDark ? Brightness.dark : Brightness.light,
        systemNavigationBarColor: bg,
        systemNavigationBarIconBrightness: isDark ? Brightness.light : Brightness.dark,
        systemNavigationBarDividerColor: Colors.transparent,
        systemNavigationBarContrastEnforced: false,
      ),
      child: Stack(
        children: [
          Scaffold(
            backgroundColor: bg,
            body: SafeArea(
              child: AnimatedSwitcher(
                duration: const Duration(milliseconds: 360),
                switchInCurve: Curves.easeOutCubic,
                switchOutCurve: Curves.easeInCubic,
                transitionBuilder: (child, animation) {
                  final isIncoming = child.key == ValueKey('onboarding_step_$_currentPage');
                  final dir = _navigatingBack ? -1.0 : 1.0;
                  final offset = isIncoming
                      ? Tween<Offset>(begin: Offset(0.08 * dir, 0), end: Offset.zero)
                      : Tween<Offset>(begin: Offset(-0.06 * dir, 0), end: Offset.zero);
                  return FadeTransition(
                    opacity: animation,
                    child: SlideTransition(
                      position: offset.animate(animation),
                      child: child,
                    ),
                  );
                },
                child: step,
              ),
            ),
          ),
          if (revealMode != null) Positioned.fill(child: _buildThemeRevealOverlay(revealMode)),
        ],
      ),
      ),
    );
  }

  Widget _buildThemeStep({
    Key? key,
    required bool isDark,
    required ThemeMode selectedMode,
    required bool interactive,
  }) {
    return ThemeChoiceStepView(
      key: key,
      isDark: isDark,
      selectedMode: selectedMode,
      animateIntro: interactive,
      onSelectMode: interactive ? _handleSelectThemeMode : (_, _) {},
      onContinue: interactive ? _nextPage : () {},
      onBack: interactive ? _previousPage : null,
    );
  }

  Widget _buildThemeRevealOverlay(ThemeMode mode) {
    final targetDark = _revealTargetDark;
    final targetBg = targetDark ? const Color(0xFF0C0E14) : const Color(0xFFF8FAFC);

    return AbsorbPointer(
      child: AnimatedBuilder(
        animation: _themeRevealController,
        builder: (context, child) {
          final raw = (_themeRevealController.value / _revealPhase).clamp(0.0, 1.0);
          final eased = Curves.easeInOutCubic.transform(raw);
          return ClipPath(
            clipper: _CircularRevealClipper(
              center: _revealOrigin,
              radius: _revealMaxRadius * eased,
            ),
            clipBehavior: Clip.antiAlias,
            child: child,
          );
        },
        child: Material(
          color: targetBg,
          child: SafeArea(
            child: _buildThemeStep(
              key: const ValueKey('theme_reveal_step'),
              isDark: targetDark,
              selectedMode: mode,
              interactive: false,
            ),
          ),
        ),
      ),
    );
  }
}

class _CircularRevealClipper extends CustomClipper<Path> {
  final Offset center;
  final double radius;

  const _CircularRevealClipper({required this.center, required this.radius});

  @override
  Path getClip(Size size) {
    if (radius <= 0) return Path();
    return Path()..addOval(Rect.fromCircle(center: center, radius: radius));
  }

  @override
  bool shouldReclip(covariant _CircularRevealClipper oldClipper) {
    return oldClipper.center != center || oldClipper.radius != radius;
  }
}
