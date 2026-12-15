import 'dart:io';

import 'package:path_provider/path_provider.dart';

/// Locates, validates, and cleans APKs downloaded by the update flow.
class UpdateCache {
  UpdateCache._();

  static final UpdateCache instance = UpdateCache._();
  static const String _folderName = 'updates';

  /// Test seam so cache behavior can be verified without a platform plugin.
  static Directory? debugUpdatesDirectoryOverride;

  static String safeApkName(String name) =>
      name.replaceAll(RegExp(r'[^a-zA-Z0-9._-]'), '_');

  /// Stable, release-specific file name. The download URL contains the release
  /// tag, so two releases with the same APK name cannot reuse each other's file.
  static String cacheFileName(String assetName, String downloadUrl) {
    var hash = 0x811c9dc5;
    for (final unit in downloadUrl.codeUnits) {
      hash = ((hash ^ unit) * 0x01000193) & 0xffffffff;
    }
    return '${hash.toRadixString(16).padLeft(8, '0')}_${safeApkName(assetName)}';
  }

  Future<Directory?> updatesDirectory({bool create = false}) async {
    if (debugUpdatesDirectoryOverride != null) {
      final dir = debugUpdatesDirectoryOverride!;
      if (create && !await dir.exists()) await dir.create(recursive: true);
      return dir;
    }
    try {
      final temp = await getTemporaryDirectory();
      final dir = Directory('${temp.path}${Platform.pathSeparator}$_folderName');
      if (create && !await dir.exists()) await dir.create(recursive: true);
      return dir;
    } catch (_) {
      return null;
    }
  }

  /// Returns the cached APK for [assetName] when it is complete and matches
  /// [expectedSizeBytes]. Corrupt or truncated files are removed.
  Future<String?> findCachedApk(
    String assetName,
    int expectedSizeBytes, {
    String? downloadUrl,
  }) async {
    final dir = await updatesDirectory();
    if (dir == null) return null;
    final fileName = downloadUrl == null
        ? safeApkName(assetName)
        : cacheFileName(assetName, downloadUrl);
    final file = File('${dir.path}${Platform.pathSeparator}$fileName');
    try {
      if (!await file.exists()) return null;
      final length = await file.length();
      if (length <= 0 || (expectedSizeBytes > 0 && length != expectedSizeBytes)) {
        await file.delete();
        return null;
      }
      return file.path;
    } catch (_) {
      return null;
    }
  }

  /// Deletes update APKs and temporary parts after a version check. [keepPath]
  /// preserves the APK that is ready to install for the current release.
  Future<void> clearCachedApks({String? keepPath, bool includeParts = true}) async {
    final dir = await updatesDirectory();
    if (dir == null || !await dir.exists()) return;
    try {
      await for (final entity in dir.list(followLinks: false)) {
        if (entity is! File || entity.path == keepPath) continue;
        final lower = entity.path.toLowerCase();
        final isPart = lower.endsWith('.part');
        if (!lower.endsWith('.apk') && !isPart) continue;
        if (isPart && !includeParts) continue;
        try {
          await entity.delete();
        } catch (_) {}
      }
    } catch (_) {}
  }

  /// Startup cleanup: interrupted `.part` downloads are always removed, and at
  /// most the newest completed APK is kept (if it is recent). Older APKs are
  /// deleted immediately so sequential releases cannot accumulate hundreds of MB.
  Future<void> cleanupStaleArtifacts({Duration maxAge = const Duration(days: 7)}) async {
    final dir = await updatesDirectory();
    if (dir == null || !await dir.exists()) return;
    final cutoff = DateTime.now().subtract(maxAge);
    final completed = <MapEntry<File, DateTime>>[];
    try {
      await for (final entity in dir.list(followLinks: false)) {
        if (entity is! File) continue;
        final lower = entity.path.toLowerCase();
        if (lower.endsWith('.part')) {
          try {
            await entity.delete();
          } catch (_) {}
          continue;
        }
        if (!lower.endsWith('.apk')) continue;
        try {
          completed.add(MapEntry(entity, await entity.lastModified()));
        } catch (_) {}
      }
      completed.sort((a, b) => b.value.compareTo(a.value));
      for (var i = 0; i < completed.length; i++) {
        final keep = i == 0 && completed[i].value.isAfter(cutoff);
        if (keep) continue;
        try {
          await completed[i].key.delete();
        } catch (_) {}
      }
    } catch (_) {}
  }
}
