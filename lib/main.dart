import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'app.dart';
import 'features/browser/services/bookmarks_service.dart';
import 'features/browser/services/history_service.dart';
import 'features/browser/services/quick_links_service.dart';
import 'features/browser/services/site_permissions_service.dart';
import 'features/browser/utils/platform_view_rendering.dart';
import 'features/downloads/downloads.dart';
import 'features/onboarding/services/onboarding_service.dart';
import 'features/settings/services/app_version_service.dart';
import 'features/settings/services/appearance_settings_service.dart';
import 'features/settings/services/browser_behavior_settings_service.dart';
import 'features/settings/services/dns_settings_service.dart';
import 'features/settings/services/homepage_settings_service.dart';
import 'features/settings/services/search_engine_settings_service.dart';
import 'features/settings/services/tab_settings_service.dart';
import 'features/settings/services/update_cache.dart';
import 'features/settings/services/web_extension_service.dart';

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
  // Probe the fastest platform-view renderer in parallel with onboarding init
  // before any GeckoView exists, without blocking cold start unnecessarily.
  await Future.wait([
    PlatformViewRendering.initialize(),
    OnboardingService.instance.init(),
  ]);
  // Register the extension/native channel handlers before the Gecko runtime
  // installs the bundled sniffer extension, otherwise early `onSniffedMedia`
  // messages are delivered to nobody and dropped.
  WebExtensionService.instance;
  PaintingBinding.instance.imageCache.maximumSizeBytes = 10 * 1024 * 1024;
  runApp(
    const ProviderScope(
      child: BrowserApp(),
    ),
  );

  // Post-first-frame hydration & native Gecko warm-up (unblocks cold start)
  WidgetsBinding.instance.addPostFrameCallback((_) {
    void warmupGeckoAndDownloadService() {
      const MethodChannel('com.dab/downloader').invokeMethod('warmupGecko');
      DownloadService();
    }

    if (OnboardingService.instance.hasCompletedOnboarding) {
      warmupGeckoAndDownloadService();
    } else {
      // Let the welcome entrance and hero loop settle before loading Gecko so
      // native warm-up does not contend with the first animated frames.
      Future<void>.delayed(
        const Duration(milliseconds: 1400),
        warmupGeckoAndDownloadService,
      );
    }
    Future.wait([
      BookmarksService.instance.init(),
      QuickLinksService.instance.init(),
      HistoryService.instance.init(),
      HomepageSettingsService.instance.init(),
      SearchEngineSettingsService.instance.init(),
      TabSettingsService.instance.init(),
      AppearanceSettingsService.instance.init(),
      BrowserBehaviorSettingsService.instance.init(),
      DnsSettingsService.instance.init(),
      SitePermissionsService.instance.init(),
      UpdateCache.instance.cleanupStaleArtifacts(),
      DownloadPreferencesService.instance.init().then((_) {
        DownloadService().setMaxConcurrentDownloads(DownloadPreferencesService.instance.maxConcurrent);
      }),
    ]);
    AppVersionService.instance.scheduleBackgroundCheck();
  });
}
