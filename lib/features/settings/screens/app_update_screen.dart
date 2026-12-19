import 'dart:async';

import 'package:flutter/material.dart';
import '../services/app_update_installer.dart';
import '../services/app_version_service.dart';
import '../services/browser_behavior_settings_service.dart';
import '../widgets/app_update_screen_parts.dart';
import '../widgets/app_update_sheet_parts.dart';
import '../widgets/settings_app_bar.dart';

/// Full-screen software update page showing the latest release version,
/// independently scrollable changelog, and fixed full-width Update CTA.
/// Complies with rules.md §13 and §29.2 (< 300 lines).
class AppUpdateScreen extends StatefulWidget {
  final AppVersionInfo? initialInfo;

  const AppUpdateScreen({super.key, this.initialInfo});

  @override
  State<AppUpdateScreen> createState() => _AppUpdateScreenState();
}

class _AppUpdateScreenState extends State<AppUpdateScreen> with WidgetsBindingObserver {
  AppVersionInfo? _info;
  bool _loadingInfo = false;
  List<ReleaseChangelogEntry> _changelogs = const [];
  bool _loadingChangelogs = false;
  UpdateSheetPhase _phase = UpdateSheetPhase.ready;
  int _received = 0;
  int _total = 0;
  String? _downloadedPath;
  String? _errorMessage;

