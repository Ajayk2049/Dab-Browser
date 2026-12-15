import 'dart:io';

import 'package:browser/features/settings/services/update_cache.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('UpdateCache', () {
    late Directory dir;

    setUp(() async {
      dir = await Directory.systemTemp.createTemp('dab_update_cache_test');
      UpdateCache.debugUpdatesDirectoryOverride = dir;
    });

    tearDown(() async {
      UpdateCache.debugUpdatesDirectoryOverride = null;
      if (await dir.exists()) await dir.delete(recursive: true);
    });

    test('finds a complete matching APK and rejects truncated files', () async {
      final apk = File('${dir.path}${Platform.pathSeparator}release.apk')
        ..writeAsBytesSync([1, 2, 3, 4]);

      expect(await UpdateCache.instance.findCachedApk('release.apk', 4), apk.path);

      apk.writeAsBytesSync([1, 2]);
      expect(await UpdateCache.instance.findCachedApk('release.apk', 4), isNull);
      expect(await apk.exists(), isFalse);
    });

    test('release-specific cache names do not collide across releases', () async {
      const name = 'Dab_Browser_release_arm64-v8a.apk';
      final v1 = UpdateCache.cacheFileName(name, 'https://github.com/app/releases/download/v1/$name');
      final v2 = UpdateCache.cacheFileName(name, 'https://github.com/app/releases/download/v2/$name');
      expect(v1, isNot(v2));

      final apk = File('${dir.path}${Platform.pathSeparator}$v2')..writeAsBytesSync([1, 2, 3, 4]);
      expect(
        await UpdateCache.instance.findCachedApk(
          name,
          4,
          downloadUrl: 'https://github.com/app/releases/download/v2/$name',
        ),
        apk.path,
      );
      expect(
        await UpdateCache.instance.findCachedApk(
          name,
          4,
          downloadUrl: 'https://github.com/app/releases/download/v1/$name',
        ),
        isNull,
      );
    });

    test('keeps the ready APK and removes older APKs and partial downloads', () async {
      final ready = File('${dir.path}${Platform.pathSeparator}ready.apk')..writeAsBytesSync([1]);
      final old = File('${dir.path}${Platform.pathSeparator}old.apk')..writeAsBytesSync([1]);
      final part = File('${dir.path}${Platform.pathSeparator}new.apk.part')..writeAsBytesSync([1]);

      await UpdateCache.instance.clearCachedApks(keepPath: ready.path);

      expect(await ready.exists(), isTrue);
      expect(await old.exists(), isFalse);
      expect(await part.exists(), isFalse);
    });

    test('startup cleanup removes partial files and keeps only the newest recent APK', () async {
      final part = File('${dir.path}${Platform.pathSeparator}new.apk.part')..writeAsBytesSync([1]);
      final stale = File('${dir.path}${Platform.pathSeparator}stale.apk')..writeAsBytesSync([1]);
      final recent = File('${dir.path}${Platform.pathSeparator}recent.apk')..writeAsBytesSync([1]);
      final newest = File('${dir.path}${Platform.pathSeparator}newest.apk')..writeAsBytesSync([1]);
      await stale.setLastModified(DateTime.now().subtract(const Duration(days: 10)));
      await recent.setLastModified(DateTime.now().subtract(const Duration(days: 2)));
      await newest.setLastModified(DateTime.now());

      await UpdateCache.instance.cleanupStaleArtifacts();

      expect(await part.exists(), isFalse);
      expect(await stale.exists(), isFalse);
      expect(await recent.exists(), isFalse);
      expect(await newest.exists(), isTrue);
    });

    test('sanitizes release asset names for the cache path', () {
      expect(UpdateCache.safeApkName('Dab Browser/arm64-v8a!.apk'), 'Dab_Browser_arm64-v8a_.apk');
    });
  });
}
