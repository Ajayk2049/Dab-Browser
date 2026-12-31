import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import '../features/browser/screens/bookmarks_screen.dart';
import '../features/browser/screens/browser_screen.dart';
import '../features/browser/screens/history_screen.dart';
import '../features/downloads/downloads.dart';
import '../features/onboarding/screens/onboarding_screen.dart';
import '../features/onboarding/services/onboarding_service.dart';
import '../features/settings/settings.dart';

Widget _safeSubRoute(BuildContext context, Widget child) => ColoredBox(
      color: Theme.of(context).colorScheme.surface,
      child: SafeArea(top: false, bottom: true, child: child),
    );

/// App router configuration adhering to rules.md §29.5 and §32.3.
final appRouter = GoRouter(
  initialLocation:
      OnboardingService.instance.hasCompletedOnboarding ? '/' : '/welcome',
  refreshListenable: OnboardingService.instance,
  redirect: (context, state) {
    // External http(s) intents are browser tab URLs, never app routes. They
    // are loaded by MainActivity's pendingExternalUrl / openExternalUrl path;
    // redirecting here keeps a stray deep link from surfacing the raw
    // GoException "no routes for location" page.
    final uri = state.uri;
    if ((uri.scheme == 'http' || uri.scheme == 'https') && uri.host.isNotEmpty) {
      return '/';
    }

    final hasCompleted = OnboardingService.instance.hasCompletedOnboarding;
    final isOnWelcome = state.matchedLocation == '/welcome';

    if (!hasCompleted && !isOnWelcome) {
      return '/welcome';
    }
    if (hasCompleted && isOnWelcome) {
      return '/';
    }
    return null;
  },
  routes: [
    GoRoute(
      path: '/welcome',
      name: 'welcome',
      builder: (context, state) => const OnboardingScreen(),
    ),
    GoRoute(
      path: '/',
      name: 'browser',
      builder: (context, state) => const BrowserScreen(),
    ),
    GoRoute(
      path: '/bookmarks',
      name: 'bookmarks',
      builder: (context, state) => _safeSubRoute(context, const BookmarksScreen()),
    ),
    GoRoute(
      path: '/history',
      name: 'history',
      builder: (context, state) => _safeSubRoute(context, const HistoryScreen()),
    ),
    GoRoute(
      path: '/downloads',
      name: 'downloads',
      builder: (context, state) => _safeSubRoute(context, const DownloadsScreen()),
    ),
    GoRoute(
      path: '/settings',
      name: 'settings',
      builder: (context, state) => _safeSubRoute(context, const SettingsScreen()),
    ),
    GoRoute(
      path: '/settings/homepage',
      name: 'homepage_settings',
      builder: (context, state) => _safeSubRoute(context, const HomepageSettingsScreen()),
    ),
    GoRoute(
      path: '/settings/homepage/startup',
      name: 'startup_settings',
      builder: (context, state) => _safeSubRoute(context, const StartupSettingsScreen()),
    ),
    GoRoute(
      path: '/settings/tabs',
      name: 'tabs_settings',
      builder: (context, state) => _safeSubRoute(context, const TabsSettingsScreen()),
    ),
    GoRoute(
      path: '/settings/search-engine',
      name: 'search_engine_settings',
      builder: (context, state) => _safeSubRoute(context, const SearchEngineSettingsScreen()),
    ),
    GoRoute(
      path: '/settings/search-engine/manage',
      name: 'manage_search_engines',
      builder: (context, state) => _safeSubRoute(context, const ManageSearchEnginesScreen()),
    ),
    GoRoute(
      path: '/settings/app-links',
      name: 'app_links_settings',
      builder: (context, state) => _safeSubRoute(context, const AppLinksSettingsScreen()),
    ),
    GoRoute(
      path: '/settings/media-playback',
      name: 'media_playback_settings',
      builder: (context, state) => _safeSubRoute(context, const MediaPlaybackSettingsScreen()),
    ),
    GoRoute(
      path: '/settings/downloads',
      name: 'downloads_settings',
      builder: (context, state) => _safeSubRoute(context, const DownloadsSettingsScreen()),
    ),
    GoRoute(
      path: '/settings/dns',
      name: 'dns_settings',
      builder: (context, state) => _safeSubRoute(context, const DnsSettingsScreen()),
    ),
    GoRoute(
      path: '/settings/extensions',
      name: 'extensions_settings',
      builder: (context, state) => _safeSubRoute(context, const ExtensionsScreen()),
    ),
    GoRoute(
      path: '/settings/theme',
      name: 'theme_settings',
      builder: (context, state) => _safeSubRoute(context, const ThemeSettingsScreen()),
    ),
    GoRoute(
      path: '/settings/text-size',
      name: 'text_size_settings',
      builder: (context, state) => _safeSubRoute(context, const TextSizeSettingsScreen()),
    ),
    GoRoute(
      path: '/settings/clear-data',
      name: 'clear_data_settings',
      builder: (context, state) => _safeSubRoute(context, const ClearBrowsingDataScreen()),
    ),
    GoRoute(
      path: '/settings/backup',
      name: 'backup_restore_settings',
      builder: (context, state) => _safeSubRoute(context, const BackupRestoreScreen()),
    ),
    GoRoute(
      path: '/settings/about',
      name: 'about_app',
      builder: (context, state) => _safeSubRoute(context, const AboutAppScreen()),
    ),
    GoRoute(
      path: '/settings/update',
      name: 'app_update',
      builder: (context, state) => _safeSubRoute(
        context,
        AppUpdateScreen(
          initialInfo:
              state.extra is AppVersionInfo ? state.extra as AppVersionInfo : null,
        ),
      ),
    ),
  ],
);
