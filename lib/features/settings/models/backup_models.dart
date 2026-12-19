import 'dart:typed_data';

/// Selectable categories inside a `.dabbackup` archive.
enum BackupSection {
  bookmarks(
    key: 'bookmarks',
    title: 'Bookmarks & folders',
    description: 'Saved pages and custom bookmark folders',
    defaultSelected: true,
    isSensitive: false,
  ),
  quickLinks(
    key: 'quickLinks',
    title: 'Quick links',
    description: 'Custom shortcuts pinned on the start page',
    defaultSelected: true,
    isSensitive: false,
  ),
  settings(
    key: 'settings',
    title: 'Settings & preferences',
    description: 'Theme, toolbar, search engines, DNS, homepage, tabs and downloads',
    defaultSelected: true,
    isSensitive: false,
  ),
  tabs(
    key: 'tabs',
    title: 'Open tabs',
    description: 'Normal tab session (private tabs are never saved)',
    defaultSelected: true,
    isSensitive: false,
  ),
  downloads(
    key: 'downloads',
    title: 'Download history',
    description: 'Metadata and URLs only — downloaded files are excluded',
    defaultSelected: true,
    isSensitive: true,
  ),
  extensions(
    key: 'extensions',
    title: 'Extensions & preferences',
    description: 'Installed extension list and force-dark preferences',
    defaultSelected: true,
    isSensitive: false,
  ),
  history(
    key: 'history',
    title: 'Browsing history',
    description: 'Visited pages (up to 500 recent entries)',
    defaultSelected: false,
    isSensitive: true,
  ),
  sitePermissions(
    key: 'sitePermissions',
    title: 'Site permissions',
    description: 'Allowed camera, mic, location and notification sites',
    defaultSelected: false,
    isSensitive: true,
  );

  const BackupSection({
    required this.key,
    required this.title,
    required this.description,
    required this.defaultSelected,
    required this.isSensitive,
  });

  final String key;
  final String title;
  final String description;
  final bool defaultSelected;
  final bool isSensitive;

  static BackupSection? fromKey(String key) {
    for (final s in values) {
      if (s.key == key) return s;
    }
    return null;
  }

  static Set<BackupSection> get defaults =>
      values.where((s) => s.defaultSelected).toSet();
}

/// Strategy when restoring list/map categories onto existing local data.
enum RestoreMode {
  merge('Merge', 'Keep existing data and add missing items'),
  replace('Replace', 'Replace selected categories with the backup');

  const RestoreMode(this.label, this.description);
  final String label;
  final String description;
}

/// Error codes emitted by `.dabbackup` encoding, inspection, and restoration.
enum BackupErrorCode {
  invalidFormat,
  unsupportedVersion,
  wrongPassword,
  checksumMismatch,
  fileTooLarge,
  ioError,
}

class BackupException implements Exception {
  final BackupErrorCode code;
  final String message;

  const BackupException(this.code, this.message);

  @override
  String toString() => message;
}

/// Unencrypted metadata header stored at the front of a `.dabbackup` file so
/// the UI can display contents before prompting for a password.
class BackupManifest {
  final int schemaVersion;
  final String appVersion;
  final DateTime createdAt;
  final bool encrypted;
  final String? kdfAlg;
  final int? kdfIterations;
  final String? kdfSalt;
  final String? iv;
  final List<BackupSection> sections;
  final Map<String, int> counts;

  const BackupManifest({
    required this.schemaVersion,
    required this.appVersion,
    required this.createdAt,
    required this.encrypted,
    this.kdfAlg,
    this.kdfIterations,
    this.kdfSalt,
    this.iv,
    required this.sections,
    required this.counts,
  });

  Map<String, dynamic> toJson() => {
        'schemaVersion': schemaVersion,
        'appVersion': appVersion,
        'createdAt': createdAt.toUtc().toIso8601String(),
        'encrypted': encrypted,
        if (encrypted && kdfAlg != null)
          'kdf': {
            'alg': kdfAlg,
            'iterations': kdfIterations,
            'salt': kdfSalt,
          },
        if (encrypted && iv != null) 'iv': iv,
        'sections': sections.map((s) => s.key).toList(),
        'counts': counts,
      };

  factory BackupManifest.fromJson(Map<String, dynamic> json) {
    final rawSections = json['sections'] as List<dynamic>? ?? const [];
    final sections = <BackupSection>[];
    for (final s in rawSections) {
      if (s is String) {
        final parsed = BackupSection.fromKey(s);
        if (parsed != null && !sections.contains(parsed)) {
          sections.add(parsed);
        }
      }
    }
    final rawCounts = json['counts'] as Map<String, dynamic>? ?? const {};
    final counts = <String, int>{};
    rawCounts.forEach((k, v) {
      if (v is num) counts[k] = v.toInt();
    });
    final kdf = json['kdf'] as Map<String, dynamic>?;
    final rawCreated = json['createdAt'] as String?;
    return BackupManifest(
      schemaVersion: (json['schemaVersion'] as num?)?.toInt() ?? 0,
      appVersion: (json['appVersion'] as String?) ?? '',
      createdAt: (rawCreated != null ? DateTime.tryParse(rawCreated) : null) ??
          DateTime.fromMillisecondsSinceEpoch(0, isUtc: true),
      encrypted: json['encrypted'] as bool? ?? false,
      kdfAlg: kdf?['alg'] as String?,
      kdfIterations: (kdf?['iterations'] as num?)?.toInt(),
      kdfSalt: kdf?['salt'] as String?,
      iv: json['iv'] as String?,
      sections: sections,
      counts: counts,
    );
  }
}

/// In-memory handle to a picked `.dabbackup` file awaiting confirmation/restore.
class BackupFileHandle {
  final String fileName;
  final BackupManifest manifest;
  final Uint8List payloadBytes;

  const BackupFileHandle({
    required this.fileName,
    required this.manifest,
    required this.payloadBytes,
  });
}

/// Outcome of exporting a `.dabbackup` file via Android SAF.
class BackupExportResult {
  final bool saved;
  final bool cancelled;
  final String? fileName;
  final Uint8List? bytes;
  final int sizeBytes;
  final Map<String, int> counts;
  final String? error;

  const BackupExportResult({
    required this.saved,
    this.cancelled = false,
    this.fileName,
    this.bytes,
    this.sizeBytes = 0,
    this.counts = const {},
    this.error,
  });
}

/// Summary returned after restoring one or more sections from a backup.
class BackupRestoreResult {
  final Map<BackupSection, int> restoredCounts;
  final List<BackupExtensionHint> extensionsToReinstall;
  final bool restoredTabs;

  const BackupRestoreResult({
    required this.restoredCounts,
    this.extensionsToReinstall = const [],
    this.restoredTabs = false,
  });

  int get totalItems =>
      restoredCounts.values.fold(0, (sum, count) => sum + count);
}

/// Lightweight extension metadata stored inside a backup for reinstall prompts.
class BackupExtensionHint {
  final String id;
  final String name;
  final bool enabled;

  const BackupExtensionHint({
    required this.id,
    required this.name,
    this.enabled = true,
  });

  Map<String, dynamic> toJson() => {
        'id': id,
        'name': name,
        'enabled': enabled,
      };

  factory BackupExtensionHint.fromJson(Map<String, dynamic> json) =>
      BackupExtensionHint(
        id: (json['id'] as String? ?? '').trim(),
        name: (json['name'] as String? ?? '').trim(),
        enabled: json['enabled'] as bool? ?? true,
      );
}
