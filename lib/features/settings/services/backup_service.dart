import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../../browser/models/history_item.dart';
import '../../browser/models/home_content_item.dart';
import '../../browser/services/bookmarks_service.dart';
import '../../browser/services/history_service.dart';
import '../../browser/services/quick_links_service.dart';
import '../../browser/services/site_permissions_service.dart';
import '../../browser/services/tab_persistence_service.dart';
import '../../browser/utils/url_helper.dart';
import '../../downloads/services/download_preferences_service.dart';
import '../../downloads/services/download_service.dart';
import '../models/backup_models.dart';
import 'app_version_service.dart';
import 'appearance_settings_service.dart';
import 'browser_behavior_settings_service.dart';
import 'dns_settings_service.dart';
import 'homepage_settings_service.dart';
import 'search_engine_settings_service.dart';
import 'tab_settings_service.dart';
import 'web_extension_service.dart';

/// Encryption output returned by the native AES-256-GCM helper.
class BackupEncryptionEnvelope {
  final String alg;
  final int iterations;
  final String salt;
  final String iv;
  final Uint8List ciphertext;

  const BackupEncryptionEnvelope({
    required this.alg,
    required this.iterations,
    required this.salt,
    required this.iv,
    required this.ciphertext,
  });
}

typedef BackupSha256Fn = Future<String> Function(Uint8List bytes);
typedef BackupEncryptFn = Future<BackupEncryptionEnvelope> Function(
  Uint8List plaintext,
  String password,
);
typedef BackupDecryptFn = Future<Uint8List> Function(
  Uint8List ciphertext,
  String password,
  BackupManifest manifest,
);

/// Service implementing the `.dabbackup` binary container, AES-256-GCM password
/// encryption, integrity checks, Android SAF file I/O, and live restore.
class BackupService {
  BackupService._internal();
  static final BackupService instance = BackupService._internal();

  static const MethodChannel _channel = MethodChannel('com.dab/downloader');
  static const int currentSchemaVersion = 1;
  static const int maxBackupBytes = 25 * 1024 * 1024;
  static final List<int> _magic = [0x44, 0x41, 0x42, 0x42, 0x41, 0x4B, 0x01]; // "DABBAK\x01"
  static const int _headerPrefixBytes = 7 + 4; // magic (7) + uint32BE header length (4)
  static const int _maxHeaderBytes = 256 * 1024;

  static String suggestedFileName([DateTime? now]) {
    final dt = (now ?? DateTime.now()).toLocal();
    final y = dt.year.toString().padLeft(4, '0');
    final m = dt.month.toString().padLeft(2, '0');
    final d = dt.day.toString().padLeft(2, '0');
    return 'dab-browser-backup-$y-$m-$d.dabbackup';
  }

  /// Ensures all Dart-backed services are loaded before reading/exporting.
  Future<void> _ensureServicesReady() async {
    await Future.wait([
      BookmarksService.instance.init(),
      QuickLinksService.instance.init(),
      HistoryService.instance.init(),
      SitePermissionsService.instance.init(),
      AppearanceSettingsService.instance.init(),
      BrowserBehaviorSettingsService.instance.init(),
      HomepageSettingsService.instance.init(),
      SearchEngineSettingsService.instance.init(),
      TabSettingsService.instance.init(),
      DnsSettingsService.instance.init(),
      DownloadPreferencesService.instance.init(),
    ]);
  }

