import 'package:browser/features/downloads/screens/direct_download_details_screen.dart';
import 'package:browser/features/downloads/models/download_task.dart';
import 'package:browser/features/downloads/models/torrent_inspection.dart';
import 'package:browser/features/downloads/widgets/torrent_files_progress_card.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  const channel = MethodChannel('com.dab/downloader');

  testWidgets('completed direct download card opens the downloaded file', (tester) async {
    final opened = <String>[];
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(channel, (call) async {
      if (call.method == 'openDownloadedFile') {
        opened.add(call.arguments['path'] as String);
        return 'LAUNCHED';
      }
      return null;
    });
    addTearDown(() => tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(channel, null));

    const task = DownloadTask(
      id: 'direct-done',
      url: 'https://example.com/video.mp4',
      destinationPath: '/storage/emulated/0/Download/Dab Browser/video.mp4',
      totalBytes: 100,
      downloadedBytes: 100,
      progress: 1.0,
      status: DownloadStatus.completed,
    );

    await tester.pumpWidget(const MaterialApp(home: DirectDownloadDetailsScreen(initialTask: task)));
    await tester.pumpAndSettle();

    await tester.tap(find.text('video.mp4'));
    await tester.pumpAndSettle();

    expect(opened, [task.destinationPath]);
  });

  testWidgets('incomplete direct download card does not open the file', (tester) async {
    var opened = 0;
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(channel, (call) async {
      if (call.method == 'openDownloadedFile') {
        opened++;
        return 'LAUNCHED';
      }
      return null;
    });
    addTearDown(() => tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(channel, null));

    const task = DownloadTask(
      id: 'direct-loading',
      url: 'https://example.com/video.mp4',
      destinationPath: '/storage/emulated/0/Download/Dab Browser/video.mp4',
      totalBytes: 100,
      downloadedBytes: 40,
      progress: 0.4,
      status: DownloadStatus.downloading,
    );

    await tester.pumpWidget(const MaterialApp(home: DirectDownloadDetailsScreen(initialTask: task)));
    await tester.pumpAndSettle();

    await tester.tap(find.text('video.mp4'));
    await tester.pumpAndSettle();

    expect(opened, 0);
  });

  testWidgets('torrent rows open only completed individual files', (tester) async {
    final opened = <TorrentFileEntry>[];
    const files = [
      TorrentFileEntry(
        index: 0,
        name: 'Episode1.mp4',
        path: 'Season/Episode1.mp4',
        absolutePath: '/storage/emulated/0/Download/Dab Browser/Season/Episode1.mp4',
        sizeBytes: 100,
        downloadedBytes: 100,
      ),
      TorrentFileEntry(
        index: 1,
        name: 'Episode2.mp4',
        path: 'Season/Episode2.mp4',
        absolutePath: '/storage/emulated/0/Download/Dab Browser/Season/Episode2.mp4',
        sizeBytes: 100,
        downloadedBytes: 50,
      ),
    ];

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: TorrentFilesProgressCard(
            files: files,
            isDark: false,
            onOpenFile: opened.add,
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();

    await tester.tap(find.text('Episode2.mp4'));
    await tester.pump();
    expect(opened, isEmpty);

    await tester.tap(find.text('Episode1.mp4'));
    await tester.pump();
    expect(opened.map((f) => f.name).toList(), ['Episode1.mp4']);
  });

  test('TorrentFileEntry reads absolute path and completion state', () {
    final entry = TorrentFileEntry.fromMap({
      'index': 2,
      'name': 'episode.mkv',
      'path': 'Season/episode.mkv',
      'absolutePath': '/Download/Dab Browser/Season/episode.mkv',
      'sizeBytes': 200,
      'downloadedBytes': 200,
      'selected': true,
    });
    expect(entry.absolutePath, '/Download/Dab Browser/Season/episode.mkv');
    expect(entry.isComplete, isTrue);

    final skipped = TorrentFileEntry.fromMap({
      'name': 'skipped.mkv',
      'absolutePath': '/Download/skipped.mkv',
      'sizeBytes': 200,
      'downloadedBytes': 200,
      'selected': false,
    });
    expect(skipped.isComplete, isFalse);
  });
}
