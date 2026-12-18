import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:browser/features/browser/models/search_engine.dart';
import 'package:browser/features/onboarding/screens/onboarding_screen.dart';
import 'package:browser/features/onboarding/widgets/theme_choice_step.dart';
import 'package:browser/features/settings/models/appearance_settings_model.dart';
import 'package:browser/features/settings/services/appearance_settings_service.dart';
import 'package:browser/features/settings/services/search_engine_settings_service.dart';

void main() {
  group('SearchEngine defaults', () {
    test('SearchEngineSettingsModel defaults to Google', () {
      const model = SearchEngineSettingsModel();
      expect(model.defaultEngine, SearchEngine.google);
      expect(SearchEngineSettingsModel.fromJson({}).defaultEngine, SearchEngine.google);
    });

    test('SearchEngine.values has Google first', () {
      expect(SearchEngine.values.first, SearchEngine.google);
    });
  });

  group('OnboardingScreen 6-step flow', () {
    setUp(() async {
      await SearchEngineSettingsService.instance.updateSettings(
        (cur) => cur.copyWith(defaultEngine: SearchEngine.google),
      );
      await AppearanceSettingsService.instance.setToolbarPosition(ToolbarPosition.bottom);
      await AppearanceSettingsService.instance.setThemeMode(ThemeMode.system);
    });

    testWidgets('walks through all 6 steps and persists selected preferences', (tester) async {
      tester.view.physicalSize = const Size(1080, 2400);
      tester.view.devicePixelRatio = 2.5;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(const MaterialApp(home: OnboardingScreen()));
      await tester.pumpAndSettle();

      // Step 1: Welcome
      expect(find.bySemanticsLabel('Dab Browser'), findsOneWidget);
      expect(find.text('uBlock Origin built-in'), findsOneWidget);
      expect(find.text('Direct torrent downloads'), findsOneWidget);
      expect(find.text('YouTube downloader built-in'), findsOneWidget);
      expect(find.text('Skip'), findsNothing);

      await tester.tap(find.text('Get started'));
      await tester.pumpAndSettle();

      // Step 2: Ad blocking
      expect(find.text('STEP 2 OF 6'), findsOneWidget);
      expect(find.text('Skip'), findsNothing);
      expect(find.text('Block ads & trackers'), findsOneWidget);
      await tester.ensureVisible(find.text('Not now'));
      await tester.tap(find.text('Not now'));
      await tester.pumpAndSettle();

      // Step 3: Search engine (Google is first & default)
      expect(find.text('STEP 3 OF 6'), findsOneWidget);
      expect(find.text('Choose your default search'), findsOneWidget);
      expect(find.text('Google'), findsOneWidget);
      expect(find.text('DuckDuckGo'), findsOneWidget);

      final googleY = tester.getTopLeft(find.text('Google')).dy;
      final ddgY = tester.getTopLeft(find.text('DuckDuckGo')).dy;
      expect(googleY, lessThan(ddgY));
      expect(SearchEngineSettingsService.instance.settings.defaultEngine, SearchEngine.google);

      // Select DuckDuckGo
      await tester.ensureVisible(find.text('DuckDuckGo'));
      await tester.tap(find.text('DuckDuckGo'));
      await tester.pumpAndSettle();
      expect(SearchEngineSettingsService.instance.settings.defaultEngine, SearchEngine.duckDuckGo);

      await tester.ensureVisible(find.text('Continue'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Continue'));
      await tester.pumpAndSettle();

      // Step 4: Toolbar position
      expect(find.text('STEP 4 OF 6'), findsOneWidget);
      expect(find.text('Where should your bar live?'), findsOneWidget);
      expect(find.text('Bottom (Recommended)'), findsOneWidget);
      await tester.ensureVisible(find.text('Top'));
      await tester.tap(find.text('Top'));
      await tester.pumpAndSettle();
      await tester.ensureVisible(find.text('Continue'));
      await tester.tap(find.text('Continue'));
      await tester.pumpAndSettle();

      // Step 5: Theme selection (three side-by-side cards)
      expect(find.text('STEP 5 OF 6'), findsOneWidget);
      expect(find.text('Choose your look'), findsOneWidget);
      final systemCard = find.byKey(const ValueKey('theme_option_system'));
      final lightCard = find.byKey(const ValueKey('theme_option_light'));
      final darkCard = find.byKey(const ValueKey('theme_option_dark'));
      expect(systemCard, findsOneWidget);
      expect(lightCard, findsOneWidget);
      expect(darkCard, findsOneWidget);
      final systemPos = tester.getCenter(systemCard);
      final lightPos = tester.getCenter(lightCard);
      final darkPos = tester.getCenter(darkCard);
      expect(systemPos.dy, closeTo(lightPos.dy, 1.0));
      expect(lightPos.dy, closeTo(darkPos.dy, 1.0));
      expect(systemPos.dx, lessThan(lightPos.dx));
      expect(lightPos.dx, lessThan(darkPos.dx));
      expect(tester.getSize(systemCard).height, lessThan(110));
      expect(AppearanceSettingsService.instance.themeMode, ThemeMode.system);

      await tester.tap(darkCard);
      await tester.pump();
      expect(find.byKey(const ValueKey('theme_reveal_step')), findsOneWidget);
      await tester.pump(const Duration(milliseconds: 300));
      expect(find.byKey(const ValueKey('theme_reveal_step')), findsOneWidget);
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('theme_reveal_step')), findsNothing);
      expect(AppearanceSettingsService.instance.themeMode, ThemeMode.dark);

      await tester.ensureVisible(find.text('Apply & continue'));
      await tester.tap(find.text('Apply & continue'));
      await tester.pumpAndSettle();

      // Step 6: Finish setup summary
      expect(find.text("You're all set"), findsOneWidget);
      expect(find.text('Not enabled'), findsOneWidget);
      expect(find.text('DuckDuckGo'), findsOneWidget);
      expect(find.text('Top'), findsOneWidget);
      expect(find.text('Theme'), findsOneWidget);
      expect(find.text('Dark mode'), findsOneWidget);
      expect(find.text('Start browsing'), findsOneWidget);
    });

    testWidgets('theme step fits a narrow screen in dark mode and selects a card', (tester) async {
      tester.view.physicalSize = const Size(960, 1920);
      tester.view.devicePixelRatio = 3.0;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);
      ThemeMode selected = ThemeMode.system;

      await tester.pumpWidget(
        MaterialApp(
          theme: ThemeData(brightness: Brightness.dark),
          home: Scaffold(
            body: StatefulBuilder(
              builder: (context, setState) => ThemeChoiceStepView(
                isDark: true,
                selectedMode: selected,
                onSelectMode: (mode, _) => setState(() => selected = mode),
                onContinue: () {},
              ),
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull);

      final lightCard = find.byKey(const ValueKey('theme_option_light'));
      await tester.ensureVisible(lightCard);
      await tester.tap(lightCard);
      await tester.pumpAndSettle();
      expect(selected, ThemeMode.light);
      expect(tester.takeException(), isNull);
    });
  });
}
