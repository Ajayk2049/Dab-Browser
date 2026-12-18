import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:browser/features/browser/widgets/browser_unified_bar.dart';

void main() {
  group('BrowserUnifiedBar', () {
    testWidgets('renders URL pill, New tab, tab count, and Menu and triggers callbacks', (tester) async {
      final controller = TextEditingController(text: 'example.com');
      final focusNode = FocusNode();
      addTearDown(controller.dispose);
      addTearDown(focusNode.dispose);

      var newTabTapped = false;
      var tabsTapped = false;
      var menuTapped = false;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Align(
              alignment: Alignment.bottomCenter,
              child: BrowserUnifiedBar(
                controller: controller,
                focusNode: focusNode,
                onSubmitted: (_) {},
                onReload: () {},
                isHome: false,
                onNewTab: () => newTabTapped = true,
                tabCount: 4,
                onOpenTabs: () => tabsTapped = true,
                onMenu: () => menuTapped = true,
              ),
            ),
          ),
        ),
      );

      expect(find.byTooltip('Home'), findsNothing);
      expect(find.byTooltip('New tab'), findsOneWidget);
      expect(find.text('4'), findsOneWidget);
      expect(find.byTooltip('4 tabs'), findsOneWidget);

      await tester.tap(find.byTooltip('New tab'));
      await tester.tap(find.byTooltip('4 tabs'));
      await tester.tap(find.byTooltip('Menu'));
      await tester.pumpAndSettle();

      expect(newTabTapped, isTrue);
      expect(tabsTapped, isTrue);
      expect(menuTapped, isTrue);
    });

    testWidgets('hides New tab button when on Home', (tester) async {
      final controller = TextEditingController();
      final focusNode = FocusNode();
      addTearDown(controller.dispose);
      addTearDown(focusNode.dispose);

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Align(
              alignment: Alignment.bottomCenter,
              child: BrowserUnifiedBar(
                controller: controller,
                focusNode: focusNode,
                onSubmitted: (_) {},
                onReload: () {},
                isHome: true,
                onNewTab: () {},
                tabCount: 1,
                onOpenTabs: () {},
                onMenu: () {},
              ),
            ),
          ),
        ),
      );

      expect(find.byTooltip('New tab'), findsNothing);
    });

    testWidgets('horizontal swipe on unfocused URL bar triggers tab switch', (tester) async {
      final controller = TextEditingController(text: 'example.com');
      final focusNode = FocusNode();
      addTearDown(controller.dispose);
      addTearDown(focusNode.dispose);

      int? swipeDelta;

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            body: Align(
              alignment: Alignment.bottomCenter,
              child: BrowserUnifiedBar(
                controller: controller,
                focusNode: focusNode,
                onSubmitted: (_) {},
                onReload: () {},
                onNewTab: () {},
                tabCount: 3,
                onOpenTabs: () {},
                onMenu: () {},
                onSwipeTab: (delta) => swipeDelta = delta,
              ),
            ),
          ),
        ),
      );

      await tester.drag(find.text('example.com'), const Offset(-120, 0));
      await tester.pumpAndSettle();
      expect(swipeDelta, 1);

      await tester.drag(find.text('example.com'), const Offset(120, 0));
      await tester.pumpAndSettle();
      expect(swipeDelta, -1);
    });
  });
}