  /// Returns live item counts for every selectable export category.
  Future<Map<BackupSection, int>> getSectionCounts() async {
    await _ensureServicesReady();
    final tabsSnap = await TabPersistenceService.instance.loadSession();
    var downloadCount = 0;
    try {
      final rows = await _channel.invokeMethod<List<dynamic>>('exportDownloadHistory');
      downloadCount = rows?.length ?? 0;
    } catch (_) {}

    var extCount = 0;
    try {
      await WebExtensionService.instance.refreshInstalled();
      extCount = WebExtensionService.instance.installed
          .where((e) => e.id != 'media-sniffer@dab.browser')
          .length;
    } catch (_) {}

    return {
      BackupSection.bookmarks: BookmarksService.instance.count,
      BackupSection.quickLinks: QuickLinksService.instance.count,
      BackupSection.settings: 7,
      BackupSection.tabs: tabsSnap.tabs.length,
      BackupSection.downloads: downloadCount,
      BackupSection.extensions: extCount,
      BackupSection.history: HistoryService.instance.count,
      BackupSection.sitePermissions: SitePermissionsService.instance.hostCount,
    };
  }

  /// Builds, compresses, optionally encrypts, and saves a `.dabbackup` via SAF.
  Future<BackupExportResult> exportToDevice({
    required Set<BackupSection> sections,
    String? password,
  }) async {
    if (sections.isEmpty) {
      return const BackupExportResult(
        saved: false,
        error: 'Select at least one category to export.',
      );
    }
    await _ensureServicesReady();

    final collected = await _collectSectionData(sections);
    final appVersion = AppVersionService.instance.latestInfo?.shortInstalledLabel ?? '';
    final bytes = await encodeBackup(
      data: collected.data,
      counts: collected.counts,
      sections: sections.toList(),
      appVersion: appVersion,
      password: (password != null && password.isNotEmpty) ? password : null,
    );

    final suggested = suggestedFileName();
    try {
      final res = await _channel.invokeMapMethod<String, dynamic>('saveBackupFile', {
        'fileName': suggested,
        'bytes': bytes,
      });
      final status = res?['status'] as String? ?? 'error';
      if (status == 'cancelled') {
        return BackupExportResult(saved: false, cancelled: true, counts: collected.counts);
      }
      if (status != 'saved') {
        return BackupExportResult(
          saved: false,
          error: (res?['error'] as String?) ?? 'Could not save backup file.',
        );
      }
      return BackupExportResult(
        saved: true,
        fileName: (res?['fileName'] as String?) ?? suggested,
        bytes: bytes,
        sizeBytes: (res?['sizeBytes'] as num?)?.toInt() ?? bytes.length,
        counts: collected.counts,
      );
    } catch (e) {
      return BackupExportResult(saved: false, error: e.toString());
    }
  }

  /// Shares an already-encoded backup file via the native Android share sheet.
  Future<bool> shareBackupBytes({
    required String fileName,
    required Uint8List bytes,
  }) async {
    try {
      final ok = await _channel.invokeMethod<bool>('shareBackupFile', {
        'fileName': fileName,
        'bytes': bytes,
      });
      return ok ?? false;
    } catch (_) {
      return false;
    }
  }

  /// Opens the native Android file picker and inspects the `.dabbackup` header.
  Future<BackupFileHandle?> pickBackupFile() async {
    final res = await _channel.invokeMapMethod<String, dynamic>('openBackupFile');
    final status = res?['status'] as String? ?? 'cancelled';
    if (status == 'cancelled') return null;
    if (status != 'ok') {
      final err = res?['error'] as String? ?? 'Could not read selected file.';
      if (err == 'FILE_TOO_LARGE') {
        throw const BackupException(
          BackupErrorCode.fileTooLarge,
          'This file is too large to be a Dab Browser backup (max 25 MB).',
        );
      }
      throw BackupException(BackupErrorCode.ioError, err);
    }
    final raw = res?['bytes'] as Uint8List?;
    if (raw == null || raw.isEmpty) {
      throw const BackupException(BackupErrorCode.invalidFormat, 'Selected file is empty.');
    }
    final name = (res?['fileName'] as String?) ?? 'backup.dabbackup';
    return inspectBackupBytes(raw, fileName: name);
  }

