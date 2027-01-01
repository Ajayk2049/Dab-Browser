import 'package:browser/features/downloads/models/download_task.dart';
import 'package:browser/features/downloads/widgets/download_detail_components.dart';
import 'package:browser/features/downloads/widgets/download_task_card.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('DownloadStatus parses finalizing and preserves statusDetail', () {
    final task = DownloadTask.fromMap({
      'id': 't1',
      'url': 'https://example.com/video.mp4',
      'destinationPath': '/storage/emulated/0/Download/Dab Browser/Videos/test.mp4',
      'status': 'finalizing',
      'statusDetail': 'Merging audio & video...',
      'progress': 1.0,
      'totalBytes': 1024,
      'downloadedBytes': 1024,
    });

    expect(task.status, DownloadStatus.finalizing);
    expect(task.statusDetail, 'Merging audio & video...');
    expect(DownloadDetailComponents.buildProgressSummary(task), 'Merging audio & video...');
    expect(task.copyWith(status: DownloadStatus.completed).statusDetail, 'Merging audio & video...');
    expect(task.toMap()['statusDetail'], 'Merging audio & video...');
  });

  testWidgets('DownloadTaskCard displays finalizing status and spinner instead of pause', (tester) async {
    const task = DownloadTask(
      id: 't2',
      url: 'https://example.com/video.m3u8',
      destinationPath: '/storage/emulated/0/Download/Dab Browser/Videos/clip.mp4',
      status: DownloadStatus.finalizing,
      statusDetail: 'Converting to MP4...',
      progress: 1.0,
      totalBytes: 2048,
      downloadedBytes: 2048,
    );

    await tester.pumpWidget(
      MaterialApp(
        home: Scaffold(
          body: DownloadTaskCard(task: task, onTap: () {}, onDelete: () {}),
        ),
      ),
    );

    expect(find.text('Converting to MP4...'), findsOneWidget);
    expect(find.byType(CircularProgressIndicator), findsOneWidget);
    expect(find.byType(LinearProgressIndicator), findsOneWidget);
    expect(find.byTooltip('Pause'), findsNothing);
  });
}
