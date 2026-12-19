import 'dart:convert';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import '../../browser/utils/storage_persistence_helper.dart';
import '../models/appearance_settings_model.dart';

/// Persistent service managing appearance and font zoom settings.
/// Complies with rules.md §13, §29.2 (< 250 lines).
class AppearanceSettingsService extends ChangeNotifier {
  static final AppearanceSettingsService instance = AppearanceSettingsService._internal();

  AppearanceSettingsService._internal();

  static const String _fileName = 'appearance_settings.json';
  static const MethodChannel _nativeThemeChannel = MethodChannel('com.dab/downloader');
  AppearanceSettingsModel _settings = const AppearanceSettingsModel();
  bool _isInitialized = false;

  AppearanceSettingsModel get settings => _settings;
  ThemeMode get themeMode => _settings.themeMode;
  int get textZoomPercent => _settings.textZoomPercent;
  double get fontSizeFactor => _settings.fontSizeFactor;
  ToolbarPosition get toolbarPosition => _settings.toolbarPosition;

  /// Callback registered by Gecko runtime / browser session to update text zoom live.
  static void Function(double factor)? onFontSizeFactorChanged;

  Future<void> init() async {
    if (_isInitialized) return;
    _isInitialized = true;
    try {
      final content = await StoragePersistenceHelper.readData(_fileName);
      if (content != null && content.trim().isNotEmpty) {
        final decoded = jsonDecode(content) as Map<String, dynamic>;
        _settings = AppearanceSettingsModel.fromJson(decoded);
        notifyListeners();
      }
    } catch (e) {
      debugPrint('AppearanceSettingsService.init error: $e');
    }
    // Android needs the saved choice for the launcher icon + launch splash,
    // which are resolved natively before Flutter starts next time.
    await _syncNativeTheme(_settings.themeMode);
  }

  Future<void> setThemeMode(ThemeMode mode) async {
    if (_settings.themeMode == mode) return;
    _settings = _settings.copyWith(themeMode: mode);
    notifyListeners();
    await _syncNativeTheme(mode);
    await _persist();
  }

  Future<void> _syncNativeTheme(ThemeMode mode) async {
    try {
      await _nativeThemeChannel.invokeMethod('setAppThemeMode', {'mode': mode.name});
    } catch (e) {
      debugPrint('AppearanceSettingsService._syncNativeTheme error: $e');
    }
  }

  Future<void> setTextZoomPercent(int percent) async {
    final clamped = percent.clamp(50, 200);
    if (_settings.textZoomPercent == clamped) return;
    _settings = _settings.copyWith(textZoomPercent: clamped);
    notifyListeners();
    onFontSizeFactorChanged?.call(_settings.fontSizeFactor);
    await _persist();
  }

  Future<void> setToolbarPosition(ToolbarPosition position) async {
    if (_settings.toolbarPosition == position) return;
    _settings = _settings.copyWith(toolbarPosition: position);
    notifyListeners();
    await _persist();
  }

  Map<String, dynamic> exportBackup() => _settings.toJson();

  Future<void> importBackup(Map<String, dynamic> json) async {
    _isInitialized = true;
    _settings = AppearanceSettingsModel.fromJson(json);
    notifyListeners();
    await _syncNativeTheme(_settings.themeMode);
    onFontSizeFactorChanged?.call(_settings.fontSizeFactor);
    await _persist();
  }

  Future<void> _persist() async {
    try {
      final data = jsonEncode(_settings.toJson());
      await StoragePersistenceHelper.writeData(_fileName, data);
    } catch (e) {
      debugPrint('AppearanceSettingsService._persist error: $e');
    }
  }
}

