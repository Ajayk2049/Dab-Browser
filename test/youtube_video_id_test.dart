import 'package:browser/features/browser/services/youtube_grabber_service.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('YoutubeGrabberService.extractVideoId', () {
    test('ignores non-YouTube URLs with v, embed, shorts, or id params', () {
      expect(
        YoutubeGrabberService.extractVideoId(
          'https://fs3.streamfiles.site/hls2/01/index-v1-a1.m3u8',
          referer: 'https://streamfile.cc/?v=669395',
        ),
        isNull,
      );
      expect(
        YoutubeGrabberService.extractVideoId(
          'https://example.com/watch?v=dQw4w9WgXcQ',
        ),
        isNull,
      );
      expect(
        YoutubeGrabberService.extractVideoId(
          'https://youtube.com.evil.com/watch?v=dQw4w9WgXcQ',
        ),
        isNull,
      );
      expect(
        YoutubeGrabberService.extractVideoId(
          'https://example.com/embed/dQw4w9WgXcQ',
        ),
        isNull,
      );
      expect(
        YoutubeGrabberService.extractVideoId(
          'https://example.com/shorts/dQw4w9WgXcQ',
        ),
        isNull,
      );
      expect(
        YoutubeGrabberService.extractVideoId(
          'https://example.com/stream?id=o-dQw4w9WgXcQ',
        ),
        isNull,
      );
      expect(YoutubeGrabberService.extractVideoId('669395'), isNull);
    });

    test('extracts valid 11-char IDs from YouTube hosts', () {
      expect(
        YoutubeGrabberService.extractVideoId(
          'https://www.youtube.com/watch?v=dQw4w9WgXcQ',
        ),
        'dQw4w9WgXcQ',
      );
      expect(
        YoutubeGrabberService.extractVideoId(
          'https://m.youtube.com/watch?v=dQw4w9WgXcQ&t=42s',
        ),
        'dQw4w9WgXcQ',
      );
      expect(
        YoutubeGrabberService.extractVideoId('https://youtu.be/dQw4w9WgXcQ?t=5'),
        'dQw4w9WgXcQ',
      );
      expect(
        YoutubeGrabberService.extractVideoId(
          'https://www.youtube.com/shorts/dQw4w9WgXcQ',
        ),
        'dQw4w9WgXcQ',
      );
      expect(
        YoutubeGrabberService.extractVideoId(
          'https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ',
        ),
        'dQw4w9WgXcQ',
      );
      expect(
        YoutubeGrabberService.extractVideoId(
          'https://rr1---sn-abc.googlevideo.com/videoplayback?id=o-dQw4w9WgXcQ',
        ),
        'dQw4w9WgXcQ',
      );
      expect(YoutubeGrabberService.extractVideoId('dQw4w9WgXcQ'), 'dQw4w9WgXcQ');
    });

    test('rejects invalid IDs even on YouTube hosts', () {
      expect(
        YoutubeGrabberService.extractVideoId('https://www.youtube.com/watch?v=669395'),
        isNull,
      );
      expect(
        YoutubeGrabberService.extractVideoId('https://youtu.be/too_long_video_id_123'),
        isNull,
      );
    });
  });
}