  /// Parses the unencrypted `.dabbackup` magic header and manifest without
  /// decrypting the payload.
  BackupFileHandle inspectBackupBytes(
    Uint8List rawBytes, {
    String fileName = 'backup.dabbackup',
  }) {
    if (rawBytes.length > maxBackupBytes) {
      throw const BackupException(
        BackupErrorCode.fileTooLarge,
        'Backup file exceeds the 25 MB safety limit.',
      );
    }
    if (rawBytes.length < _headerPrefixBytes) {
      throw const BackupException(
        BackupErrorCode.invalidFormat,
        'This file is not a valid Dab Browser backup.',
      );
    }
    for (var i = 0; i < _magic.length; i++) {
      if (rawBytes[i] != _magic[i]) {
        throw const BackupException(
          BackupErrorCode.invalidFormat,
          'This file is not a valid Dab Browser backup.',
        );
      }
    }
    final headerLen = ByteData.sublistView(rawBytes, _magic.length, _headerPrefixBytes)
        .getUint32(0, Endian.big);
    if (headerLen <= 0 || headerLen > _maxHeaderBytes) {
      throw const BackupException(
        BackupErrorCode.invalidFormat,
        'Backup header is invalid or corrupted.',
      );
    }
    final payloadStart = _headerPrefixBytes + headerLen;
    if (payloadStart > rawBytes.length) {
      throw const BackupException(
        BackupErrorCode.invalidFormat,
        'Backup file is truncated.',
      );
    }
    final BackupManifest manifest;
    try {
      final headerJson = utf8.decode(rawBytes.sublist(_headerPrefixBytes, payloadStart));
      final decoded = jsonDecode(headerJson) as Map<String, dynamic>;
      manifest = BackupManifest.fromJson(decoded);
    } catch (_) {
      throw const BackupException(
        BackupErrorCode.invalidFormat,
        'Backup metadata could not be read.',
      );
    }
    if (manifest.schemaVersion <= 0) {
      throw const BackupException(
        BackupErrorCode.invalidFormat,
        'Backup schema version is missing.',
      );
    }
    if (manifest.schemaVersion > currentSchemaVersion) {
      throw BackupException(
        BackupErrorCode.unsupportedVersion,
        'This backup was created by a newer version of Dab Browser (format v${manifest.schemaVersion}). Please update the app first.',
      );
    }
    final payload = Uint8List.fromList(rawBytes.sublist(payloadStart));
    return BackupFileHandle(
      fileName: fileName,
      manifest: manifest,
      payloadBytes: payload,
    );
  }

  /// Encodes selected [data] sections into a complete `.dabbackup` binary blob.
  Future<Uint8List> encodeBackup({
    required Map<String, dynamic> data,
    required Map<String, int> counts,
    required List<BackupSection> sections,
    required String appVersion,
    String? password,
    DateTime? createdAt,
    BackupSha256Fn? sha256Fn,
    BackupEncryptFn? encryptFn,
  }) async {
    final canonicalDataJson = jsonEncode(data);
    final hash = await (sha256Fn ?? _nativeSha256)(
      Uint8List.fromList(utf8.encode(canonicalDataJson)),
    );
    final envelopeJson = jsonEncode({
      'schemaVersion': currentSchemaVersion,
      'sha256': hash,
      'data': data,
    });
    final gzipped = Uint8List.fromList(gzip.encode(utf8.encode(envelopeJson)));

    Uint8List finalPayload = gzipped;
    BackupEncryptionEnvelope? enc;
    final hasPassword = password != null && password.isNotEmpty;
    if (hasPassword) {
      enc = await (encryptFn ?? _nativeEncrypt)(gzipped, password);
      finalPayload = enc.ciphertext;
    }

    final manifest = BackupManifest(
      schemaVersion: currentSchemaVersion,
      appVersion: appVersion,
      createdAt: (createdAt ?? DateTime.now()).toUtc(),
      encrypted: hasPassword,
      kdfAlg: enc?.alg,
      kdfIterations: enc?.iterations,
      kdfSalt: enc?.salt,
      iv: enc?.iv,
      sections: sections,
      counts: counts,
    );
    final headerBytes = utf8.encode(jsonEncode(manifest.toJson()));
    final out = BytesBuilder(copy: false);
    out.add(_magic);
    final lenBuf = ByteData(4)..setUint32(0, headerBytes.length, Endian.big);
    out.add(lenBuf.buffer.asUint8List());
    out.add(headerBytes);
    out.add(finalPayload);
    return out.toBytes();
  }

