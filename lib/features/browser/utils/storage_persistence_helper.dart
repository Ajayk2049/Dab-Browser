import 'dart:io';
import 'package:flutter/foundation.dart';
import 'package:path_provider/path_provider.dart';

/// Helper for retrieving internal and persistent external storage directories
/// for app data persistence across APK reinstallations.
/// Complies with rules.md §13, §29.2 (< 200 lines).
class StoragePersistenceHelper {
  static const String _backupDirName = 'Dab Browser/.data';

  /// Primary internal storage file for a given [fileName] (e.g. 'bookmarks.json').
  static Future<File> getInternalFile(String fileName) async {
    final dir = await getApplicationDocumentsDirectory();
    return File('${dir.path}/$fileName');
  }

  /// Persistent external storage mirror file (survives app re-installs).
  static Future<File?> getExternalBackupFile(String fileName) async {
    try {
      if (!Platform.isAndroid) return null;
      // Typical Android external Download folder: /storage/emulated/0/Download
      final candidatePaths = [
        '/storage/emulated/0/Download/$_backupDirName',
        '/sdcard/Download/$_backupDirName',
      ];

      for (final p in candidatePaths) {
        final dir = Directory(p);
        if (!await dir.exists()) {
          try {
            await dir.create(recursive: true);
          } catch (_) {
            continue;
          }
        }
        return File('${dir.path}/$fileName');
      }
    } catch (e) {
      debugPrint('StoragePersistenceHelper.getExternalBackupFile error: $e');
    }
    return null;
  }

  /// Fast-path read from internal storage only (no external storage probe).
  static Future<String?> readInternalOnly(String fileName) async {
    try {
      final internal = await getInternalFile(fileName);
      if (await internal.exists()) {
        final content = await internal.readAsString();
        if (content.trim().isNotEmpty) return content;
      }
    } catch (e) {
      debugPrint('StoragePersistenceHelper.readInternalOnly error for $fileName: $e');
    }
    return null;
  }

  /// Fast-path atomic write to internal storage only (avoids external backup on hot paths).
  static Future<void> writeInternalOnly(String fileName, String content) async {
    try {
      final internal = await getInternalFile(fileName);
      await _atomicWrite(internal, content);
    } catch (e) {
      debugPrint('StoragePersistenceHelper.writeInternalOnly error for $fileName: $e');
    }
  }

  static Future<void> _atomicWrite(File target, String content) async {
    final stamp = '${DateTime.now().microsecondsSinceEpoch}';
    final tmp = File('${target.path}.$stamp.tmp');
    await tmp.writeAsString(content, flush: true);
    try {
      await tmp.rename(target.path);
    } catch (_) {
      if (await target.exists()) await target.delete();
      await tmp.rename(target.path);
    }
  }

  /// Loads content from internal file; falls back to external backup file if missing.
  static Future<String?> readData(String fileName) async {
    try {
      final internal = await getInternalFile(fileName);
      if (await internal.exists()) {
        final content = await internal.readAsString();
        if (content.trim().isNotEmpty) return content;
      }

      // Fallback to external backup file (best-effort)
      try {
        final external = await getExternalBackupFile(fileName);
        if (external != null && await external.exists()) {
          final backupContent = await external.readAsString();
          if (backupContent.trim().isNotEmpty) {
            await internal.writeAsString(backupContent);
            return backupContent;
          }
        }
      } catch (_) {}
    } catch (e) {
      debugPrint('StoragePersistenceHelper.readData error for $fileName: $e');
    }
    return null;
  }

  /// Writes data atomically to internal storage and mirrors to external backup file.
  static Future<void> writeData(String fileName, String content, {bool mirrorToExternal = true}) async {
    try {
      // 1. Write atomically to internal storage via a unique tmp file so
      // concurrent saves can never truncate each other's temp file.
      final internal = await getInternalFile(fileName);
      await _atomicWrite(internal, content);

      // 2. Mirror to external backup storage if available (best-effort)
      if (mirrorToExternal) {
        try {
          final external = await getExternalBackupFile(fileName);
          if (external != null) {
            await _atomicWrite(external, content);
          }
        } catch (_) {}
      }
    } catch (e) {
      debugPrint('StoragePersistenceHelper.writeData error for $fileName: $e');
    }
  }

  /// Removes a legacy external mirror so sensitive data written by older
  /// versions is not left in shared storage or restored after a reinstall.
  static Future<void> deleteExternalBackup(String fileName) async {
    try {
      if (!Platform.isAndroid) return;
      for (final dir in const [
        '/storage/emulated/0/Download/$_backupDirName',
        '/sdcard/Download/$_backupDirName',
      ]) {
        final file = File('$dir/$fileName');
        if (await file.exists()) await file.delete();
      }
    } catch (_) {}
  }
}

