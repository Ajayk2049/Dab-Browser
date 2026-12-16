import 'package:browser/features/browser/models/browser_tab.dart';
import 'package:browser/features/browser/widgets/browser_tabs_button.dart';
import 'package:browser/features/browser/widgets/browser_tabs_sheet.dart';
import 'package:browser/features/browser/widgets/tab_favicon.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:phosphoricons_flutter/phosphoricons_flutter.dart';

Widget _host(Widget child) {
  return MaterialApp(
    theme: ThemeData(
      useMaterial3: true,
      colorScheme: ColorScheme.fromSeed(seedColor: const Color(0xFF6750A4)),
    ),
    home: Scaffold(body: child),
  );
}

void main() {
  testWidgets('tab counter shows the open tab count and fires on tap',
      (tester) async {
    var taps = 0;

    await tester.pumpWidget(_host(
      Align(
        alignment: Alignment.topLeft,
        child: BrowserTabsButton(tabCount: 3, onPressed: () => taps++),
      ),
    ));

    expect(find.text('3'), findsOneWidget);

    await tester.tap(find.byType(BrowserTabsButton));
    expect(taps, 1);

    final target = tester.getRect(find.byType(BrowserTabsButton));
    expect(target.size, const Size(44, 44));

    // The visible chip is inset inside the 44dp tap target. A full-height
    // outlined square reads heavier than the omnibox pill and the neighbouring
    // icons, which is why the chip is smaller and centred.
    final chip = tester.getRect(
      find.ancestor(of: find.text('3'), matching: find.byType(Container)).first,
    );
    expect(chip.size, const Size(36, 36));
    expect(chip.center, target.center);
  });

  testWidgets('tabs sheet lists tabs, marks the active one, and reports taps',
      (tester) async {
    String? selected;
    String? closed;
    var created = 0;

    await tester.pumpWidget(_host(
      BrowserTabsSheet(
        normalTabs: const [
          BrowserTabInfo(
            id: 'tab-0',
            title: 'DuckDuckGo',
            url: 'https://duckduckgo.com',
            isActive: false,
          ),
          BrowserTabInfo(
            id: 'tab-1',
            title: '',
            url: 'https://example.com/article',
            isActive: true,
          ),
        ],
        privateTabs: const [],
        onSelect: (id, isPrivate) => selected = id,
        onClose: (id, isPrivate) => closed = id,
        onNewTab: (isPrivate) => created++,
      ),
    ));
    await tester.pumpAndSettle();

    expect(tester.takeException(), isNull);
    expect(find.byTooltip('Tabs'), findsOneWidget);
    expect(find.byTooltip('Private'), findsOneWidget);
    expect(find.byTooltip('Tab options'), findsOneWidget);
    expect(find.text('DuckDuckGo'), findsOneWidget);

    // An untitled tab falls back to its host instead of rendering blank.
    expect(find.text('example.com'), findsOneWidget);
    // Newest tabs are listed first; the first-opened tab is at the bottom.
    expect(
      tester.getTopLeft(find.text('example.com')).dy,
      lessThan(tester.getTopLeft(find.text('DuckDuckGo')).dy),
    );

    await tester.tap(find.text('DuckDuckGo'));
    expect(selected, 'tab-0');

    final duckTile = find.ancestor(
      of: find.text('DuckDuckGo'),
      matching: find.byType(TabItemTile),
    );
    await tester.tap(find.descendant(of: duckTile, matching: find.byIcon(PhosphorIcons.xBold)));
    expect(closed, 'tab-0');

    await tester.tap(find.byTooltip('New Tab'));
    expect(created, 1);
  });

  testWidgets('tabs sheet 3-dots menu confirms and closes all tabs', (tester) async {
    bool? closedAllPrivate;
    await tester.pumpWidget(_host(
      BrowserTabsSheet(
        normalTabs: const [
          BrowserTabInfo(id: 'tab-0', title: 'One', url: 'https://one.com', isActive: false),
          BrowserTabInfo(id: 'tab-1', title: 'Two', url: 'https://two.com', isActive: true),
        ],
        privateTabs: const [],
        onSelect: _noopSelect,
        onClose: _noopClose,
        onNewTab: _noopNew,
        onCloseAll: (isPriv) => closedAllPrivate = isPriv,
      ),
    ));
    await tester.pumpAndSettle();

    await tester.tap(find.byTooltip('Tab options'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Close all tabs'));
    await tester.pumpAndSettle();

    expect(find.text('Close all tabs?'), findsOneWidget);
    await tester.tap(find.text('Close all'));
    await tester.pumpAndSettle();

    expect(closedAllPrivate, isFalse);
  });

  testWidgets('tabs sheet keeps the same height for tabs and empty private state',
      (tester) async {
    await tester.pumpWidget(_host(
      const BrowserTabsSheet(
        normalTabs: [
          BrowserTabInfo(
            id: 'tab-0',
            title: 'DuckDuckGo',
            url: 'https://duckduckgo.com',
            isActive: true,
          ),
        ],
        privateTabs: [],
        onSelect: _noopSelect,
        onClose: _noopClose,
        onNewTab: _noopNew,
      ),
    ));
    await tester.pumpAndSettle();

    final normalHeight = tester.getSize(find.byType(BrowserTabsSheet)).height;

    await tester.tap(find.byTooltip('Private'));
    await tester.pumpAndSettle();

    expect(find.text('Private Browsing'), findsOneWidget);
    final privateHeight = tester.getSize(find.byType(BrowserTabsSheet)).height;
    expect(privateHeight, normalHeight);
  });
}

void _noopSelect(String id, bool isPrivate) {}
void _noopClose(String id, bool isPrivate) {}
void _noopNew(bool isPrivate) {}