  AppUpdateInstaller get _installer => AppUpdateInstaller.instance;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    _installer.addListener(_syncFromInstaller);
    _info = widget.initialInfo;
    if (_info == null) {
      _fetchUpdateInfo();
    } else {
      _syncFromInstaller();
      unawaited(_loadCachedApk());
      if (_info!.changelogs.isNotEmpty) {
        _changelogs = _info!.changelogs;
      } else {
        _fetchChangelogs();
      }
    }
  }

  void _syncFromInstaller() {
    if (!mounted) return;
    final asset = _info?.matchedAsset;
    if (asset != null && _installer.isDownloadingAsset(asset)) {
      setState(() {
        _phase = UpdateSheetPhase.downloading;
        _received = _installer.receivedBytes;
        _total = _installer.totalBytes;
        _errorMessage = null;
      });
    } else if (_phase == UpdateSheetPhase.downloading && !_installer.isDownloading) {
      final path = _installer.downloadedPath;
      if (path != null && _installer.activeDownloadUrl == asset?.downloadUrl) {
        _downloadedPath = path;
        unawaited(_installDownloaded(path));
      } else if (_installer.lastError != null) {
        setState(() {
          _phase = UpdateSheetPhase.error;
          _errorMessage = _installer.lastError;
        });
      } else {
        setState(() => _phase = UpdateSheetPhase.ready);
      }
    }
  }

  Future<void> _loadCachedApk() async {
    final asset = _info?.matchedAsset;
    if (asset == null) return;
    final path = await _installer.cachedApkPath(asset);
    if (!mounted || path == null) return;
    setState(() => _downloadedPath = path);
  }

  @override
  void dispose() {
    _installer.removeListener(_syncFromInstaller);
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.resumed && _phase == UpdateSheetPhase.needsPermission) {
      _recheckPermissionAndContinue();
    }
  }

  Future<void> _fetchUpdateInfo() async {
    setState(() => _loadingInfo = true);
    final loaded = await AppVersionService.instance.load(forceRefresh: true);
    if (!mounted) return;
    setState(() {
      _info = loaded;
      _loadingInfo = false;
      if (loaded.changelogs.isNotEmpty) _changelogs = loaded.changelogs;
    });
    _syncFromInstaller();
    unawaited(_loadCachedApk());
    if (_changelogs.isEmpty) unawaited(_fetchChangelogs());
  }

  Future<void> _fetchChangelogs() async {
    setState(() => _loadingChangelogs = true);
    final entries = await AppVersionService.instance.fetchAllReleaseChangelogs();
    if (!mounted) return;
    setState(() {
      _changelogs = entries;
      _loadingChangelogs = false;
    });
  }

  Future<void> _recheckPermissionAndContinue() async {
    final allowed = await AppUpdateInstaller.instance.canInstallUpdates();
    if (!mounted || !allowed) return;
    if (_downloadedPath != null) {
      await _installDownloaded(_downloadedPath!);
    } else {
      await _startDownloadAndInstall();
    }
  }

  Future<void> _startDownloadAndInstall() async {
    final asset = _info?.matchedAsset;
    if (asset == null) return;
    final allowed = await AppUpdateInstaller.instance.canInstallUpdates();
    if (!mounted) return;
    if (!allowed) {
      setState(() => _phase = UpdateSheetPhase.needsPermission);
      return;
    }

    // Reuse a completed APK for this release (for example after the user
    // cancelled Android's installer or previously granted install permission).
    final cachedPath = _downloadedPath ?? await _installer.cachedApkPath(asset);
    if (!mounted) return;
    if (cachedPath != null) {
      _downloadedPath = cachedPath;
      await _installDownloaded(cachedPath);
      return;
    }

    if (_installer.isDownloadingAsset(asset)) {
      _syncFromInstaller();
      return;
    }

    if (!BrowserBehaviorSettingsService.instance.notificationsGranted) {
      unawaited(BrowserBehaviorSettingsService.instance.requestNotificationPermission());
    }

    setState(() {
      _phase = UpdateSheetPhase.downloading;
      _received = 0;
      _total = asset.sizeBytes;
      _errorMessage = null;
    });
    await _installer.startBackgroundDownload(
      asset,
      versionLabel: _info?.shortLatestLabel,
    );
  }

  Future<void> _installDownloaded(String path) async {
    setState(() => _phase = UpdateSheetPhase.installing);
    final status = await AppUpdateInstaller.instance.installDownloadedApk(
      path,
      expectedSha256: _info?.matchedAsset?.sha256,
    );
    if (!mounted) return;
    switch (status) {
      case AppUpdateInstallStatus.launched:
        Navigator.of(context).pop();
        break;
      case AppUpdateInstallStatus.needsPermission:
        setState(() => _phase = UpdateSheetPhase.needsPermission);
        break;
      case AppUpdateInstallStatus.sha256Mismatch:
        setState(() {
          _downloadedPath = null;
          _phase = UpdateSheetPhase.error;
          _errorMessage = 'APK checksum verification failed. Please retry.';
        });
        break;
      case AppUpdateInstallStatus.fileNotFound:
        setState(() {
          _downloadedPath = null;
          _phase = UpdateSheetPhase.error;
          _errorMessage = 'Downloaded APK could not be read.';
        });
        break;
      case AppUpdateInstallStatus.packageMismatch:
        setState(() {
          _downloadedPath = null;
          _phase = UpdateSheetPhase.error;
          _errorMessage = 'This update belongs to a different Dab Browser edition.';
        });
        break;
      case AppUpdateInstallStatus.downloadFailed:
      case AppUpdateInstallStatus.installError:
        setState(() {
          _phase = UpdateSheetPhase.error;
          _errorMessage = 'Unable to launch the Android installer.';
        });
        break;
    }
  }

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final scaffoldBg = isDark ? const Color(0xFF0C0E14) : const Color(0xFFF8FAFC);
    final cardBg = isDark ? const Color(0xFF131722) : Colors.white;
    final border = isDark ? const Color(0xFF1E293B) : const Color(0xFFE2E8F0);
    final textPrimary = isDark ? const Color(0xFFF8FAFC) : const Color(0xFF0F172A);
    final textSecondary = isDark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);
    final info = _info;

    return Scaffold(
      backgroundColor: scaffoldBg,
      appBar: SettingsAppBar(
        title: 'Update',
        showSearch: false,
        onBack: () => Navigator.of(context).maybePop(),
      ),
      body: _loadingInfo || info == null
          ? Center(child: CircularProgressIndicator(color: isDark ? Colors.white : const Color(0xFF0F172A)))
          : Column(
              children: [
                Padding(
                  padding: const EdgeInsets.fromLTRB(16, 12, 16, 12),
                  child: AppUpdateShowcaseCard(
                    info: info,
                    isDark: isDark,
                    cardBg: cardBg,
                    border: border,
                    textPrimary: textPrimary,
                    textSecondary: textSecondary,
                  ),
                ),
                Expanded(
                  child: AppUpdateChangelogCard(
                    releaseNotes: info.releaseNotes,
                    changelogs: _changelogs,
                    loadingChangelogs: _loadingChangelogs,
                    cardBg: cardBg,
                    border: border,
                    textPrimary: textPrimary,
                    textSecondary: textSecondary,
                  ),
                ),
                AppUpdateBottomBar(
                  info: info,
                  phase: _phase,
                  receivedBytes: _received,
                  totalBytes: _total,
                  errorMessage: _errorMessage,
                  isDark: isDark,
                  cardBg: cardBg,
                  border: border,
                  textPrimary: textPrimary,
                  textSecondary: textSecondary,
                  onStartUpdate: _startDownloadAndInstall,
                  onCancelDownload: _installer.cancelDownload,
                  onOpenPermissionSettings: () => AppUpdateInstaller.instance.openInstallPermissionSettings(),
                  onOpenReleasePage: () => Navigator.of(context).pop(info.releasePageUrl),
                ),
              ],
            ),
    );
  }
}
