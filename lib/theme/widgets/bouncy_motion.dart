import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import '../../features/browser/utils/platform_view_rendering.dart';
import '../tokens/app_motion.dart';

bool _shouldSkipMotion(BuildContext context, {bool overGeckoView = false}) {
  if (MediaQuery.disableAnimationsOf(context)) return true;
  if (overGeckoView && !PlatformViewRendering.useHcpp) return true;
  return false;
}

/// Gesture-aware tactile press scale for buttons, toolbar icons, cards, and chips.
/// - Cancels press immediately if the pointer drags beyond [kTouchSlop] (scroll-safe).
/// - Short release (`AppMotion.release`, 140 ms) and subtle scale (`0.94–0.97`).
/// - Set [overshoot] to `false` on large surfaces (tab cards, menu rows) to avoid bounce wobble.
/// - Wrapped in [RepaintBoundary] and disabled on reduced motion or classic HC over GeckoView.
class BouncyTap extends StatefulWidget {
  final Widget child;
  final double pressedScale;
  final bool overshoot;
  final bool overGeckoView;

  const BouncyTap({
    super.key,
    required this.child,
    this.pressedScale = 0.95,
    this.overshoot = true,
    this.overGeckoView = false,
  });

  @override
  State<BouncyTap> createState() => _BouncyTapState();
}

class _BouncyTapState extends State<BouncyTap> {
  bool _pressed = false;
  Offset? _downPosition;

  void _setPressed(bool value) {
    if (_pressed == value) return;
    setState(() => _pressed = value);
  }

  void _onPointerDown(PointerDownEvent event) {
    _downPosition = event.position;
    _setPressed(true);
  }

  void _onPointerMove(PointerMoveEvent event) {
    final start = _downPosition;
    if (start == null || !_pressed) return;
    if ((event.position - start).distance > kTouchSlop) {
      _downPosition = null;
      _setPressed(false);
    }
  }

  void _clearPress([PointerEvent? _]) {
    _downPosition = null;
    _setPressed(false);
  }

  @override
  Widget build(BuildContext context) {
    if (_shouldSkipMotion(context, overGeckoView: widget.overGeckoView)) {
      return widget.child;
    }

    final releaseCurve = widget.overshoot ? AppMotion.spring : Curves.easeOutCubic;
    return RepaintBoundary(
      child: Listener(
        behavior: HitTestBehavior.translucent,
        onPointerDown: _onPointerDown,
        onPointerMove: _onPointerMove,
        onPointerUp: _clearPress,
        onPointerCancel: _clearPress,
        child: AnimatedScale(
          scale: _pressed ? widget.pressedScale : 1.0,
          duration: _pressed ? AppMotion.press : AppMotion.release,
          curve: _pressed ? AppMotion.pressCurve : releaseCurve,
          child: widget.child,
        ),
      ),
    );
  }
}

/// Provides a single shared [AnimationController] for staggered list entrances
/// without per-item timers. Total duration defaults to [AppMotion.popIn] (210 ms).
class StaggeredPopInScope extends StatefulWidget {
  final Widget child;
  final Duration duration;
  final bool overGeckoView;

  const StaggeredPopInScope({
    super.key,
    required this.child,
    this.duration = AppMotion.popIn,
    this.overGeckoView = false,
  });

  @override
  State<StaggeredPopInScope> createState() => _StaggeredPopInScopeState();
}

class _StaggeredPopInScopeState extends State<StaggeredPopInScope>
    with SingleTickerProviderStateMixin {
  late final AnimationController _controller;

  @override
  void initState() {
    super.initState();
    _controller = AnimationController(vsync: this, duration: widget.duration);
    _controller.forward();
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_shouldSkipMotion(context, overGeckoView: widget.overGeckoView)) {
      _controller.value = 1.0;
    }
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return _StaggeredPopInInherited(
      animation: _controller,
      overGeckoView: widget.overGeckoView,
      child: widget.child,
    );
  }
}

class _StaggeredPopInInherited extends InheritedWidget {
  final Animation<double> animation;
  final bool overGeckoView;

  const _StaggeredPopInInherited({
    required this.animation,
    required this.overGeckoView,
    required super.child,
  });

  static _StaggeredPopInInherited? maybeOf(BuildContext context) =>
      context.dependOnInheritedWidgetOfExactType<_StaggeredPopInInherited>();

  @override
  bool updateShouldNotify(_StaggeredPopInInherited oldWidget) =>
      animation != oldWidget.animation || overGeckoView != oldWidget.overGeckoView;
}