  /// Decrypts (when needed), decompresses, and verifies the SHA-256 checksum of [handle].
  Future<Map<String, dynamic>> decodeBackup(
    BackupFileHandle handle, {
    String? password,
    BackupSha256Fn? sha256Fn,
    BackupDecryptFn? decryptFn,
  }) async {
    Uint8List gzipped = handle.payloadBytes;
    if (handle.manifest.encrypted) {
      if (password == null || password.isEmpty) {
        throw const BackupException(
          BackupErrorCode.wrongPassword,
          'Enter the backup password to continue.',
        );
      }
      gzipped = await (decryptFn ?? _nativeDecrypt)(
        handle.payloadBytes,
        password,
        handle.manifest,
      );
    }

    final String envelopeText;
    try {
      final decompressed = gzip.decode(gzipped);
      envelopeText = utf8.decode(decompressed);
    } catch (_) {
      throw const BackupException(
        BackupErrorCode.invalidFormat,
        'Backup data is corrupted and cannot be decompressed.',
      );
    }

    final Map<String, dynamic> envelope;
    try {
      envelope = jsonDecode(envelopeText) as Map<String, dynamic>;
    } catch (_) {
      throw const BackupException(
        BackupErrorCode.invalidFormat,
        'Backup payload could not be parsed.',
      );
    }

    final rawData = envelope['data'];
    if (rawData is! Map<String, dynamic>) {
      throw const BackupException(
        BackupErrorCode.invalidFormat,
        'Backup payload is missing section data.',
      );
    }

    final expectedHash = (envelope['sha256'] as String? ?? '').toLowerCase();
    final actualHash = (await (sha256Fn ?? _nativeSha256)(
      Uint8List.fromList(utf8.encode(jsonEncode(rawData))),
    ))
        .toLowerCase();
    if (expectedHash.isEmpty || expectedHash != actualHash) {
      throw const BackupException(
        BackupErrorCode.checksumMismatch,
        'Backup integrity check failed. The file may be corrupted or modified.',
      );
    }
    return rawData;
  }

