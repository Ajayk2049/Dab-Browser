import 'package:flutter/material.dart';
import 'package:phosphoricons_flutter/phosphoricons_flutter.dart';
import '../../settings/models/appearance_settings_model.dart';
import 'onboarding_animations.dart';
import 'onboarding_components.dart';

/// Step 4 of 5: Choose single unified toolbar position (Bottom vs Top).
class ToolbarPositionStepView extends StatelessWidget {
  final bool isDark;
  final ToolbarPosition selectedPosition;
  final ValueChanged<ToolbarPosition> onSelectPosition;
  final VoidCallback onContinue;

  const ToolbarPositionStepView({
    super.key,
    required this.isDark,
    required this.selectedPosition,
    required this.onSelectPosition,
    required this.onContinue,
  });

  @override
  Widget build(BuildContext context) {
    final fg = isDark ? Colors.white : const Color(0xFF0F172A);
    final muted = isDark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);

    return OnboardingStepMotion(
      builder: (context, anim) => Column(
        children: [
          OnboardingHeaderBar(title: 'Toolbar position', isDark: isDark),
          Expanded(
            child: LayoutBuilder(
              builder: (context, constraints) => SingleChildScrollView(
                padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 20),
                child: ConstrainedBox(
                  constraints: BoxConstraints(minHeight: constraints.maxHeight - 40),
                  child: IntrinsicHeight(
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
                            'STEP 4 OF 5',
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
                            'Where should your bar live?',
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
                            'Keep controls close to your thumb or at the top of the screen.',
                            style: TextStyle(fontSize: 13.5, height: 1.4, color: muted),
                          ),
                        ),
                        const SizedBox(height: 20),
                        BouncyReveal(
                          animation: anim,
                          start: 0.18,
                          end: 0.60,
                          offsetY: 16,
                          beginScale: 0.92,
                          child: Center(
                            child: _ToolbarPreviewFrame(
                              isDark: isDark,
                              isBottom: selectedPosition == ToolbarPosition.bottom,
                            ),
                          ),
                        ),
                        const SizedBox(height: 20),
                        BouncyReveal(
                          animation: anim,
                          start: 0.28,
                          end: 0.70,
                          offsetY: 18,
                          beginScale: 0.95,
                          child: OnboardingSectionCard(
                            isDark: isDark,
                            children: [
                              _PositionOptionRow(
                                icon: PhosphorIcons.alignBottom,
                                title: 'Bottom (Recommended)',
                                subtitle: 'Easy one-handed reach',
                                isSelected: selectedPosition == ToolbarPosition.bottom,
                                isDark: isDark,
                                onTap: () => onSelectPosition(ToolbarPosition.bottom),
                              ),
                              _PositionOptionRow(
                                icon: PhosphorIcons.alignTop,
                                title: 'Top',
                                subtitle: 'Classic browser layout',
                                isSelected: selectedPosition == ToolbarPosition.top,
                                isDark: isDark,
                                onTap: () => onSelectPosition(ToolbarPosition.top),
                              ),
                            ],
                          ),
                        ),
                        const Spacer(),
                        const SizedBox(height: 20),
                        BouncyReveal(
                          animation: anim,
                          start: 0.52,
                          end: 0.88,
                          offsetY: 12,
                          beginScale: 0.92,
                          child: OnboardingPageIndicator(count: 5, currentPage: 3, isDark: isDark),
                        ),
                        const SizedBox(height: 16),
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
                                  'Continue',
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
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class _ToolbarPreviewFrame extends StatelessWidget {
  final bool isDark;
  final bool isBottom;

  const _ToolbarPreviewFrame({required this.isDark, required this.isBottom});

  @override
  Widget build(BuildContext context) {
    final frameBg = isDark ? const Color(0xFF131722) : const Color(0xFFF1F5F9);
    final frameBorder = isDark ? const Color(0xFF263042) : const Color(0xFFCBD5E1);
    final barBg = isDark ? Colors.white : const Color(0xFF0F172A);
    final skeleton = isDark ? const Color(0xFF1E2433) : const Color(0xFFE2E8F0);

    return Container(
      width: 112,
      height: 168,
      padding: const EdgeInsets.all(10),
      decoration: BoxDecoration(
        color: frameBg,
        borderRadius: BorderRadius.circular(22),
        border: Border.all(color: frameBorder, width: 1.5),
      ),
      child: Stack(
        children: [
          Column(
            mainAxisAlignment: MainAxisAlignment.center,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Container(height: 8, width: 64, decoration: BoxDecoration(color: skeleton, borderRadius: BorderRadius.circular(4))),
              const SizedBox(height: 8),
              Container(height: 8, width: 88, decoration: BoxDecoration(color: skeleton, borderRadius: BorderRadius.circular(4))),
              const SizedBox(height: 8),
              Container(height: 8, width: 52, decoration: BoxDecoration(color: skeleton, borderRadius: BorderRadius.circular(4))),
            ],
          ),
          AnimatedAlign(
            duration: const Duration(milliseconds: 280),
            curve: Curves.easeOutCubic,
            alignment: isBottom ? Alignment.bottomCenter : Alignment.topCenter,
            child: Container(
              height: 20,
              decoration: BoxDecoration(
                color: barBg,
                borderRadius: BorderRadius.circular(10),
              ),
              padding: const EdgeInsets.symmetric(horizontal: 6),
              child: Row(
                children: [
                  Container(width: 6, height: 6, decoration: BoxDecoration(color: frameBg, shape: BoxShape.circle)),
                  const SizedBox(width: 5),
                  Expanded(
                    child: Container(
                      height: 4,
                      decoration: BoxDecoration(
                        color: frameBg.withValues(alpha: 0.7),
                        borderRadius: BorderRadius.circular(2),
                      ),
                    ),
                  ),
                  const SizedBox(width: 5),
                  Container(width: 6, height: 6, decoration: BoxDecoration(color: frameBg, borderRadius: BorderRadius.circular(2))),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class _PositionOptionRow extends StatelessWidget {
  final IconData icon;
  final String title;
  final String subtitle;
  final bool isSelected;
  final bool isDark;
  final VoidCallback onTap;

  const _PositionOptionRow({
    required this.icon,
    required this.title,
    required this.subtitle,
    required this.isSelected,
    required this.isDark,
    required this.onTap,
  });

  @override
  Widget build(BuildContext context) {
    final fg = isDark ? Colors.white : const Color(0xFF0F172A);
    final muted = isDark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);
    final selectedBg = isDark ? const Color(0xFF1A2130) : const Color(0xFFF1F5F9);
    final radioBorder = isDark ? const Color(0xFF334155) : const Color(0xFFCBD5E1);

    return BouncyPress(
      pressedScale: 0.985,
      child: InkWell(
        onTap: onTap,
        child: AnimatedContainer(
          duration: const Duration(milliseconds: 200),
          curve: Curves.easeOutCubic,
          color: isSelected ? selectedBg : Colors.transparent,
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
          child: Row(
            children: [
              Icon(icon, size: 20, color: fg),
              const SizedBox(width: 14),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(title, style: TextStyle(fontSize: 14, fontWeight: FontWeight.w600, color: fg)),
                    const SizedBox(height: 2),
                    Text(subtitle, style: TextStyle(fontSize: 12, color: muted)),
                  ],
                ),
              ),
              Container(
                width: 22,
                height: 22,
                decoration: BoxDecoration(
                  shape: BoxShape.circle,
                  border: Border.all(
                    color: isSelected ? fg : radioBorder,
                    width: isSelected ? 2 : 1.5,
                  ),
                ),
                alignment: Alignment.center,
                child: AnimatedScale(
                  scale: isSelected ? 1.0 : 0.0,
                  duration: const Duration(milliseconds: 180),
                  curve: Curves.easeOutBack,
                  child: Container(
                    width: 10,
                    height: 10,
                    decoration: BoxDecoration(color: fg, shape: BoxShape.circle),
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
