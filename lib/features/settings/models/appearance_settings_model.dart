import 'package:flutter/material.dart';

/// Preferred vertical placement of the unified mobile browser toolbar.
enum ToolbarPosition {
  bottom('Bottom', 'Easy one-handed reach at the bottom of the screen'),
  top('Top', 'Classic placement at the top of the screen');

  const ToolbarPosition(this.label, this.description);
  final String label;
  final String description;
}

/// User preferences model for theme mode, text zoom factor, and toolbar position.
/// Complies with rules.md §13, §29.2 (< 200 lines).
class AppearanceSettingsModel {
  final ThemeMode themeMode;
  final int textZoomPercent;
  final ToolbarPosition toolbarPosition;

  const AppearanceSettingsModel({
    this.themeMode = ThemeMode.system,
    this.textZoomPercent = 100,
    this.toolbarPosition = ToolbarPosition.bottom,
  });

  double get fontSizeFactor => textZoomPercent / 100.0;

  String get themeModeName {
    switch (themeMode) {
      case ThemeMode.system:
        return 'Follow system';
      case ThemeMode.dark:
        return 'Dark mode';
      case ThemeMode.light:
        return 'Light mode';
    }
  }

  AppearanceSettingsModel copyWith({
    ThemeMode? themeMode,
    int? textZoomPercent,
    ToolbarPosition? toolbarPosition,
  }) {
    return AppearanceSettingsModel(
      themeMode: themeMode ?? this.themeMode,
      textZoomPercent: textZoomPercent ?? this.textZoomPercent,
      toolbarPosition: toolbarPosition ?? this.toolbarPosition,
    );
  }

  Map<String, dynamic> toJson() => {
        'themeMode': themeMode.name,
        'textZoomPercent': textZoomPercent,
        'toolbarPosition': toolbarPosition.name,
      };

  factory AppearanceSettingsModel.fromJson(Map<String, dynamic> json) {
    final modeStr = json['themeMode'] as String? ?? 'system';
    final mode = ThemeMode.values.firstWhere(
      (m) => m.name == modeStr,
      orElse: () => ThemeMode.system,
    );
    final posStr = json['toolbarPosition'] as String? ?? 'bottom';
    final position = ToolbarPosition.values.firstWhere(
      (p) => p.name == posStr,
      orElse: () => ToolbarPosition.bottom,
    );
    final zoom = (json['textZoomPercent'] as num?)?.toInt() ?? 100;
    return AppearanceSettingsModel(
      themeMode: mode,
      textZoomPercent: zoom.clamp(50, 200),
      toolbarPosition: position,
    );
  }
}
