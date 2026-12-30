import 'dart:convert';
import 'package:flutter/foundation.dart';
import '../../browser/utils/storage_persistence_helper.dart';

/// How long inactive tabs are kept before automatic cleanup.
enum TabAutoClosePeriod {
  never,
  days3,
  days7,
  days15,
  days30;

  int? get days {
    switch (this) {
      case TabAutoClosePeriod.never:
        return null;
      case TabAutoClosePeriod.days3:
        return 3;
      case TabAutoClosePeriod.days7:
        return 7;
      case TabAutoClosePeriod.days15:
        return 15;
      case TabAutoClosePeriod.days30:
        return 30;
    }
  }

  String get label {
    switch (this) {
      case TabAutoClosePeriod.never:
        return 'Never';
      case TabAutoClosePeriod.days3:
        return 'After 3 days';
      case TabAutoClosePeriod.days7:
        return 'After 7 days';
      case TabAutoClosePeriod.days15:
        return 'After 15 days';
      case TabAutoClosePeriod.days30:
        return 'After 30 days';
    }
  }
}

/// What happens when the user chooses "Open in new tab" on a link or media.
enum OpenInNewTabBehavior {
  switchToTab,
  openInBackground;

  String get label {
    switch (this) {
      case OpenInNewTabBehavior.switchToTab:
        return 'Switch to new tab';
      case OpenInNewTabBehavior.openInBackground:
        return 'Open in background';
    }
  }

  String get subtitle {
    switch (this) {
      case OpenInNewTabBehavior.switchToTab:
        return 'Immediately jump to the new tab';
      case OpenInNewTabBehavior.openInBackground:
        return 'Stay on this page and show a Switch prompt';
    }
  }
}

/// User preferences model for tab management.
/// Complies with rules.md §13, §29.2 (< 200 lines).
class TabSettingsModel {
  final TabAutoClosePeriod autoClosePeriod;
  final OpenInNewTabBehavior openInNewTabBehavior;

  const TabSettingsModel({
    this.autoClosePeriod = TabAutoClosePeriod.never,
    this.openInNewTabBehavior = OpenInNewTabBehavior.switchToTab,
  });

  TabSettingsModel copyWith({
    TabAutoClosePeriod? autoClosePeriod,
    OpenInNewTabBehavior? openInNewTabBehavior,
  }) {
    return TabSettingsModel(
      autoClosePeriod: autoClosePeriod ?? this.autoClosePeriod,
      openInNewTabBehavior: openInNewTabBehavior ?? this.openInNewTabBehavior,
    );
  }

  Map<String, dynamic> toJson() => {
        'autoClosePeriod': autoClosePeriod.name,
        'openInNewTabBehavior': openInNewTabBehavior.name,
      };

  factory TabSettingsModel.fromJson(Map<String, dynamic> json) {
    final raw = json['autoClosePeriod'] as String?;
    final period = TabAutoClosePeriod.values.firstWhere(
      (p) => p.name == raw,
      orElse: () => TabAutoClosePeriod.never,
    );
    final rawBehavior = json['openInNewTabBehavior'] as String?;
    final behavior = OpenInNewTabBehavior.values.firstWhere(
      (b) => b.name == rawBehavior,
      orElse: () => OpenInNewTabBehavior.switchToTab,
    );
    return TabSettingsModel(
      autoClosePeriod: period,
      openInNewTabBehavior: behavior,
    );
  }
}

/// Persistent service managing tab preferences.
class TabSettingsService extends ChangeNotifier {
  static final TabSettingsService instance = TabSettingsService._internal();

  TabSettingsService._internal();

  static const String _fileName = 'tab_settings.json';
  TabSettingsModel _settings = const TabSettingsModel();
  Future<void>? _initFuture;

  TabSettingsModel get settings => _settings;

  Future<void> init() => _initFuture ??= _performInit();

  Future<void> _performInit() async {
    try {
      final content = await StoragePersistenceHelper.readData(_fileName);
      if (content != null && content.trim().isNotEmpty) {
        final decoded = jsonDecode(content) as Map<String, dynamic>;
        _settings = TabSettingsModel.fromJson(decoded);
        notifyListeners();
      }
    } catch (e) {
      debugPrint('TabSettingsService.init error: $e');
    }
  }

  Future<void> updateSettings(TabSettingsModel Function(TabSettingsModel current) updater) async {
    _settings = updater(_settings);
    notifyListeners();
    try {
      final data = jsonEncode(_settings.toJson());
      await StoragePersistenceHelper.writeData(_fileName, data);
    } catch (e) {
      debugPrint('TabSettingsService.updateSettings error: $e');
    }
  }

  Map<String, dynamic> exportBackup() => _settings.toJson();

  Future<void> importBackup(Map<String, dynamic> json) async {
    _initFuture = Future<void>.value();
    await updateSettings((_) => TabSettingsModel.fromJson(json));
  }
}
