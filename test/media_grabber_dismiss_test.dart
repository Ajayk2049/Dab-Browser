import 'package:browser/features/browser/services/media_sniffer_service.dart';
import 'package:browser/features/browser/widgets/media_grabber_sheet.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  test('dismissed media items disappear until clearDismissedForPage is called', () {
    final sniffer = MediaSnifferService.instance;
    const pageA = 'https://streamfile.cc/?v=123456';
    const pageB = 'https://streamfile.cc/?v=999999';

    // Seed two generic items on page A via handleNativeCall.
    sniffer.handleNativeCall(
      const MethodCall('onSniffedGeneric', {
        'url': 'https://cdn.example.com/656p/video.mp4?token=a',
        'pageUrl': pageA,
        'originUrl': 'https://streamfile.cc',
        'mime': 'video/mp4',
        'mediaType': 'video',
        'format': 'MP4',
        'filename': 'video656.mp4',
        'size': 2000000,
        'headers': <String, String>{},
      }),
    );
    sniffer.handleNativeCall(
      const MethodCall('onSniffedGeneric', {
        'url': 'https://cdn.example.com/480p/video.mp4?token=b',
        'pageUrl': pageA,
        'originUrl': 'https://streamfile.cc',
        'mime': 'video/mp4',
        'mediaType': 'video',
        'format': 'MP4',
        'filename': 'video480.mp4',
        'size': 1500000,
        'headers': <String, String>{},
      }),
    );

    final initial = sniffer.buildGenericItemsForPage(pageA);
    expect(initial.length, 2);

    final item656 = initial.firstWhere((m) => m.url.contains('/656p/'));
    sniffer.markDismissed(pageA, item656);

    final afterDownload = sniffer.buildGenericItemsForPage(pageA);
    expect(afterDownload.length, 1);
    expect(afterDownload.single.url, contains('/480p/'));
    expect(sniffer.isDismissed(pageA, item656), isTrue);
    expect(sniffer.isDismissed(pageB, item656), isFalse);

    // Refreshing the page clears dismissed items so they reappear on the new grab.
    sniffer.clearDismissedForPage(pageA);
    final afterRefresh = sniffer.buildGenericItemsForPage(pageA);
    expect(afterRefresh.length, 2);
    expect(sniffer.isDismissed(pageA, item656), isFalse);
  });

  test('YouTube items match by videoId and videoItag across URL refreshes', () {
    final sniffer = MediaSnifferService.instance;
    const ytPage = 'https://www.youtube.com/watch?v=dQw4w9WgXcQ';
    const first = DetectedMedia(
      url: 'https://rr1.googlevideo.com/videoplayback?itag=22&sig=1',
      title: 'Clip',
      type: 'video',
      videoId: 'dQw4w9WgXcQ',
      videoItag: '22',
    );
    const refreshed = DetectedMedia(
      url: 'https://rr2.googlevideo.com/videoplayback?itag=22&sig=2',
      title: 'Clip',
      type: 'video',
      videoId: 'dQw4w9WgXcQ',
      videoItag: '22',
    );
    const otherItag = DetectedMedia(
      url: 'https://rr2.googlevideo.com/videoplayback?itag=18&sig=3',
      title: 'Clip',
      type: 'video',
      videoId: 'dQw4w9WgXcQ',
      videoItag: '18',
    );

    sniffer.markDismissed(ytPage, first);
    expect(sniffer.isDismissed(ytPage, refreshed), isTrue);
    expect(sniffer.isDismissed(ytPage, otherItag), isFalse);

    sniffer.clearDismissedForPage(ytPage);
    expect(sniffer.isDismissed(ytPage, refreshed), isFalse);
  });
}