  /// Restores the selected [sections] from [handle] using [mode], reloading
  /// services and re-syncing native stores live.
  Future<BackupRestoreResult> restoreFromHandle(
    BackupFileHandle handle, {
    required Set<BackupSection> sections,
    required RestoreMode mode,
    String? password,
    Map<String, dynamic>? preDecodedData,
  }) async {
    await _ensureServicesReady();
    final data = preDecodedData ?? await decodeBackup(handle, password: password);
    final replace = mode == RestoreMode.replace;
    final restoredCounts = <BackupSection, int>{};
    final extensionsToReinstall = <BackupExtensionHint>[];
    var restoredTabs = false;

    if (sections.contains(BackupSection.bookmarks) && data['bookmarks'] is Map<String, dynamic>) {
      final raw = data['bookmarks'] as Map<String, dynamic>;
      final folders = (raw['folders'] as List<dynamic>? ?? const [])
          .whereType<Map<String, dynamic>>()
          .map(BookmarkFolder.fromJson)
          .toList();
      final bookmarks = (raw['bookmarks'] as List<dynamic>? ?? const [])
          .whereType<Map<String, dynamic>>()
          .map(BookmarkItem.fromJson)
          .where((b) => UrlHelper.isDisplayableWebUrl(b.url))
          .toList();
      restoredCounts[BackupSection.bookmarks] = await BookmarksService.instance.importBackup(
        folders: folders,
        bookmarks: bookmarks,
        replace: replace,
      );
    }

    if (sections.contains(BackupSection.quickLinks) && data['quickLinks'] is List<dynamic>) {
      final links = (data['quickLinks'] as List<dynamic>)
          .whereType<Map<String, dynamic>>()
          .map(QuickLink.fromJson)
          .where((q) => q.url.trim().isNotEmpty)
          .toList();
      restoredCounts[BackupSection.quickLinks] = await QuickLinksService.instance.importBackup(
        items: links,
        replace: replace,
      );
    }

    if (sections.contains(BackupSection.history) && data['history'] is List<dynamic>) {
      final items = (data['history'] as List<dynamic>)
          .whereType<Map<String, dynamic>>()
          .map(HistoryItem.fromJson)
          .where((h) => UrlHelper.isDisplayableWebUrl(h.url))
          .toList();
      restoredCounts[BackupSection.history] = await HistoryService.instance.importBackup(
        items: items,
        replace: replace,
      );
    }

    if (sections.contains(BackupSection.sitePermissions) &&
        data['sitePermissions'] is Map<String, dynamic>) {
      final rawPerms = data['sitePermissions'] as Map<String, dynamic>;
      final parsed = <String, Map<String, bool>>{};
      rawPerms.forEach((host, map) {
        if (map is Map<String, dynamic>) {
          parsed[host] = {
            for (final e in map.entries)
              if (e.value is bool) e.key: e.value as bool,
          };
        }
      });
      restoredCounts[BackupSection.sitePermissions] =
          await SitePermissionsService.instance.importBackup(
        permissions: parsed,
        replace: replace,
      );
    }

    if (sections.contains(BackupSection.tabs) && data['tabs'] is Map<String, dynamic>) {
      final raw = data['tabs'] as Map<String, dynamic>;
      final tabs = (raw['tabs'] as List<dynamic>? ?? const [])
          .whereType<Map<String, dynamic>>()
          .map(TabPersistenceRecord.fromJson)
          .where((t) => UrlHelper.isDisplayableWebUrl(t.url))
          .toList();
      final activeUrl = raw['activeTabUrl'] as String?;
      restoredCounts[BackupSection.tabs] = await TabPersistenceService.instance.importBackup(
        tabs: tabs,
        activeTabUrl: (activeUrl != null && UrlHelper.isDisplayableWebUrl(activeUrl))
            ? activeUrl
            : null,
        replace: replace,
      );
      restoredTabs = true;
    }

    if (sections.contains(BackupSection.settings) && data['settings'] is Map<String, dynamic>) {
      final s = data['settings'] as Map<String, dynamic>;
      var applied = 0;
      if (s['appearance'] is Map<String, dynamic>) {
        await AppearanceSettingsService.instance.importBackup(s['appearance'] as Map<String, dynamic>);
        applied++;
      }
      if (s['behavior'] is Map<String, dynamic>) {
        await BrowserBehaviorSettingsService.instance.importBackup(s['behavior'] as Map<String, dynamic>);
        applied++;
      }
      if (s['homepage'] is Map<String, dynamic>) {
        await HomepageSettingsService.instance.importBackup(s['homepage'] as Map<String, dynamic>);
        applied++;
      }
      if (s['searchEngine'] is Map<String, dynamic>) {
        await SearchEngineSettingsService.instance.importBackup(s['searchEngine'] as Map<String, dynamic>);
        applied++;
      }
      if (s['tabs'] is Map<String, dynamic>) {
        await TabSettingsService.instance.importBackup(s['tabs'] as Map<String, dynamic>);
        applied++;
      }
      if (s['dns'] is Map<String, dynamic>) {
        await DnsSettingsService.instance.importBackup(s['dns'] as Map<String, dynamic>);
        applied++;
      }
      if (s['downloads'] is Map<String, dynamic>) {
        await DownloadPreferencesService.instance.importBackup(s['downloads'] as Map<String, dynamic>);
        await DownloadService().setMaxConcurrentDownloads(DownloadPreferencesService.instance.maxConcurrent);
        applied++;
      }
      restoredCounts[BackupSection.settings] = applied;
    }

    if (sections.contains(BackupSection.downloads) && data['downloads'] is List<dynamic>) {
      final rows = (data['downloads'] as List<dynamic>)
          .whereType<Map<String, dynamic>>()
          .toList();
      try {
        final count = await _channel.invokeMethod<int>('importDownloadHistory', {
          'rows': rows,
          'replace': replace,
        });
        restoredCounts[BackupSection.downloads] = count ?? 0;
      } catch (e) {
        debugPrint('BackupService download history restore error: $e');
        restoredCounts[BackupSection.downloads] = 0;
      }
    }

    if (sections.contains(BackupSection.extensions) && data['extensions'] is Map<String, dynamic>) {
      final raw = data['extensions'] as Map<String, dynamic>;
      if (raw['prefs'] is Map<String, dynamic>) {
        try {
          await _channel.invokeMethod('importExtensionPrefs', {
            'prefs': raw['prefs'],
            'replace': replace,
          });
        } catch (_) {}
      }
      final savedExts = (raw['installed'] as List<dynamic>? ?? const [])
          .whereType<Map<String, dynamic>>()
          .map(BackupExtensionHint.fromJson)
          .where((e) => e.id.isNotEmpty)
          .toList();
      var installedIds = <String>{};
      try {
        await WebExtensionService.instance.refreshInstalled();
        installedIds = WebExtensionService.instance.installed
            .map((e) => e.id.toLowerCase())
            .toSet();
      } catch (_) {}
      for (final ext in savedExts) {
        if (!installedIds.contains(ext.id.toLowerCase())) {
          extensionsToReinstall.add(ext);
        }
      }
      restoredCounts[BackupSection.extensions] = savedExts.length;
    }

    // Re-apply force dark / preferred scheme after appearance + extension prefs restore.
    try {
      final mode = AppearanceSettingsService.instance.themeMode;
      final isDark = mode == ThemeMode.dark;
      await WebExtensionService.instance.setForceDark(
        enabled: isDark,
        preferredColorScheme: mode.name,
      );
    } catch (_) {}

    return BackupRestoreResult(
      restoredCounts: restoredCounts,
      extensionsToReinstall: extensionsToReinstall,
      restoredTabs: restoredTabs,
    );
  }

