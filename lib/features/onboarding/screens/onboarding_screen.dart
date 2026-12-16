import 'dart:async';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:go_router/go_router.dart';
import '../../browser/models/search_engine.dart';
import '../../settings/models/appearance_settings_model.dart';
import '../../settings/services/appearance_settings_service.dart';
import '../../settings/services/search_engine_settings_service.dart';
import '../../settings/services/web_extension_service.dart';
import '../services/onboarding_service.dart';
import '../widgets/onboarding_steps.dart';
import '../widgets/toolbar_position_step.dart';

/// 4-step first-run onboarding flow matching Browser_UI_mockup.fig.
/// Handles uBlock Origin ad-blocking opt-in and default search engine selection.
class OnboardingScreen extends StatefulWidget {
  const OnboardingScreen({super.key});

  @override
  State<OnboardingScreen> createState() => _OnboardingScreenState();
}

class _OnboardingScreenState extends State<OnboardingScreen> {
  int _currentPage = 0;
  bool _isInstallingUBlock = false;
  bool _adBlockingEnabled = false;
  SearchEngine _selectedEngine = SearchEngine.google;
  ToolbarPosition _selectedToolbarPosition = ToolbarPosition.bottom;

  static const String _ublockAmoUrl =
      'https://addons.mozilla.org/firefox/downloads/latest/ublock-origin/latest.xpi';

  @override
  void initState() {
    super.initState();
    final current = SearchEngineSettingsService.instance.settings.defaultEngine;
    _selectedEngine = current == SearchEngine.custom ? SearchEngine.google : current;
    _selectedToolbarPosition = AppearanceSettingsService.instance.toolbarPosition;
  }

  void _nextPage() {
    if (_currentPage < 4) {
      setState(() => _currentPage++);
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

  Future<void> _handleFinishOnboarding() async {
    await SearchEngineSettingsService.instance.updateSettings(
      (cur) => cur.copyWith(defaultEngine: _selectedEngine),
    );
    await AppearanceSettingsService.instance.setToolbarPosition(_selectedToolbarPosition);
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
        ),
      1 => AdBlockingStepView(
          key: const ValueKey('onboarding_step_1'),
          isDark: isDark,
          isInstalling: _isInstallingUBlock,
          onEnable: _handleEnableAdBlocking,
          onNotNow: _handleSkipAdBlocking,
        ),
      2 => SearchEngineStepView(
          key: const ValueKey('onboarding_step_2'),
          isDark: isDark,
          selectedEngine: _selectedEngine,
          onSelectEngine: _handleSelectEngine,
          onContinue: _handleSearchContinue,
        ),
      3 => ToolbarPositionStepView(
          key: const ValueKey('onboarding_step_3'),
          isDark: isDark,
          selectedPosition: _selectedToolbarPosition,
          onSelectPosition: _handleSelectToolbarPosition,
          onContinue: _nextPage,
        ),
      _ => FinishSetupStepView(
          key: const ValueKey('onboarding_step_4'),
          isDark: isDark,
          adBlockingEnabled: _adBlockingEnabled,
          selectedEngine: _selectedEngine,
          toolbarPosition: _selectedToolbarPosition,
          onStartBrowsing: _handleFinishOnboarding,
        ),
    };

    return AnnotatedRegion<SystemUiOverlayStyle>(
      value: SystemUiOverlayStyle(
        statusBarColor: Colors.transparent,
        statusBarIconBrightness: isDark ? Brightness.light : Brightness.dark,
        statusBarBrightness: isDark ? Brightness.dark : Brightness.light,
        systemNavigationBarColor: bg,
        systemNavigationBarIconBrightness: isDark ? Brightness.light : Brightness.dark,
        systemNavigationBarDividerColor: Colors.transparent,
        systemNavigationBarContrastEnforced: false,
      ),
      child: Scaffold(
        backgroundColor: bg,
        body: SafeArea(
        child: AnimatedSwitcher(
          duration: const Duration(milliseconds: 360),
          switchInCurve: Curves.easeOutCubic,
          switchOutCurve: Curves.easeInCubic,
          transitionBuilder: (child, animation) {
            final isIncoming = child.key == ValueKey('onboarding_step_$_currentPage');
            final offset = isIncoming
                ? Tween<Offset>(begin: const Offset(0.08, 0), end: Offset.zero)
                : Tween<Offset>(begin: const Offset(-0.06, 0), end: Offset.zero);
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
    );
  }
}
