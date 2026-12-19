import 'package:flutter/material.dart';
import 'package:phosphoricons_flutter/phosphoricons_flutter.dart';
import 'onboarding_animations.dart';
import 'onboarding_components.dart';

/// Receives the chosen mode plus the global centre of the tapped option icon so
/// the parent can expand the new theme out of that exact spot.
typedef ThemeModeSelected = void Function(ThemeMode mode, Offset origin);

/// Step 5 of 6: choose the app theme (System default, Light or Dark).
class ThemeChoiceStepView extends StatelessWidget {
  final bool isDark;
  final ThemeMode selectedMode;
  final ThemeModeSelected onSelectMode;
  final VoidCallback onContinue;
  final VoidCallback? onBack;
  final bool animateIntro;

  const ThemeChoiceStepView({
    super.key,
    required this.isDark,
    required this.selectedMode,
    required this.onSelectMode,
    required this.onContinue,
    this.onBack,
    this.animateIntro = true,
  });

  static const _options = [ThemeMode.system, ThemeMode.light, ThemeMode.dark];

  @override
  Widget build(BuildContext context) {
    final fg = isDark ? Colors.white : const Color(0xFF0F172A);
    final muted = isDark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);

    return OnboardingStepMotion(
      animate: animateIntro,
      builder: (context, anim) => Column(
        children: [
          OnboardingHeaderBar(title: 'Theme', isDark: isDark, onBack: onBack),
          Expanded(
            child: SingleChildScrollView(
              padding: const EdgeInsets.fromLTRB(24, 14, 24, 12),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  BouncyReveal(
                    animation: anim,
                    start: 0.00,
                    end: 0.36,
                    offsetY: 12,
                    beginScale: 0.96,
                    child: Text(
                      'STEP 5 OF 6',
                      style: TextStyle(
                        fontSize: 11.5,
                        fontWeight: FontWeight.w700,
                        letterSpacing: 0.9,
                        color: muted,
                      ),
                    ),
                  ),
                  const SizedBox(height: 12),
                  BouncyReveal(
                    animation: anim,
                    start: 0.08,
                    end: 0.48,
                    offsetY: 18,
                    beginScale: 0.94,
                    child: Text(
                      'Choose your look',
                      style: TextStyle(fontSize: 25, fontWeight: FontWeight.w700, color: fg),
                    ),
                  ),
                  const SizedBox(height: 8),
                  BouncyReveal(
                    animation: anim,
                    start: 0.14,
                    end: 0.54,
                    offsetY: 14,
                    beginScale: 0.96,
                    child: Text(
                      'Pick how Dab looks. Tap an option to preview it instantly.',
                      style: TextStyle(fontSize: 13.5, height: 1.4, color: muted),
                    ),
                  ),
                  const SizedBox(height: 18),
                  BouncyReveal(
                    animation: anim,
                    start: 0.18,
                    end: 0.60,
                    offsetY: 16,
                    beginScale: 0.94,
                    child: _ThemeStage(selectedMode: selectedMode),
                  ),
                  const SizedBox(height: 18),
                  BouncyReveal(
                    animation: anim,
                    start: 0.28,
                    end: 0.72,
                    offsetY: 18,
                    beginScale: 0.95,
                    child: IntrinsicHeight(
                      child: Row(
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: [
                          for (var i = 0; i < _options.length; i++) ...[
                            if (i > 0) const SizedBox(width: 10),
                            Expanded(
                              child: _ThemeOptionCard(
                                key: ValueKey('theme_option_${_options[i].name}'),
                                mode: _options[i],
                                isSelected: selectedMode == _options[i],
                                isDark: isDark,
                                onTap: onSelectMode,
                              ),
                            ),
                          ],
                        ],
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
          Padding(
            padding: const EdgeInsets.fromLTRB(24, 8, 24, 14),
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                BouncyReveal(
                  animation: anim,
                  start: 0.52,
                  end: 0.88,
                  offsetY: 12,
                  beginScale: 0.92,
                  child: OnboardingPageIndicator(count: 6, currentPage: 4, isDark: isDark),
                ),
                const SizedBox(height: 12),
                BouncyReveal(
                  animation: anim,
                  start: 0.56,
                  end: 0.94,
                  offsetY: 16,
                  beginScale: 0.94,
                  child: BouncyPress(
                    child: SizedBox(
                      width: double.infinity,
                      height: 52,
                      child: FilledButton(
                        onPressed: onContinue,
                        style: FilledButton.styleFrom(
                          backgroundColor: isDark ? Colors.white : const Color(0xFF0F172A),
                          foregroundColor: isDark ? const Color(0xFF0C0E14) : Colors.white,
                          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16)),
                        ),
                        child: const Text(
                          'Apply & continue',
                          style: TextStyle(fontSize: 15, fontWeight: FontWeight.w700),
                        ),
                      ),
                    ),
                  ),
                ),
                const SizedBox(height: 10),
                BouncyReveal(
                  animation: anim,
                  start: 0.64,
                  end: 1.00,
                  offsetY: 12,
                  beginScale: 0.96,
                  child: Center(
                    child: Text(
                      'You can change this later in Settings › Theme.',
                      textAlign: TextAlign.center,
                      style: TextStyle(fontSize: 12, color: muted),
                    ),
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

/// Top illustration: a monochrome sun/moon/system medallion whose backdrop and
/// scene cross-morph whenever a different theme is chosen.
class _ThemeStage extends StatelessWidget {
  final ThemeMode selectedMode;

  const _ThemeStage({required this.selectedMode});

  @override
  Widget build(BuildContext context) {
    final visuals = _ModeVisuals.of(selectedMode);
    final reduceMotion = MediaQuery.disableAnimationsOf(context);
    final duration = reduceMotion ? Duration.zero : const Duration(milliseconds: 420);

    return AnimatedContainer(
      duration: duration,
      curve: Curves.easeOutCubic,
      height: 196,
      width: double.infinity,
      clipBehavior: Clip.antiAlias,
      decoration: BoxDecoration(
        borderRadius: BorderRadius.circular(28),
        border: Border.all(color: visuals.stageBorder, width: 1.2),
        gradient: LinearGradient(
          begin: Alignment.topLeft,
          end: Alignment.bottomRight,
          colors: visuals.stageColors,
          stops: visuals.stageStops,
        ),
      ),
      child: AnimatedSwitcher(
        duration: duration,
        switchInCurve: Curves.easeOutCubic,
        switchOutCurve: Curves.easeInCubic,
        transitionBuilder: (child, animation) {
          final scale = Tween<double>(begin: 0.84, end: 1.0).animate(
            CurvedAnimation(parent: animation, curve: Curves.easeOutBack),
          );
          return FadeTransition(
            opacity: animation,
            child: ScaleTransition(scale: scale, child: child),
          );
        },
        child: _StageScene(key: ValueKey(selectedMode), mode: selectedMode),
      ),
    );
  }
}

class _StageScene extends StatelessWidget {
  final ThemeMode mode;

  const _StageScene({super.key, required this.mode});

  @override
  Widget build(BuildContext context) {
    final visuals = _ModeVisuals.of(mode);

    return Stack(
      fit: StackFit.expand,
      children: [
        Positioned(
          left: -28,
          top: -34,
          child: _StageRing(size: 126, color: Colors.white.withValues(alpha: 0.22)),
        ),
        Positioned(
          right: -22,
          bottom: 10,
          child: _StageRing(size: 104, color: Colors.white.withValues(alpha: 0.16)),
        ),
        Positioned(
          left: 34,
          top: 36,
          child: Icon(visuals.decorLeft, size: 19, color: visuals.decorColor),
        ),
        Positioned(
          right: 36,
          top: 32,
          child: Icon(visuals.decorRight, size: 21, color: visuals.decorColor),
        ),
        Align(
          alignment: const Alignment(0, -0.16),
          child: Container(
            width: 124,
            height: 124,
            decoration: BoxDecoration(
              shape: BoxShape.circle,
              color: Colors.white.withValues(alpha: 0.14),
              border: Border.all(color: Colors.white.withValues(alpha: 0.24), width: 1.2),
            ),
            alignment: Alignment.center,
            child: Container(
              width: 90,
              height: 90,
              decoration: BoxDecoration(
                shape: BoxShape.circle,
                gradient: LinearGradient(
                  begin: Alignment.topLeft,
                  end: Alignment.bottomRight,
                  colors: visuals.orbFill,
                ),
                border: Border.all(color: Colors.white.withValues(alpha: 0.35), width: 1.2),
                boxShadow: [
                  BoxShadow(
                    color: Colors.black.withValues(alpha: 0.22),
                    blurRadius: 20,
                    offset: const Offset(0, 10),
                  ),
                ],
              ),
              alignment: Alignment.center,
              child: Icon(visuals.icon, size: 44, color: visuals.iconColor),
            ),
          ),
        ),
        Positioned(
          left: 0,
          right: 0,
          bottom: 14,
          child: Center(
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
              decoration: BoxDecoration(
                color: const Color(0x59000000),
                borderRadius: BorderRadius.circular(999),
              ),
              child: Text(
                visuals.stageCaption,
                style: const TextStyle(
                  fontSize: 11.5,
                  fontWeight: FontWeight.w600,
                  color: Color(0xE6FFFFFF),
                ),
              ),
            ),
          ),
        ),
      ],
    );
  }
}

class _StageRing extends StatelessWidget {
  final double size;
  final Color color;

  const _StageRing({required this.size, required this.color});

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      width: size,
      height: size,
      child: DecoratedBox(
        decoration: BoxDecoration(
          shape: BoxShape.circle,
          border: Border.all(color: color, width: 1.4),
        ),
      ),
    );
  }
}

/// Compact vertical option card: small icon orb on top, text below.
class _ThemeOptionCard extends StatefulWidget {
  final ThemeMode mode;
  final bool isSelected;
  final bool isDark;
  final ThemeModeSelected onTap;

  const _ThemeOptionCard({
    super.key,
    required this.mode,
    required this.isSelected,
    required this.isDark,
    required this.onTap,
  });

  @override
  State<_ThemeOptionCard> createState() => _ThemeOptionCardState();
}

class _ThemeOptionCardState extends State<_ThemeOptionCard> {
  final GlobalKey _orbKey = GlobalKey();

  void _handleTap() {
    final box = _orbKey.currentContext?.findRenderObject() as RenderBox?;
    final origin = box != null ? box.localToGlobal(box.size.center(Offset.zero)) : Offset.zero;
    widget.onTap(widget.mode, origin);
  }

  @override
  Widget build(BuildContext context) {
    final visuals = _ModeVisuals.of(widget.mode);
    final isDark = widget.isDark;
    final isSelected = widget.isSelected;
    final fg = isDark ? Colors.white : const Color(0xFF0F172A);
    final muted = isDark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);
    final cardBg = isDark ? const Color(0xFF131722) : Colors.white;
    final border = isDark ? const Color(0xFF272E3F) : const Color(0xFFE2E8F0);
    final selectedBg = Color.alphaBlend(
      fg.withValues(alpha: isDark ? 0.10 : 0.05),
      cardBg,
    );
    final reduceMotion = MediaQuery.disableAnimationsOf(context);
    final duration = reduceMotion ? Duration.zero : const Duration(milliseconds: 240);

    return Semantics(
      button: true,
      selected: isSelected,
      label: '${visuals.label} theme',
      child: BouncyPress(
        pressedScale: 0.96,
        child: Material(
          color: Colors.transparent,
          child: InkWell(
            onTap: _handleTap,
            borderRadius: BorderRadius.circular(20),
            child: AnimatedContainer(
              duration: duration,
              curve: Curves.easeOutCubic,
              padding: const EdgeInsets.fromLTRB(6, 11, 6, 9),
              decoration: BoxDecoration(
                color: isSelected ? selectedBg : cardBg,
                borderRadius: BorderRadius.circular(20),
                border: Border.all(
                  color: isSelected ? fg : border,
                  width: isSelected ? 1.6 : 1.1,
                ),
                boxShadow: isSelected
                    ? [
                        BoxShadow(
                          color: fg.withValues(alpha: isDark ? 0.18 : 0.10),
                          blurRadius: 14,
                          offset: const Offset(0, 6),
                        ),
                      ]
                    : const [],
              ),
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  _ThemeOrb(
                    key: _orbKey,
                    mode: widget.mode,
                    isDark: isDark,
                    isSelected: isSelected,
                  ),
                  const SizedBox(height: 6),
                  Text(
                    visuals.label,
                    textAlign: TextAlign.center,
                    style: TextStyle(
                      fontSize: 12.5,
                      height: 1.15,
                      fontWeight: FontWeight.w700,
                      color: fg,
                    ),
                  ),
                  const SizedBox(height: 2),
                  Text(
                    visuals.cardCaption,
                    textAlign: TextAlign.center,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: TextStyle(
                      fontSize: 10,
                      height: 1.2,
                      fontWeight: FontWeight.w500,
                      color: isSelected ? fg.withValues(alpha: 0.8) : muted,
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// Small circular icon that fills outward from its center when selected: the
/// chosen theme grows from inside the icon, with a soft halo burst and icon pop.
class _ThemeOrb extends StatefulWidget {
  final ThemeMode mode;
  final bool isDark;
  final bool isSelected;

  const _ThemeOrb({
    super.key,
    required this.mode,
    required this.isDark,
    required this.isSelected,
  });

  @override
  State<_ThemeOrb> createState() => _ThemeOrbState();
}

class _ThemeOrbState extends State<_ThemeOrb> with SingleTickerProviderStateMixin {
  late final AnimationController _expansion;
  bool _reduceMotion = false;

  static const double _size = 36;
  static const double _iconSize = 18;

  @override
  void initState() {
    super.initState();
    _expansion = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 520),
      value: widget.isSelected ? 1.0 : 0.0,
    );
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _reduceMotion = MediaQuery.disableAnimationsOf(context);
    if (_reduceMotion && _expansion.isAnimating) {
      _expansion.value = widget.isSelected ? 1.0 : 0.0;
    }
  }

  @override
  void didUpdateWidget(covariant _ThemeOrb oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (widget.isSelected == oldWidget.isSelected) return;
    if (_reduceMotion) {
      _expansion.value = widget.isSelected ? 1.0 : 0.0;
    } else if (widget.isSelected) {
      _expansion.forward(from: 0.0);
    } else {
      _expansion.reverse();
    }
  }

  @override
  void dispose() {
    _expansion.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final visuals = _ModeVisuals.of(widget.mode);
    final isDark = widget.isDark;
    final baseBg = isDark ? const Color(0xFF0F1420) : const Color(0xFFF8FAFC);
    final baseBorder = isDark ? const Color(0xFF334155) : const Color(0xFFCBD5E1);
    final baseIcon = isDark ? const Color(0xFFCBD5E1) : const Color(0xFF475569);

    return SizedBox(
      width: _size,
      height: _size,
      child: AnimatedBuilder(
        animation: _expansion,
        builder: (context, _) {
          final raw = _expansion.value;
          final fill = Curves.easeOutCubic.transform(raw);
          final pop = Curves.easeOutBack.transform(raw);
          final borderColor = Color.lerp(baseBorder, visuals.ring, fill)!;
          final iconColor = Color.lerp(baseIcon, visuals.iconColor, fill)!;
          final halo = (1.0 - raw).clamp(0.0, 1.0);

          return Stack(
            alignment: Alignment.center,
            clipBehavior: Clip.none,
            children: [
              if (raw > 0.02 && raw < 0.98)
                Transform.scale(
                  scale: 0.9 + fill * 0.55,
                  child: Container(
                    width: _size,
                    height: _size,
                    decoration: BoxDecoration(
                      shape: BoxShape.circle,
                      border: Border.all(
                        color: visuals.ring.withValues(alpha: 0.45 * halo),
                        width: 1.4,
                      ),
                    ),
                  ),
                ),
              Container(
                width: _size,
                height: _size,
                decoration: BoxDecoration(
                  shape: BoxShape.circle,
                  color: baseBg,
                  border: Border.all(color: borderColor, width: 1.3 + 0.7 * fill),
                  boxShadow: fill > 0.01
                      ? [
                          BoxShadow(
                            color: visuals.ring.withValues(alpha: 0.22 * fill),
                            blurRadius: 10 * fill,
                            offset: Offset(0, 4 * fill),
                          ),
                        ]
                      : const [],
                ),
                clipBehavior: Clip.antiAlias,
                child: Stack(
                  alignment: Alignment.center,
                  children: [
                    Transform.scale(
                      scale: 0.1 + 0.9 * fill,
                      child: Container(
                        width: _size,
                        height: _size,
                        decoration: BoxDecoration(
                          shape: BoxShape.circle,
                          gradient: LinearGradient(
                            begin: Alignment.topLeft,
                            end: Alignment.bottomRight,
                            colors: visuals.orbFill,
                          ),
                        ),
                      ),
                    ),
                    Transform.scale(
                      scale: 0.92 + 0.12 * pop,
                      child: Icon(visuals.icon, size: _iconSize, color: iconColor),
                    ),
                  ],
                ),
              ),
            ],
          );
        },
      ),
    );
  }
}

/// Monochrome visual tokens for each theme choice. All stage gradients use four
/// colors and stops so [BoxDecoration.lerp] can interpolate smoothly between
/// modes without introducing any colour.
class _ModeVisuals {
  final IconData icon;
  final String label;
  final String cardCaption;
  final String stageCaption;
  final Color ring;
  final Color iconColor;
  final List<Color> orbFill;
  final List<Color> stageColors;
  final List<double> stageStops;
  final Color decorColor;
  final Color stageBorder;
  final IconData decorLeft;
  final IconData decorRight;

  const _ModeVisuals({
    required this.icon,
    required this.label,
    required this.cardCaption,
    required this.stageCaption,
    required this.ring,
    required this.iconColor,
    required this.orbFill,
    required this.stageColors,
    required this.stageStops,
    required this.decorColor,
    required this.stageBorder,
    required this.decorLeft,
    required this.decorRight,
  });

  static _ModeVisuals of(ThemeMode mode) {
    switch (mode) {
      case ThemeMode.system:
        return const _ModeVisuals(
          icon: PhosphorIcons.circleHalf,
          label: 'System',
          cardCaption: 'Follow device',
          stageCaption: 'Follows your device',
          ring: Color(0xFF64748B),
          iconColor: Colors.white,
          orbFill: [Color(0xFF94A3B8), Color(0xFF334155)],
          stageColors: [
            Color(0xFFFFFFFF),
            Color(0xFFE2E8F0),
            Color(0xFF334155),
            Color(0xFF0B0D14),
          ],
          stageStops: [0.0, 0.44, 0.56, 1.0],
          decorColor: Color(0x80FFFFFF),
          stageBorder: Color(0x3394A3B8),
          decorLeft: PhosphorIcons.sun,
          decorRight: PhosphorIcons.moonStars,
        );
      case ThemeMode.light:
        return const _ModeVisuals(
          icon: PhosphorIcons.sun,
          label: 'Light',
          cardCaption: 'Always bright',
          stageCaption: 'Always bright',
          ring: Color(0xFF0F172A),
          iconColor: Color(0xFF0F172A),
          orbFill: [Color(0xFFFFFFFF), Color(0xFFCBD5E1)],
          stageColors: [
            Color(0xFFFFFFFF),
            Color(0xFFF8FAFC),
            Color(0xFFF1F5F9),
            Color(0xFFE2E8F0),
          ],
          stageStops: [0.0, 0.35, 0.70, 1.0],
          decorColor: Color(0xFF94A3B8),
          stageBorder: Color(0xFFE2E8F0),
          decorLeft: PhosphorIcons.sparkle,
          decorRight: PhosphorIcons.sun,
        );
      case ThemeMode.dark:
        return const _ModeVisuals(
          icon: PhosphorIcons.moonStars,
          label: 'Dark',
          cardCaption: 'Always dim',
          stageCaption: 'Always dim',
          ring: Colors.white,
          iconColor: Color(0xFFE2E8F0),
          orbFill: [Color(0xFF475569), Color(0xFF0F172A)],
          stageColors: [
            Color(0xFF020617),
            Color(0xFF0B1220),
            Color(0xFF111827),
            Color(0xFF1E293B),
          ],
          stageStops: [0.0, 0.35, 0.70, 1.0],
          decorColor: Color(0x66FFFFFF),
          stageBorder: Color(0xFF272E3F),
          decorLeft: PhosphorIcons.starFour,
          decorRight: PhosphorIcons.sparkle,
        );
    }
  }
}