  Future<({Map<String, dynamic> data, Map<String, int> counts})> _collectSectionData(
    Set<BackupSection> sections,
  ) async {
    final data = <String, dynamic>{};
    final counts = <String, int>{};

    if (sections.contains(BackupSection.bookmarks)) {
      final bm = BookmarksService.instance.exportBackup();
      data[BackupSection.bookmarks.key] = bm;
      counts[BackupSection.bookmarks.key] = (bm['bookmarks'] as List).length;
      counts['bookmarkFolders'] = (bm['folders'] as List).length;
    }
    if (sections.contains(BackupSection.quickLinks)) {
      final links = QuickLinksService.instance.exportBackup();
      data[BackupSection.quickLinks.key] = links;
      counts[BackupSection.quickLinks.key] = links.length;
    }
    if (sections.contains(BackupSection.history)) {
      final hist = HistoryService.instance.exportBackup();
      data[BackupSection.history.key] = hist;
      counts[BackupSection.history.key] = hist.length;
    }
    if (sections.contains(BackupSection.sitePermissions)) {
      final perms = SitePermissionsService.instance.exportBackup();
      data[BackupSection.sitePermissions.key] = perms;
      counts[BackupSection.sitePermissions.key] = perms.length;
    }
    if (sections.contains(BackupSection.tabs)) {
      final tabs = await TabPersistenceService.instance.exportBackup();
      data[BackupSection.tabs.key] = tabs;
      counts[BackupSection.tabs.key] = (tabs['tabs'] as List).length;
    }
    if (sections.contains(BackupSection.settings)) {
      final settings = {
        'appearance': AppearanceSettingsService.instance.exportBackup(),
        'behavior': BrowserBehaviorSettingsService.instance.exportBackup(),
        'homepage': HomepageSettingsService.instance.exportBackup(),
        'searchEngine': SearchEngineSettingsService.instance.exportBackup(),
        'tabs': TabSettingsService.instance.exportBackup(),
        'dns': DnsSettingsService.instance.exportBackup(),
        'downloads': DownloadPreferencesService.instance.exportBackup(),
      };
      data[BackupSection.settings.key] = settings;
      counts[BackupSection.settings.key] = settings.length;
    }
    if (sections.contains(BackupSection.downloads)) {
      List<dynamic> rows = const [];
      try {
        rows = await _channel.invokeMethod<List<dynamic>>('exportDownloadHistory') ?? const [];
      } catch (_) {}
      data[BackupSection.downloads.key] = rows;
      counts[BackupSection.downloads.key] = rows.length;
    }
    if (sections.contains(BackupSection.extensions)) {
      Map<String, dynamic> prefs = const {};
      try {
        prefs = (await _channel.invokeMapMethod<String, dynamic>('exportExtensionPrefs')) ?? const {};
      } catch (_) {}
      final installed = <Map<String, dynamic>>[];
      try {
        await WebExtensionService.instance.refreshInstalled();
        for (final e in WebExtensionService.instance.installed) {
          if (e.id != 'media-sniffer@dab.browser') {
            installed.add(
              BackupExtensionHint(id: e.id, name: e.name, enabled: e.isEnabled).toJson(),
            );
          }
        }
      } catch (_) {}
      data[BackupSection.extensions.key] = {
        'prefs': prefs,
        'installed': installed,
      };
      counts[BackupSection.extensions.key] = installed.length;
    }

    return (data: data, counts: counts);
  }

