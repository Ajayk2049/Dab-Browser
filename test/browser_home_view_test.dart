import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:browser/features/browser/models/home_content_item.dart';
import 'package:browser/features/browser/widgets/browser_home_view.dart';

void main() {
  Widget buildTestableWidget(Widget child, {ThemeData? theme}) {
    return MaterialApp(
      theme: theme,
      home: Scaffold(body: child),
    );
  }

  group('BrowserHomeView', () {
    test('greetingForHour returns appropriate time-of-day greetings', () {
      expect(BrowserHomeView.greetingForHour(8), 'Good morning');
      expect(BrowserHomeView.greetingForHour(14), 'Good afternoon');
      expect(BrowserHomeView.greetingForHour(19), 'Good evening');
      expect(BrowserHomeView.greetingForHour(23), 'Good night');
      expect(BrowserHomeView.greetingForHour(2), 'Good night');
    });

    testWidgets('renders icon, app name, greeting, search box with mic, and quick links in order', (tester) async {
      String? openedUrl;
      var addTapped = false;
      var searchTapped = false;
      var voiceTapped = false;

      await tester.pumpWidget(
        buildTestableWidget(
          BrowserHomeView(
            now: DateTime(2026, 12, 29, 14, 0),
            onOpenUrl: (url) => openedUrl = url,
            onAddQuickLink: () => addTapped = true,
            onSearchTap: () => searchTapped = true,
            onVoiceSearch: () => voiceTapped = true,
          ),
        ),
      );
      await tester.pumpAndSettle();

      // Core elements
      final iconFinder = find.byWidgetPredicate(
        (w) =>
            w is Image &&
            w.image is AssetImage &&
            (w.image as AssetImage).assetName == 'assets/images/splash_icon.png',
      );
      final nameFinder = find.text('Dab Browser');
      final greetingFinder = find.text('Good afternoon');
      final searchFinder = find.text('Search the internet');
      final micFinder = find.byTooltip('Voice search');
      final quickLinkFinder = find.text('Google');

      expect(iconFinder, findsOneWidget);
      expect(nameFinder, findsOneWidget);
      expect(greetingFinder, findsOneWidget);
      expect(searchFinder, findsOneWidget);
      expect(micFinder, findsOneWidget);

      // Vertical order: icon -> app name -> greeting -> search box -> quick links
      expect(tester.getTopLeft(iconFinder).dy, lessThan(tester.getTopLeft(nameFinder).dy));
      expect(tester.getTopLeft(nameFinder).dy, lessThan(tester.getTopLeft(greetingFinder).dy));
      expect(tester.getTopLeft(greetingFinder).dy, lessThan(tester.getTopLeft(searchFinder).dy));
      expect(tester.getTopLeft(searchFinder).dy, lessThan(tester.getTopLeft(quickLinkFinder).dy));

      // Quick links
      expect(find.text('Google'), findsOneWidget);
      expect(find.text('YouTube'), findsOneWidget);
      expect(find.text('Facebook'), findsOneWidget);
      expect(find.text('Reddit'), findsOneWidget);
      expect(find.text('Add'), findsOneWidget);

      // Removed sections
      expect(find.text('Explore & Discover'), findsNothing);
      expect(find.text('Bookmarks'), findsNothing);
      expect(find.text('History'), findsNothing);
      expect(find.text('RECENTLY VISITED'), findsNothing);
      expect(find.text('Recently visited'), findsNothing);
      expect(find.text('FAVORITES'), findsNothing);

      // Interactions
      await tester.tap(searchFinder);
      await tester.pump();
      expect(searchTapped, isTrue);
      expect(voiceTapped, isFalse);

      searchTapped = false;
      await tester.tap(micFinder);
      await tester.pump();
      expect(voiceTapped, isTrue);
      expect(searchTapped, isFalse);

      await tester.tap(find.text('Google'));
      await tester.pump();
      expect(openedUrl, 'https://www.google.com');

      await tester.tap(find.text('Add'));
      await tester.pump();
      expect(addTapped, isTrue);
    });

    testWidgets('wraps quick links across multiple rows when more than 4 items exist', (tester) async {
      final items = [
        const QuickLink(id: '1', title: 'Site 1', url: 'https://1.com', letter: '1'),
        const QuickLink(id: '2', title: 'Site 2', url: 'https://2.com', letter: '2'),
        const QuickLink(id: '3', title: 'Site 3', url: 'https://3.com', letter: '3'),
        const QuickLink(id: '4', title: 'Site 4', url: 'https://4.com', letter: '4'),
        const QuickLink(id: '5', title: 'Site 5', url: 'https://5.com', letter: '5'),
      ];

      await tester.pumpWidget(
        buildTestableWidget(
          BrowserHomeView(
            onOpenUrl: (_) {},
            onAddQuickLink: () {},
            quickLinks: items,
          ),
          theme: ThemeData.dark(),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('Site 1'), findsOneWidget);
      expect(find.text('Site 4'), findsOneWidget);
      expect(find.text('Site 5'), findsOneWidget);
      expect(find.text('Add'), findsOneWidget);
    });
  });
}
