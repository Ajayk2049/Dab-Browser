import 'package:flutter/material.dart';

/// Drives a single staggered entrance animation for an onboarding step.
/// Respects reduced-motion accessibility settings automatically.
class OnboardingStepMotion extends StatefulWidget {
  final Duration duration;
  final bool animate;
  final Widget Function(BuildContext context, Animation<double> animation) builder;

  const OnboardingStepMotion({
    super.key,
    this.duration = const Duration(milliseconds: 720),
    this.animate = true,
    required this.builder,
  });

  @override
  State<OnboardingStepMotion> createState() => _OnboardingStepMotionState();
}

class _OnboardingStepMotionState extends State<OnboardingStepMotion>
    with SingleTickerProviderStateMixin {
  late final AnimationController _controller;

  @override
  void initState() {
    super.initState();
    _controller = AnimationController(
      vsync: this,
      duration: widget.duration,
      value: widget.animate ? 0.0 : 1.0,
    );
    if (widget.animate) {
      _controller.forward();
    }
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (MediaQuery.disableAnimationsOf(context)) {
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
    return widget.builder(context, _controller);
  }
}

/// Staggered fade + slide + bouncy scale reveal driven by a parent animation.
class BouncyReveal extends StatelessWidget {
  final Animation<double> animation;
  final double start;
  final double end;
  final double offsetY;
  final double beginScale;
  final Curve curve;
  final Widget child;

  const BouncyReveal({
    super.key,
    required this.animation,
    required this.start,
    required this.end,
    this.offsetY = 22.0,
    this.beginScale = 0.88,
    this.curve = Curves.easeOutBack,
    required this.child,
  });

  @override
  Widget build(BuildContext context) {
    final fadeEnd = (start + (end - start) * 0.65).clamp(start + 0.01, 1.0);
    final motion = CurvedAnimation(
      parent: animation,
      curve: Interval(start.clamp(0.0, 0.99), end.clamp(0.01, 1.0), curve: curve),
    );
    final fade = CurvedAnimation(
      parent: animation,
      curve: Interval(start.clamp(0.0, 0.99), fadeEnd, curve: Curves.easeOut),
    );

    return AnimatedBuilder(
      animation: animation,
      child: child,
      builder: (context, child) {
        final t = motion.value;
        final dy = (1.0 - t) * offsetY;
        final scale = beginScale + (1.0 - beginScale) * t;
        return Opacity(
          opacity: fade.value.clamp(0.0, 1.0),
          child: Transform.translate(
            offset: Offset(0, dy),
            child: Transform.scale(scale: scale, child: child),
          ),
        );
      },
    );
  }
}

/// Playful per-character bouncy drop/pop title for the Welcome screen.
class BouncyLetterTitle extends StatelessWidget {
  final Animation<double> animation;
  final String text;
  final TextStyle style;
  final double start;
  final double end;

  const BouncyLetterTitle({
    super.key,
    required this.animation,
    required this.text,
    required this.style,
    this.start = 0.10,
    this.end = 0.62,
  });

  @override
  Widget build(BuildContext context) {
    final chars = text.split('');
    final span = (end - start).clamp(0.05, 1.0);
    final step = chars.length <= 1 ? 0.0 : (span * 0.52) / (chars.length - 1);
    final letterWindow = span * 0.48;

    return Semantics(
      label: text,
      header: true,
      excludeSemantics: true,
      child: Wrap(
        alignment: WrapAlignment.center,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: [
          for (var i = 0; i < chars.length; i++)
            _BouncyChar(
              animation: animation,
              char: chars[i],
              style: style,
              start: (start + step * i).clamp(0.0, 0.95),
              end: (start + step * i + letterWindow).clamp(0.05, 1.0),
            ),
        ],
      ),
    );
  }
}

class _BouncyChar extends StatelessWidget {
  final Animation<double> animation;
  final String char;
  final TextStyle style;
  final double start;
  final double end;

  const _BouncyChar({
    required this.animation,
    required this.char,
    required this.style,
    required this.start,
    required this.end,
  });

  @override
  Widget build(BuildContext context) {
    final bounce = CurvedAnimation(
      parent: animation,
      curve: Interval(start, end, curve: Curves.easeOutBack),
    );
    final fade = CurvedAnimation(
      parent: animation,
      curve: Interval(start, (start + (end - start) * 0.55).clamp(start + 0.01, 1.0), curve: Curves.easeOut),
    );

    return AnimatedBuilder(
      animation: animation,
      builder: (context, _) {
        final t = bounce.value;
        return Opacity(
          opacity: fade.value.clamp(0.0, 1.0),
          child: Transform.translate(
            offset: Offset(0, (1.0 - t) * 18.0),
            child: Transform.scale(
              scale: 0.68 + 0.32 * t,
              child: Text(char, style: style),
            ),
          ),
        );
      },
    );
  }
}

/// Subtle spring press feedback for primary buttons and interactive cards.
class BouncyPress extends StatefulWidget {
  final Widget child;
  final double pressedScale;

  const BouncyPress({
    super.key,
    required this.child,
    this.pressedScale = 0.96,
  });

  @override
  State<BouncyPress> createState() => _BouncyPressState();
}

class _BouncyPressState extends State<BouncyPress> {
  bool _pressed = false;

  void _setPressed(bool value) {
    if (_pressed == value) return;
    setState(() => _pressed = value);
  }

  @override
  Widget build(BuildContext context) {
    final disable = MediaQuery.disableAnimationsOf(context);
    return Listener(
      onPointerDown: (_) => _setPressed(true),
      onPointerUp: (_) => _setPressed(false),
      onPointerCancel: (_) => _setPressed(false),
      child: AnimatedScale(
        scale: (_pressed && !disable) ? widget.pressedScale : 1.0,
        duration: const Duration(milliseconds: 140),
        curve: _pressed ? Curves.easeOutCubic : Curves.easeOutBack,
        child: widget.child,
      ),
    );
  }
}