  Future<String> _nativeSha256(Uint8List bytes) async {
    final hash = await _channel.invokeMethod<String>('backupSha256', {'bytes': bytes});
    if (hash == null || hash.isEmpty) {
      throw const BackupException(BackupErrorCode.ioError, 'Checksum calculation failed.');
    }
    return hash;
  }

  Future<BackupEncryptionEnvelope> _nativeEncrypt(Uint8List plaintext, String password) async {
    final res = await _channel.invokeMapMethod<String, dynamic>('backupEncrypt', {
      'plaintext': plaintext,
      'password': password,
    });
    if (res == null || res['ciphertext'] is! Uint8List) {
      throw const BackupException(BackupErrorCode.ioError, 'Backup encryption failed.');
    }
    return BackupEncryptionEnvelope(
      alg: res['alg'] as String? ?? 'PBKDF2WithHmacSHA256',
      iterations: (res['iterations'] as num?)?.toInt() ?? 120000,
      salt: res['salt'] as String? ?? '',
      iv: res['iv'] as String? ?? '',
      ciphertext: res['ciphertext'] as Uint8List,
    );
  }

  Future<Uint8List> _nativeDecrypt(
    Uint8List ciphertext,
    String password,
    BackupManifest manifest,
  ) async {
    final res = await _channel.invokeMapMethod<String, dynamic>('backupDecrypt', {
      'ciphertext': ciphertext,
      'password': password,
      'salt': manifest.kdfSalt ?? '',
      'iv': manifest.iv ?? '',
      'iterations': manifest.kdfIterations ?? 120000,
    });
    final status = res?['status'] as String? ?? 'error';
    if (status == 'ok' && res?['plaintext'] is Uint8List) {
      return res!['plaintext'] as Uint8List;
    }
    final err = res?['error'] as String? ?? '';
    if (err == 'WRONG_PASSWORD') {
      throw const BackupException(
        BackupErrorCode.wrongPassword,
        'Incorrect password or corrupted backup file.',
      );
    }
    throw BackupException(
      BackupErrorCode.ioError,
      err.isNotEmpty ? err : 'Could not decrypt backup file.',
    );
  }
}
