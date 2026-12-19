import 'dart:convert';
import 'dart:typed_data';
import 'package:browser/features/browser/models/history_item.dart';
import 'package:browser/features/browser/models/home_content_item.dart';
import 'package:browser/features/browser/services/bookmarks_service.dart';
import 'package:browser/features/browser/services/history_service.dart';
import 'package:browser/features/browser/services/quick_links_service.dart';
import 'package:browser/features/browser/services/site_permissions_service.dart';
import 'package:browser/features/onboarding/screens/onboarding_screen.dart';
import 'package:browser/features/settings/models/backup_models.dart';
import 'package:browser/features/settings/screens/backup_restore_screen.dart';
import 'package:browser/features/settings/services/backup_service.dart';
import 'package:browser/features/settings/widgets/settings_app_bar.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

/// Deterministic pure-Dart test checksum (avoids native MethodChannel).
Future<String> _fakeSha256(Uint8List bytes) async {
  var h = 2166136261;
  for (final b in bytes) {
    h ^= b;
    h = (h * 16777619) & 0xFFFFFFFF;
  }
  return h.toRadixString(16).padLeft(8, '0');
}

/// Deterministic XOR cipher stub for testing the encryption envelope & password flow.
Future<BackupEncryptionEnvelope> _fakeEncrypt(Uint8List plaintext, String password) async {
  final key = utf8.encode(password);
  final out = Uint8List.fromList([
    for (var i = 0; i < plaintext.length; i++) plaintext[i] ^ key[i % key.length],
  ]);
  return BackupEncryptionEnvelope(
    alg: 'TEST-XOR',
    iterations: 1000,
    salt: base64Encode(utf8.encode('testsalt12345678')),
    iv: base64Encode(utf8.encode('testiv123456')),
    ciphertext: out,
  );
}