/// Staggered list item driven by an enclosing [StaggeredPopInScope].
/// Capped to [AppMotion.maxStaggerItems] (4); later items render immediately.
/// Uses composited [FadeTransition], [SlideTransition], and [ScaleTransition].
class StaggeredPopInItem extends StatelessWidget {
  final int index;
  final Widget child;
  final double beginScale;
  final double beginOffsetY;

  const StaggeredPopInItem({
    super.key,
    required this.index,
    required this.child,
    this.beginScale = 0.96,
    this.beginOffsetY = 0.12,
  });

  @override
  Widget build(BuildContext context) {
    if (index >= AppMotion.maxStaggerItems) return child;
    final scope = _StaggeredPopInInherited.maybeOf(context);
    if (scope == null || _shouldSkipMotion(context, overGeckoView: scope.overGeckoView)) {
      return child;
    }

    final start = (index * 0.12).clamp(0.0, 0.5);
    final end = (start + 0.62).clamp(start + 0.1, 1.0);
    final curved = CurvedAnimation(
      parent: scope.animation,
      curve: Interval(start, end, curve: AppMotion.popInCurve),
    );
    final fade = CurvedAnimation(
      parent: scope.animation,
      curve: Interval(start, (start + 0.45).clamp(start + 0.1, 1.0), curve: Curves.easeOut),
    );

    return FadeTransition(
      opacity: fade,
      child: SlideTransition(
        position: Tween<Offset>(
          begin: Offset(0, beginOffsetY),
          end: Offset.zero,
        ).animate(curved),
        child: ScaleTransition(
          scale: Tween<double>(begin: beginScale, end: 1.0).animate(curved),
          child: child,
        ),
      ),
    );
  }
}

/// One-shot composited entrance (no timers) for standalone cards or sheets.
class BouncyPopIn extends StatefulWidget {
  final Widget child;
  final Duration duration;
  final double beginOffsetY;
  final double beginScale;
  final bool overGeckoView;

  const BouncyPopIn({
    super.key,
    required this.child,
    this.duration = AppMotion.popIn,
    this.beginOffsetY = 0.12,
    this.beginScale = 0.96,
    this.overGeckoView = false,
  });

  @override
  State<BouncyPopIn> createState() => _BouncyPopInState();
}

class _BouncyPopInState extends State<BouncyPopIn>
    with SingleTickerProviderStateMixin {
  late final AnimationController _controller;
  late final Animation<double> _motion;
  late final Animation<double> _fade;

  @override
  void initState() {
    super.initState();
    _controller = AnimationController(vsync: this, duration: widget.duration);
    _motion = CurvedAnimation(parent: _controller, curve: AppMotion.popInCurve);
    _fade = CurvedAnimation(
      parent: _controller,
      curve: const Interval(0.0, 0.7, curve: Curves.easeOut),
    );
    _controller.forward();
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_shouldSkipMotion(context, overGeckoView: widget.overGeckoView)) {
      _controller.value = 1.0;
    }
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return FadeTransition(
      opacity: _fade,
      child: SlideTransition(
        position: Tween<Offset>(
          begin: Offset(0, widget.beginOffsetY),
          end: Offset.zero,
        ).animate(_motion),
        child: ScaleTransition(
          scale: Tween<double>(begin: widget.beginScale, end: 1.0).animate(_motion),
          child: widget.child,
        ),
      ),
    );
  }
}

/// Crisp tab counter swap using [AppMotion.iconSwap] (130 ms) and [AppMotion.iconSwapCurve].
class AnimatedTabCount extends StatelessWidget {
  final int count;
  final TextStyle style;
  final TextAlign? textAlign;
  final bool overGeckoView;

  const AnimatedTabCount({
    super.key,
    required this.count,
    required this.style,
    this.textAlign,
    this.overGeckoView = false,
  });

  @override
  Widget build(BuildContext context) {
    if (_shouldSkipMotion(context, overGeckoView: overGeckoView)) {
      return Text('$count', textAlign: textAlign, style: style);
    }

    return AnimatedSwitcher(
      duration: AppMotion.iconSwap,
      switchInCurve: AppMotion.iconSwapCurve,
      switchOutCurve: Curves.easeInCubic,
      transitionBuilder: (child, animation) => FadeTransition(
        opacity: animation,
        child: ScaleTransition(
          scale: Tween<double>(begin: 0.80, end: 1.0).animate(animation),
          child: child,
        ),
      ),
      child: Text(
        '$count',
        key: ValueKey<int>(count),
        textAlign: textAlign,
        style: style,
      ),
    );
  }
}
