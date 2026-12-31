import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:phosphoricons_flutter/phosphoricons_flutter.dart';
import '../services/app_version_service.dart';
import '../widgets/settings_app_bar.dart';
import '../widgets/settings_group_card.dart';

/// User-friendly About page ("Made By Ajay") summarizing what Dab Browser
/// does, privacy highlights, permissions, good-to-know limits, and credits
/// — without screenshots, diagrams, or developer build instructions.
class AboutAppScreen extends StatelessWidget {
  const AboutAppScreen({super.key});

  static const String _repoUrl = 'https://github.com/Ajayk2049/Dab-Browser';
  static const String _readmeUrl = 'https://github.com/Ajayk2049/Dab-Browser#readme';

  void _openUrl(BuildContext context, String url) {
    if (GoRouter.maybeOf(context) != null && Navigator.of(context).canPop()) {
      context.pop(url);
    }
  }

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final scaffoldBg = isDark ? const Color(0xFF0C0E14) : const Color(0xFFF8FAFC);
    final cardBg = isDark ? const Color(0xFF131722) : Colors.white;
    final borderColor = isDark ? const Color(0xFF1E293B) : const Color(0xFFE2E8F0);
    final textPrimary = isDark ? const Color(0xFFF8FAFC) : const Color(0xFF0F172A);
    final textSecondary = isDark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);
    const headerColor = Color(0xFF64748B);

    return Scaffold(
      backgroundColor: scaffoldBg,
      appBar: SettingsAppBar(
        title: 'Made By Ajay',
        showSearch: false,
        onBack: () => Navigator.of(context).maybePop(),
      ),
      body: ListenableBuilder(
        listenable: AppVersionService.instance,
        builder: (context, _) {
          final versionLabel =
              AppVersionService.instance.latestInfo?.shortInstalledLabel;

          return ListView(
            padding: const EdgeInsets.fromLTRB(16.0, 12.0, 16.0, 32.0),
            children: [
              _buildHeroCard(
                isDark: isDark,
                cardBg: cardBg,
                borderColor: borderColor,
                textPrimary: textPrimary,
                textSecondary: textSecondary,
                versionLabel: versionLabel,
              ),

              const SizedBox(height: 22.0),
              _buildSectionHeader('FEATURES', headerColor),
              const SettingsGroupCard(
                items: [
                  SettingsRowItem(
                    icon: PhosphorIcons.globe,
                    title: 'Fast GeckoView Browser',
                    subtitle: 'Mozilla engine with smooth tabs, desktop mode, find in page, and background audio/video playback',
                  ),
                  SettingsRowItem(
                    icon: PhosphorIcons.magnifyingGlass,
                    title: 'Start Page & Voice Search',
                    subtitle: 'Time-of-day greeting, quick shortcuts, voice search, engine switcher, SafeSearch, and recent searches',
                  ),
                  SettingsRowItem(
                    icon: PhosphorIcons.downloadSimple,
                    title: 'Multi-Threaded Downloads',
                    subtitle: 'Up to 16 parallel connections, true pause/resume, speed limits, and organized Download/Dab Browser folders',
                  ),
                  SettingsRowItem(
                    icon: PhosphorIcons.video,
                    title: 'YouTube & Media Grabber',
                    subtitle: 'Detects playable video, audio, and adaptive streams right on the page without external apps',
                  ),
                  SettingsRowItem(
                    icon: PhosphorIcons.magnet,
                    title: 'Built-In Torrent Client',
                    subtitle: 'Open magnet links and .torrent files with selective file picking and speed controls',
                  ),
                  SettingsRowItem(
                    icon: PhosphorIcons.lockSimple,
                    title: 'Encrypted Backup & Restore',
                    subtitle: 'Save and restore bookmarks, tabs, settings, and download history in password-protected .dabbackup files',
                  ),
                ],
              ),

              const SizedBox(height: 22.0),
              _buildSectionHeader('PRIVACY & SECURITY', headerColor),
              const SettingsGroupCard(
                items: [
                  SettingsRowItem(
                    icon: PhosphorIcons.shieldCheck,
                    title: 'Ad Blocking (uBlock Origin)',
                    subtitle: 'Optional one-tap install from Settings → Extensions',
                  ),
                  SettingsRowItem(
                    icon: PhosphorIcons.detective,
                    title: 'Private Browsing',
                    subtitle: 'Isolated tabs with no history, no Autofill saves, privacy shield, and notification close-all',
                  ),
                  SettingsRowItem(
                    icon: PhosphorIcons.globeSimple,
                    title: 'DNS-over-HTTPS',
                    subtitle: 'Uses your system DNS first, with Cloudflare or Google DoH fallback for safer lookups',
                  ),
                  SettingsRowItem(
                    icon: PhosphorIcons.cloudSlash,
                    title: 'Local-First Data',
                    subtitle: 'History, open tabs, logins, and downloaded files stay on your device',
                  ),
                ],
              ),

              const SizedBox(height: 22.0),
              _buildSectionHeader('PERMISSIONS', headerColor),
              const SettingsGroupCard(
                items: [
                  SettingsRowItem(
                    icon: PhosphorIcons.wifiHigh,
                    title: 'Internet',
                    subtitle: 'Required to load websites and download files',
                  ),
                  SettingsRowItem(
                    icon: PhosphorIcons.bell,
                    title: 'Notifications',
                    subtitle: 'Shows download progress, updates, media controls, and private-tab shortcut',
                  ),
                  SettingsRowItem(
                    icon: PhosphorIcons.folder,
                    title: 'Storage (older Android)',
                    subtitle: 'Saves downloads to Download/Dab Browser on older Android versions',
                  ),
                  SettingsRowItem(
                    icon: PhosphorIcons.microphone,
                    title: 'Microphone, Camera & Location',
                    subtitle: 'Only used for voice search or when a website asks for permission',
                  ),
                ],
              ),

              const SizedBox(height: 22.0),
              _buildSectionHeader('GOOD TO KNOW', headerColor),
              const SettingsGroupCard(
                items: [
                  SettingsRowItem(
                    icon: PhosphorIcons.info,
                    title: 'Android Only',
                    subtitle: 'Powered by Mozilla GeckoView for Android',
                  ),
                  SettingsRowItem(
                    icon: PhosphorIcons.lock,
                    title: 'DRM Streams',
                    subtitle: 'Protected DRM video/audio streams cannot be downloaded',
                  ),
                  SettingsRowItem(
                    icon: PhosphorIcons.arrowsClockwise,
                    title: 'YouTube & Range Support',
                    subtitle: 'Some servers limit multi-part downloads (Dab falls back automatically), and YouTube extraction may occasionally need an update',
                  ),
                ],
              ),

              const SizedBox(height: 22.0),
              _buildSectionHeader('CREDITS & LINKS', headerColor),
              SettingsGroupCard(
                items: [
                  const SettingsRowItem(
                    icon: PhosphorIcons.heart,
                    title: 'Powered By',
                    subtitle: 'Mozilla GeckoView · Flutter · uBlock Origin · libtorrent4j · Phosphor Icons',
                  ),
                  const SettingsRowItem(
                    icon: PhosphorIcons.fileText,
                    title: 'License',
                    subtitle: 'MIT License — open source and free to use',
                  ),
                  SettingsRowItem(
                    icon: PhosphorIcons.bookOpen,
                    title: 'Full README Online',
                    subtitle: 'View complete guide and changelog on GitHub',
                    trailing: _buildChevron(isDark),
                    onTap: () => _openUrl(context, _readmeUrl),
                  ),
                  SettingsRowItem(
                    icon: PhosphorIcons.githubLogo,
                    title: 'GitHub Repository',
                    subtitle: 'github.com/Ajayk2049/Dab-Browser',
                    trailing: _buildChevron(isDark),
                    onTap: () => _openUrl(context, _repoUrl),
                  ),
                ],
              ),
            ],
          );
        },
      ),
    );
  }

  Widget _buildHeroCard({
    required bool isDark,
    required Color cardBg,
    required Color borderColor,
    required Color textPrimary,
    required Color textSecondary,
    String? versionLabel,
  }) {
    final logo = Image.asset('assets/images/splash_icon.png', fit: BoxFit.contain);

    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 20.0, vertical: 24.0),
      decoration: BoxDecoration(
        color: cardBg,
        borderRadius: BorderRadius.circular(20.0),
        border: Border.all(color: borderColor),
      ),
      child: Column(
        children: [
          Container(
            width: 68.0,
            height: 68.0,
            padding: const EdgeInsets.all(10.0),
            decoration: BoxDecoration(
              color: isDark ? const Color(0xFF1E2433) : const Color(0xFFF8FAFC),
              borderRadius: BorderRadius.circular(18.0),
              border: Border.all(color: borderColor),
            ),
            child: isDark
                ? ColorFiltered(
                    colorFilter: const ColorFilter.mode(Colors.white, BlendMode.srcIn),
                    child: logo,
                  )
                : logo,
          ),
          const SizedBox(height: 14.0),
          Text(
            'Dab Browser',
            style: TextStyle(
              fontFamily: 'Inter',
              fontSize: 22.0,
              fontWeight: FontWeight.w700,
              letterSpacing: -0.4,
              color: textPrimary,
            ),
          ),
          const SizedBox(height: 6.0),
          Text(
            'Browse fast. Block the noise. Download everything.',
            textAlign: TextAlign.center,
            style: TextStyle(
              fontFamily: 'Inter',
              fontSize: 13.5,
              fontWeight: FontWeight.w500,
              color: textSecondary,
            ),
          ),
          if (versionLabel != null && versionLabel.isNotEmpty) ...[
            const SizedBox(height: 12.0),
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 10.0, vertical: 4.0),
              decoration: BoxDecoration(
                color: isDark ? const Color(0xFF1E2433) : const Color(0xFFF1F5F9),
                borderRadius: BorderRadius.circular(999.0),
                border: Border.all(color: borderColor),
              ),
              child: Text(
                versionLabel,
                style: TextStyle(
                  fontFamily: 'Inter',
                  fontSize: 12.0,
                  fontWeight: FontWeight.w600,
                  color: textPrimary,
                ),
              ),
            ),
          ],
          const SizedBox(height: 12.0),
          Text(
            'Built & maintained by Ajay',
            style: TextStyle(
              fontFamily: 'Inter',
              fontSize: 12.5,
              color: textSecondary,
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildSectionHeader(String title, Color color) {
    return Padding(
      padding: const EdgeInsets.only(left: 4.0, bottom: 8.0),
      child: Text(
        title,
        style: TextStyle(
          fontFamily: 'Inter',
          fontSize: 11.0,
          fontWeight: FontWeight.w600,
          letterSpacing: 0.5,
          color: color,
        ),
      ),
    );
  }

  Widget _buildChevron(bool isDark) {
    return Icon(
      PhosphorIcons.caretRight,
      size: 18.0,
      color: isDark ? const Color(0xFF64748B) : const Color(0xFF94A3B8),
    );
  }
}