Future<Uint8List> _fakeDecrypt(
  Uint8List ciphertext,
  String password,
  BackupManifest manifest,
) async {
  final key = utf8.encode(password);
  return Uint8List.fromList([
    for (var i = 0; i < ciphertext.length; i++) ciphertext[i] ^ key[i % key.length],
  ]);
}

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  group('BackupService .dabbackup format', () {
    test('suggestedFileName uses .dabbackup extension', () {
      final name = BackupService.suggestedFileName(DateTime(2026, 12, 19));
      expect(name, 'dab-browser-backup-2026-12-19.dabbackup');
    });

    test('round-trips unencrypted backup and verifies manifest counts', () async {
      final data = {
        'bookmarks': {
          'folders': [{'id': 'f1', 'title': 'Work'}],
          'bookmarks': [
            {'id': 'b1', 'title': 'Example', 'url': 'https://example.com', 'folderId': 'f1'},
          ],
        },
        'downloads': [
          {'id': 'd1', 'url': 'https://example.com/file.zip', 'status': 'COMPLETED'},
        ],
      };

      final bytes = await BackupService.instance.encodeBackup(
        data: data,
        counts: {'bookmarks': 1, 'bookmarkFolders': 1, 'downloads': 1},
        sections: const [BackupSection.bookmarks, BackupSection.downloads],
        appVersion: '2.4.0+13',
        createdAt: DateTime.utc(2026, 12, 19, 6, 0),
        sha256Fn: _fakeSha256,
      );

      final handle = BackupService.instance.inspectBackupBytes(
        bytes,
        fileName: 'test.dabbackup',
      );
      expect(handle.manifest.encrypted, isFalse);
      expect(handle.manifest.schemaVersion, BackupService.currentSchemaVersion);
      expect(handle.manifest.appVersion, '2.4.0+13');
      expect(handle.manifest.sections, [BackupSection.bookmarks, BackupSection.downloads]);
      expect(handle.manifest.counts['bookmarks'], 1);
      expect(handle.manifest.counts['downloads'], 1);

      final decoded = await BackupService.instance.decodeBackup(
        handle,
        sha256Fn: _fakeSha256,
      );
      expect(decoded['bookmarks']['bookmarks'][0]['url'], 'https://example.com');
      expect(decoded['downloads'][0]['url'], 'https://example.com/file.zip');
    });

    test('encrypted backup exposes metadata before unlock and rejects wrong password', () async {
      final bytes = await BackupService.instance.encodeBackup(
        data: {'quickLinks': [{'id': 'q1', 'title': 'GitHub', 'url': 'https://github.com', 'letter': 'G'}]},
        counts: {'quickLinks': 1},
        sections: const [BackupSection.quickLinks],
        appVersion: '2.4.0+13',
        password: 'correct-horse-battery',
        sha256Fn: _fakeSha256,
        encryptFn: _fakeEncrypt,
      );

      final handle = BackupService.instance.inspectBackupBytes(bytes);
      expect(handle.manifest.encrypted, isTrue);
      expect(handle.manifest.sections, [BackupSection.quickLinks]);
      expect(handle.manifest.kdfAlg, 'TEST-XOR');

      // Wrong password fails cleanly.
      await expectLater(
        () => BackupService.instance.decodeBackup(
          handle,
          password: 'wrong-password',
          sha256Fn: _fakeSha256,
          decryptFn: _fakeDecrypt,
        ),
        throwsA(isA<BackupException>()),
      );

      // Right password succeeds.
      final decoded = await BackupService.instance.decodeBackup(
        handle,
        password: 'correct-horse-battery',
        sha256Fn: _fakeSha256,
        decryptFn: _fakeDecrypt,
      );
      expect(decoded['quickLinks'][0]['title'], 'GitHub');
    });

    test('rejects invalid magic bytes and future schema versions', () {
      expect(
        () => BackupService.instance.inspectBackupBytes(Uint8List.fromList(utf8.encode('not a backup'))),
        throwsA(isA<BackupException>().having((e) => e.code, 'code', BackupErrorCode.invalidFormat)),
      );

      final header = utf8.encode(jsonEncode({
        'schemaVersion': BackupService.currentSchemaVersion + 10,
        'appVersion': '9.0.0',
        'createdAt': '2030-01-01T00:00:00Z',
        'encrypted': false,
        'sections': ['bookmarks'],
        'counts': {'bookmarks': 1},
      }));
      final builder = BytesBuilder()
        ..add([0x44, 0x41, 0x42, 0x42, 0x41, 0x4B, 0x01])
        ..add((ByteData(4)..setUint32(0, header.length, Endian.big)).buffer.asUint8List())
        ..add(header);
      expect(
        () => BackupService.instance.inspectBackupBytes(builder.toBytes()),
        throwsA(isA<BackupException>().having((e) => e.code, 'code', BackupErrorCode.unsupportedVersion)),
      );
    });
  });

  group('Service importBackup merge & replace', () {
    test('BookmarksService merges by normalized URL and replaces cleanly', () async {
      BookmarksService.instance.setBookmarksForTesting([
        const BookmarkItem(id: 'b1', title: 'Existing', url: 'https://example.com', subtitle: 'example.com'),
      ]);

      final added = await BookmarksService.instance.importBackup(
        folders: const [BookmarkFolder(id: 'f1', title: 'Dev')],
        bookmarks: const [
          BookmarkItem(id: 'b2', title: 'Dup', url: 'https://example.com/', subtitle: 'example.com'),
          BookmarkItem(id: 'b3', title: 'Dart', url: 'https://dart.dev', subtitle: 'dart.dev', folderId: 'f1'),
        ],
        replace: false,
      );
      expect(added, 1);
      expect(BookmarksService.instance.count, 2);

      await BookmarksService.instance.importBackup(
        folders: const [],
        bookmarks: const [
          BookmarkItem(id: 'b4', title: 'Only', url: 'https://flutter.dev', subtitle: 'flutter.dev'),
        ],
        replace: true,
      );
      expect(BookmarksService.instance.count, 1);
      expect(BookmarksService.instance.bookmarks.first.url, 'https://flutter.dev');
    });

    test('HistoryService deduplicates keeping latest timestamp', () async {
      await HistoryService.instance.clearAll();
      final older = DateTime.utc(2026, 1, 1);
      final newer = DateTime.utc(2026, 12, 1);

      await HistoryService.instance.importBackup(
        items: [
          HistoryItem(id: 'h1', title: 'Old', url: 'https://example.com', timestamp: older),
          HistoryItem(id: 'h2', title: 'New', url: 'https://example.com/', timestamp: newer),
        ],
        replace: true,
      );
      expect(HistoryService.instance.count, 1);
      expect(HistoryService.instance.items.first.title, 'New');
      expect(HistoryService.instance.items.first.timestamp, newer);
    });

    test('QuickLinksService and SitePermissionsService merge/replace cleanly', () async {
      QuickLinksService.instance.setQuickLinksForTesting(const [
        QuickLink(id: 'q1', title: 'One', url: 'https://one.com', letter: 'O'),
      ]);
      await QuickLinksService.instance.importBackup(
        items: const [
          QuickLink(id: 'q2', title: 'Two', url: 'https://two.com', letter: 'T'),
        ],
        replace: false,
      );
      expect(QuickLinksService.instance.count, 2);

      SitePermissionsService.instance.setPermissionsForTesting({
        'example.com': {'camera': true},
      });
      await SitePermissionsService.instance.importBackup(
        permissions: {
          'example.com': {'mic': true},
          'meet.example.com': {'camera': true},
        },
        replace: false,
      );
      expect(SitePermissionsService.instance.isAllowed('example.com', 'camera'), isTrue);
      expect(SitePermissionsService.instance.isAllowed('example.com', 'mic'), isTrue);
      expect(SitePermissionsService.instance.isAllowed('meet.example.com', 'camera'), isTrue);
    });
  });

  group('UI smoke tests', () {
    testWidgets('BackupRestoreScreen renders selectable categories and encryption toggle', (tester) async {
      tester.view.physicalSize = const Size(1080, 2400);
      tester.view.devicePixelRatio = 2.5;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(const MaterialApp(home: BackupRestoreScreen()));
      await tester.pumpAndSettle();

      expect(find.text('Backup & restore'), findsOneWidget);
      expect(find.text('Bookmarks & folders'), findsOneWidget);
      expect(find.text('Download history'), findsOneWidget);
      expect(find.text('Browsing history'), findsOneWidget);
      await tester.scrollUntilVisible(find.text('Export .dabbackup'), 200);
      expect(find.text('Encrypt with password'), findsOneWidget);
      expect(find.text('Export .dabbackup'), findsOneWidget);
    });

    testWidgets('OnboardingScreen shows Restore from backup on step 1 and top-left Back on step 2', (tester) async {
      tester.view.physicalSize = const Size(1080, 2400);
      tester.view.devicePixelRatio = 2.5;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(const MaterialApp(home: OnboardingScreen()));
      await tester.pumpAndSettle();

      expect(find.text('Restore from backup'), findsOneWidget);

      await tester.tap(find.text('Get started'));
      await tester.pumpAndSettle();
      expect(find.text('STEP 2 OF 6'), findsOneWidget);

      final backBtn = find.byTooltip('Back');
      expect(backBtn, findsOneWidget);
      final screenWidth = tester.view.physicalSize.width / tester.view.devicePixelRatio;
      expect(tester.getTopLeft(backBtn).dx, closeTo(16.0, 2.0));
      expect(tester.getCenter(find.text('Ad blocking')).dx, closeTo(screenWidth / 2, 1.0));

      await tester.tap(backBtn);
      await tester.pumpAndSettle();
      expect(find.text('Restore from backup'), findsOneWidget);

      // System navigation back button should also step backward.
      await tester.tap(find.text('Get started'));
      await tester.pumpAndSettle();
      expect(find.text('STEP 2 OF 6'), findsOneWidget);
      await tester.binding.handlePopRoute();
      await tester.pumpAndSettle();
      expect(find.text('Restore from backup'), findsOneWidget);
    });

    testWidgets('SettingsAppBar keeps title centered without a back button', (tester) async {
      tester.view.physicalSize = const Size(1080, 2400);
      tester.view.devicePixelRatio = 2.5;
      addTearDown(tester.view.resetPhysicalSize);
      addTearDown(tester.view.resetDevicePixelRatio);

      await tester.pumpWidget(
        MaterialApp(
          home: Scaffold(
            appBar: SettingsAppBar(
              title: 'Settings',
              onBack: () {},
              onSearch: () {},
              showSearch: true,
            ),
            body: const SizedBox.shrink(),
          ),
        ),
      );
      await tester.pumpAndSettle();

      final screenWidth = tester.view.physicalSize.width / tester.view.devicePixelRatio;
      expect(tester.getCenter(find.text('Settings')).dx, closeTo(screenWidth / 2, 1.0));
    });
  });
}
