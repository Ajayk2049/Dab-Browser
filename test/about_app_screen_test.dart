import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:browser/features/settings/screens/about_app_screen.dart';

void main() {
  testWidgets('AboutAppScreen renders user-friendly sections without dev clutter', (tester) async {
    await tester.pumpWidget(const MaterialApp(home: AboutAppScreen()));
    await tester.pumpAndSettle();

    expect(find.text('Made By Ajay'), findsOneWidget);
    expect(find.text('Dab Browser'), findsOneWidget);
    expect(find.text('FEATURES'), findsOneWidget);
    expect(find.text('Fast GeckoView Browser'), findsOneWidget);

    // Tapping a row expands its subtitle; tapping it again collapses it.
    const geckoSub =
        'Mozilla engine with smooth tabs, desktop mode, find in page, and background audio/video playback';
    Text subtitleWidget() => tester.widget<Text>(find.text(geckoSub));
    expect(subtitleWidget().maxLines, 1);

    await tester.tap(find.text('Fast GeckoView Browser'));
    await tester.pumpAndSettle();
    expect(subtitleWidget().maxLines, isNull);

    await tester.tap(find.text('Fast GeckoView Browser'));
    await tester.pumpAndSettle();
    expect(subtitleWidget().maxLines, 1);

    // Expand again, then tap elsewhere (section header) to collapse.
    await tester.tap(find.text('Fast GeckoView Browser'));
    await tester.pumpAndSettle();
    expect(subtitleWidget().maxLines, isNull);

    await tester.tap(find.text('FEATURES'));
    await tester.pumpAndSettle();
    expect(subtitleWidget().maxLines, 1);

    await tester.scrollUntilVisible(find.text('PRIVACY & SECURITY'), 300);
    expect(find.text('Ad Blocking (uBlock Origin)'), findsOneWidget);

    await tester.scrollUntilVisible(find.text('PERMISSIONS'), 300);
    expect(find.text('Notifications'), findsOneWidget);

    await tester.scrollUntilVisible(find.text('GOOD TO KNOW'), 300);
    expect(find.text('Android Only'), findsOneWidget);

    await tester.scrollUntilVisible(find.text('CREDITS & LINKS'), 300);
    expect(find.text('Full README Online'), findsOneWidget);
    expect(find.text('GitHub Repository'), findsOneWidget);

    // No developer build / architecture clutter.
    expect(find.textContaining('flutter build'), findsNothing);
    expect(find.textContaining('Gradle'), findsNothing);
    expect(find.textContaining('mermaid'), findsNothing);
  });
}
