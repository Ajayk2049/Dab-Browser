import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:browser/features/browser/models/browser_tab.dart';
import 'package:browser/features/browser/models/search_engine.dart';
import 'package:browser/features/browser/services/history_service.dart';
import 'package:browser/features/browser/services/recent_searches_service.dart';
import 'package:browser/features/browser/services/tab_persistence_service.dart';
import 'package:browser/features/browser/widgets/gecko_browser_controller.dart';
import 'package:browser/features/settings/screens/tabs_settings_screen.dart';
import 'package:browser/features/settings/services/tab_settings_service.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() {
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
        .setMockMethodCallHandler(
      const MethodChannel('plugins.flutter.io/path_provider'),
      (MethodCall call) async => null,
    );
  });

  group('SafeSearch URL parameters', () {
    test('appends engine-specific SafeSearch params', () {
      expect(
        SearchEngine.google.buildSearchUrl('cats', safeSearchMode: 'Strict'),
        contains('safe=active'),
      );
      expect(
        SearchEngine.google.buildSearchUrl('cats', safeSearchMode: 'Off'),
        contains('safe=off'),
      );
      expect(
        SearchEngine.duckDuckGo.buildSearchUrl('cats', safeSearchMode: 'Strict'),
        contains('kp=1'),
      );
      expect(
        SearchEngine.duckDuckGo.buildSearchUrl('cats', safeSearchMode: 'Off'),
        contains('kp=-2'),
      );
      expect(
        SearchEngine.bing.buildSearchUrl('cats', safeSearchMode: 'Strict'),
        contains('adlt=strict'),
      );
      expect(
        SearchEngine.brave.buildSearchUrl('cats', safeSearchMode: 'Strict'),
        contains('safesearch=strict'),
      );
    });
  });

  group('TabPersistenceRecord desktop mode', () {
    test('serializes and restores isDesktopMode', () {
      const rec = TabPersistenceRecord(
        id: 't1',
        url: 'https://example.com',
        title: 'Example',
        lastAccessedAtMs: 123,
        isDesktopMode: true,
      );
      final decoded = TabPersistenceRecord.fromJson(rec.toJson());
      expect(decoded.isDesktopMode, isTrue);

      final legacy = TabPersistenceRecord.fromJson(const {
        'id': 't2',
        'url': 'https://example.org',
        'title': 'Org',
      });
      expect(legacy.isDesktopMode, isFalse);
    });
  });

  group('Home tab title', () {
    test('uses Home / Private Tab instead of Explore & Discover', () {
      final normalHome = BrowserTabSession(
        id: 'n1',
        controller: GeckoBrowserController(),
        url: 'Welcome to Dab Browser',
      );
      final privateHome = BrowserTabSession(
        id: 'p1',
        controller: GeckoBrowserController(),
        url: 'Welcome to Dab Browser',
        isPrivate: true,
      );
      expect(normalHome.info(isActive: true).title, 'Home');
      expect(privateHome.info(isActive: true).title, 'Private Tab');
    });
  });

  group('History clear wipes recent searches', () {
    test('clearHistory() clears RecentSearchesService', () async {
      await RecentSearchesService.instance.recordSearch('test query');
      expect(RecentSearchesService.instance.queries, isNotEmpty);

      await HistoryService.instance.clearHistory();
      expect(RecentSearchesService.instance.queries, isEmpty);
    });
  });

  group('TabsSettingsScreen open in new tab option', () {
    testWidgets('shows and toggles Switch to new tab / Open in background', (tester) async {
      await TabSettingsService.instance.updateSettings(
        (s) => s.copyWith(openInNewTabBehavior: OpenInNewTabBehavior.switchToTab),
      );

      await tester.pumpWidget(const MaterialApp(home: TabsSettingsScreen()));
      await tester.pumpAndSettle();

      expect(find.text('OPEN IN NEW TAB'), findsOneWidget);
      expect(find.text('Switch to new tab'), findsOneWidget);
      expect(find.text('Open in background'), findsOneWidget);

      await tester.tap(find.text('Open in background'));
      await tester.pumpAndSettle();

      expect(
        TabSettingsService.instance.settings.openInNewTabBehavior,
        OpenInNewTabBehavior.openInBackground,
      );

      // Reset to default
      await TabSettingsService.instance.updateSettings(
        (s) => s.copyWith(openInNewTabBehavior: OpenInNewTabBehavior.switchToTab),
      );
    });
  });
}
