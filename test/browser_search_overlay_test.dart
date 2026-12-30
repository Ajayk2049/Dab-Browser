import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:browser/features/browser/models/search_engine.dart';
import 'package:browser/features/browser/services/recent_searches_service.dart';
import 'package:browser/features/browser/widgets/browser_search_overlay.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  setUpAll(() {
    TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger
        .setMockMethodCallHandler(
      const MethodChannel('plugins.flutter.io/path_provider'),
      (MethodCall call) async => null,
    );
  });

  tearDown(() async {
    await RecentSearchesService.instance.clearAll();
  });

  group('RecentSearchesService', () {
    test('caps saved searches at 7 and moves duplicates to the top', () async {
      final service = RecentSearchesService.instance;
      for (var i = 1; i <= 10; i++) {
        await service.recordSearch('query $i');
      }

      expect(service.queries.length, 7);
      expect(service.queries.first, 'query 10');
      expect(service.queries.last, 'query 4');

      // Re-recording an existing query moves it to index 0 without duplicating.
      await service.recordSearch('QUERY 6');
      expect(service.queries.length, 7);
      expect(service.queries.first, 'QUERY 6');
      expect(service.queries.where((q) => q.toLowerCase() == 'query 6').length, 1);
    });
  });

  group('BrowserSearchOverlay', () {
    testWidgets('shows engine dropdown, max 7 history rows, insert arrow, and submits', (tester) async {
      final service = RecentSearchesService.instance;
      for (var i = 1; i <= 9; i++) {
        await service.recordSearch('search $i');
      }

      String? submittedResult;

      await tester.pumpWidget(
        MaterialApp(
          home: Builder(
            builder: (context) => Scaffold(
              body: ElevatedButton(
                onPressed: () async {
                  submittedResult = await BrowserSearchOverlay.show(
                    context,
                    isHome: true,
                    isPrivate: true, // keep test offline without HTTP requests
                    initialEngine: SearchEngine.duckDuckGo,
                    initialTopOffset: 120,
                    onVoiceSearch: () async => 'spoken weather',
                  );
                },
                child: const Text('Open'),
              ),
            ),
          ),
        ),
      );

      await tester.tap(find.text('Open'));
      await tester.pumpAndSettle();

      // Hint reflects initial engine and input has no mismatched fill rectangle
      expect(find.text('Search DuckDuckGo or type URL'), findsOneWidget);
      final initialField = tester.widget<TextField>(find.byType(TextField));
      expect(initialField.decoration?.filled, isFalse);
      expect(initialField.decoration?.fillColor, Colors.transparent);

      // History header & max 7 rows (queries 9 down to 3)
      expect(find.text('History'), findsOneWidget);
      expect(find.text('search 9'), findsOneWidget);
      expect(find.text('search 3'), findsOneWidget);
      expect(find.text('search 2'), findsNothing);
      expect(find.text('search 1'), findsNothing);

      // Switch search engine via dropdown
      await tester.tap(find.byTooltip('Change search engine'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Google'));
      await tester.pumpAndSettle();
      expect(find.text('Search Google or type URL'), findsOneWidget);

      // Insert arrow fills input without submitting
      await tester.tap(find.byTooltip('Insert into search box').first);
      await tester.pumpAndSettle();
      final field = tester.widget<TextField>(find.byType(TextField));
      expect(field.controller?.text, 'search 9');
      expect(submittedResult, isNull);

      // Wait for voice search Future to complete and route to pop.
      await tester.tap(find.byTooltip('Voice search'));
      await tester.pumpAndSettle();
      expect(submittedResult, 'spoken weather');

      // Re-run inside test body so no pending timers leak.
      await tester.pumpWidget(const SizedBox.shrink());
    });
  });
}
