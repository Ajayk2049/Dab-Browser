import 'dart:convert';
import 'package:flutter/foundation.dart';
import '../utils/storage_persistence_helper.dart';

/// Represents a persistent tab record for session restoration.
/// Complies with rules.md §13, §29.1, §29.2 (< 200 lines).
class TabPersistenceRecord {
  final String id;
  final String url;
  final String title;
  final int lastAccessedAtMs;
  final bool isDesktopMode;

  const TabPersistenceRecord({
    required this.id,
    required this.url,
    required this.title,
    this.lastAccessedAtMs = 0,
    this.isDesktopMode = false,
  });

  Map<String, dynamic> toJson() => {
        'id': id,
        'url': url,
        'title': title,
        'lastAccessedAtMs': lastAccessedAtMs,
        if (isDesktopMode) 'isDesktopMode': true,
      };

  factory TabPersistenceRecord.fromJson(Map<String, dynamic> json, {int? fallbackTimestampMs}) {
    final rawTs = json['lastAccessedAtMs'];
    final ts = rawTs is int
        ? rawTs
        : (fallbackTimestampMs ?? DateTime.now().millisecondsSinceEpoch);
    return TabPersistenceRecord(
      id: json['id'] as String? ?? '',
      url: json['url'] as String? ?? '',
      title: json['title'] as String? ?? '',
      lastAccessedAtMs: ts,
      isDesktopMode: json['isDesktopMode'] as bool? ?? false,
    );
  }
}

/// Restored session snapshot containing non-expired tabs and last active URL.
class TabSessionSnapshot {
  final List<TabPersistenceRecord> tabs;
  final String? activeTabUrl;

  const TabSessionSnapshot({
    this.tabs = const [],
    this.activeTabUrl,
  });
}

/// Service managing persistent tab sessions across app restarts.
class TabPersistenceService {
  static final TabPersistenceService instance = TabPersistenceService._internal();

  TabPersistenceService._internal();

  static const String _fileName = 'tabs_session.json';
  static const String _backupFileName = 'tabs_session.json.bak';
  Future<void> _writeChain = Future.value();

  static bool _isValidUrl(String url) =>
      url.isNotEmpty && url != 'Welcome to Dab Browser' && url != 'dab.app/home';

  TabSessionSnapshot? _tryDecode(String? content, {required int currentMs}) {
    if (content == null || content.trim().isEmpty) return null;
    try {
      final decoded = jsonDecode(content);
      List<dynamic> rawTabs = const [];
      String? activeUrl;
      if (decoded is List<dynamic>) {
        rawTabs = decoded;
      } else if (decoded is Map<String, dynamic>) {
        rawTabs = decoded['tabs'] as List<dynamic>? ?? const [];
        activeUrl = decoded['activeTabUrl'] as String?;
      }
      final parsed = rawTabs
          .whereType<Map<String, dynamic>>()
          .map((m) => TabPersistenceRecord.fromJson(m, fallbackTimestampMs: currentMs))
          .where((t) => _isValidUrl(t.url))
          .toList();
      return TabSessionSnapshot(tabs: parsed, activeTabUrl: activeUrl);
    } catch (e) {
      debugPrint('TabPersistenceService decode error: $e');
      return null;
    }
  }

  /// Loads saved tabs, optionally pruning any inactive tab older than [autoCloseAfterDays].
  Future<TabSessionSnapshot> loadSession({int? autoCloseAfterDays, DateTime? now}) async {
    try {
      // Older builds mirrored this file to shared storage. It contains browsing
      // URLs, so discard the legacy mirror rather than restore it.
      await StoragePersistenceHelper.deleteExternalBackup(_fileName);
      final currentMs = (now ?? DateTime.now()).millisecondsSinceEpoch;
      final primary = _tryDecode(
        await StoragePersistenceHelper.readInternalOnly(_fileName),
        currentMs: currentMs,
      );
      final snapshot = primary ??
          _tryDecode(
            await StoragePersistenceHelper.readInternalOnly(_backupFileName),
            currentMs: currentMs,
          ) ??
          const TabSessionSnapshot();
      final parsed = snapshot.tabs;
      final activeUrl = snapshot.activeTabUrl;

      if (autoCloseAfterDays == null || autoCloseAfterDays <= 0) {
        return TabSessionSnapshot(tabs: parsed, activeTabUrl: activeUrl);
      }

      final cutoffMs = currentMs - autoCloseAfterDays * Duration.millisecondsPerDay;
      final kept = parsed.where((t) => t.lastAccessedAtMs >= cutoffMs).toList();
      final validActiveUrl = activeUrl != null && kept.any((t) => t.url == activeUrl)
          ? activeUrl
          : (kept.isNotEmpty ? kept.last.url : null);

      if (kept.length != parsed.length) {
        await saveSession(kept, activeTabUrl: validActiveUrl);
      }

      return TabSessionSnapshot(tabs: kept, activeTabUrl: validActiveUrl);
    } catch (e) {
      debugPrint('TabPersistenceService.loadSession error: $e');
      return const TabSessionSnapshot();
    }
  }

  Future<List<TabPersistenceRecord>> loadSavedTabs() async {
    final snapshot = await loadSession();
    return snapshot.tabs;
  }

  Future<void> saveSession(List<TabPersistenceRecord> tabs, {String? activeTabUrl}) {
    final valid = tabs.where((t) => _isValidUrl(t.url)).toList();
    final json = jsonEncode({
      'activeTabUrl': activeTabUrl,
      'tabs': valid.map((t) => t.toJson()).toList(),
    });
    // Serialize every write so overlapping lifecycle/navigation saves can never
    // race or leave a truncated session file behind.
    _writeChain = _writeChain.then((_) async {
      try {
        await StoragePersistenceHelper.writeInternalOnly(_fileName, json);
        await StoragePersistenceHelper.writeInternalOnly(_backupFileName, json);
      } catch (e) {
        debugPrint('TabPersistenceService.saveSession error: $e');
      }
    });
    return _writeChain;
  }

  Future<void> saveTabs(List<TabPersistenceRecord> tabs) => saveSession(tabs);

  /// Exports the current saved normal-tab session for `.dabbackup` archives.
  Future<Map<String, dynamic>> exportBackup() async {
    final snap = await loadSession();
    return {
      'activeTabUrl': snap.activeTabUrl,
      'tabs': snap.tabs.map((t) => t.toJson()).toList(),
    };
  }

  /// Restores saved normal tabs, either merging by URL or replacing.
  Future<int> importBackup({
    required List<TabPersistenceRecord> tabs,
    String? activeTabUrl,
    required bool replace,
  }) async {
    final validIncoming = tabs.where((t) => _isValidUrl(t.url)).toList();
    if (replace) {
      final active = (activeTabUrl != null && validIncoming.any((t) => t.url == activeTabUrl))
          ? activeTabUrl
          : (validIncoming.isNotEmpty ? validIncoming.last.url : null);
      await saveSession(validIncoming, activeTabUrl: active);
      return validIncoming.length;
    }

    final existing = await loadSession();
    final merged = List<TabPersistenceRecord>.from(existing.tabs);
    final seenUrls = merged.map((t) => t.url).toSet();
    var added = 0;
    for (final tab in validIncoming) {
      if (seenUrls.add(tab.url)) {
        merged.add(tab);
        added++;
      }
    }
    final active = existing.activeTabUrl ??
        ((activeTabUrl != null && merged.any((t) => t.url == activeTabUrl))
            ? activeTabUrl
            : (merged.isNotEmpty ? merged.last.url : null));
    await saveSession(merged, activeTabUrl: active);
    return added;
  }
}
