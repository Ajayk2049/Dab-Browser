import 'package:flutter/animation.dart';

class AppMotion {
  AppMotion._();

  // Base legacy tokens
  static const fast = Duration(milliseconds: 120);
  static const base = Duration(milliseconds: 200);
  static const slow = Duration(milliseconds: 320);

  // Semantic motion durations
  static const press = Duration(milliseconds: 70);
  static const release = Duration(milliseconds: 140);
  static const iconSwap = Duration(milliseconds: 130);
  /// Synced with native GeckoPlatformView.kt (`200L` ms).
  static const chrome = Duration(milliseconds: 200);
  /// Total entrance duration for staggered sheet lists (kept under 220 ms).
  static const popIn = Duration(milliseconds: 210);
  /// Per-item stagger step reference (capped to first 4 visible items).
  static const stagger = Duration(milliseconds: 25);
  static const int maxStaggerItems = 4;

  // Semantic curves
  static const easeOut = Cubic(0.22, 1, 0.36, 1);
  static const easeInOut = Cubic(0.65, 0, 0.35, 1);
  static const pressCurve = Curves.easeOutCubic;
  static const iconSwapCurve = Curves.easeOutCubic;
  /// Synced with native GeckoPlatformView.kt (`PathInterpolator(0.215f, 0.61f, 0.355f, 1.0f)`).
  static const chromeCurve = Curves.easeOutCubic;
  static const popInCurve = Curves.easeOutCubic;

  /// Material 3 Expressive spring — reserved for small tactile press release.
  static const spring = Cubic(0.34, 1.56, 0.64, 1);
}
