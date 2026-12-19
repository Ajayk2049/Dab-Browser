import 'dart:async';

import 'package:flutter/material.dart';
import '../../../theme/tokens/app_spacing.dart';
import '../services/app_update_installer.dart';
import '../services/app_version_service.dart';
import '../services/browser_behavior_settings_service.dart';
import 'app_update_sheet_parts.dart';

/// Slide-up bottom sheet for viewing GitHub release notes and installing APK updates.
/// Complies with rules.md §13, §25.1, §25.2, §25.7, and §29.2 (< 250 lines).
class AppUpdateSheet extends StatefulWidget {
  final AppVersionInfo info;

  const AppUpdateSheet({super.key, required this.info});

  /// Returns a fallback release page URL if the user chooses to view it in-browser.
  static Future<String?> show(BuildContext context, {required AppVersionInfo info}) {
    return showModalBottomSheet<String>(
      context: context,
      isScrollControlled: true,
      backgroundColor: Colors.transparent,
      builder: (_) => AppUpdateSheet(info: info),
    );
  }

  @override
  State<AppUpdateSheet> createState() => _AppUpdateSheetState();
}

class _AppUpdateSheetState extends State<AppUpdateSheet> with WidgetsBindingObserver {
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
    _syncFromInstaller();
    unawaited(_loadCachedApk());
  }

  void _syncFromInstaller() {
    if (!mounted) return;
    final asset = widget.info.matchedAsset;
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
    final asset = widget.info.matchedAsset;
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
    final asset = widget.info.matchedAsset;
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
      versionLabel: widget.info.shortLatestLabel,
    );
  }

  Future<void> _installDownloaded(String path) async {
    setState(() => _phase = UpdateSheetPhase.installing);
    final status = await AppUpdateInstaller.instance.installDownloadedApk(
      path,
      expectedSha256: widget.info.matchedAsset?.sha256,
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
    final dark = Theme.of(context).brightness == Brightness.dark;
    final bg = dark ? const Color(0xFF131620) : Colors.white;
    final cardBg = dark ? const Color(0xFF181C29) : const Color(0xFFF8FAFC);
    final border = dark ? const Color(0xFF1E2433) : const Color(0xFFE2E8F0);
    final handle = dark ? const Color(0xFF334155) : const Color(0xFFCBD5E1);
    final textPrimary = dark ? const Color(0xFFF8FAFC) : const Color(0xFF0F172A);
    final textSecondary = dark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);

    return Container(
      decoration: BoxDecoration(
        color: bg,
        borderRadius: const BorderRadius.vertical(top: Radius.circular(24)),
        border: Border(top: BorderSide(color: border)),
      ),
      padding: const EdgeInsets.fromLTRB(AppSpacing.x4, 12, AppSpacing.x4, AppSpacing.x4),
      child: SafeArea(
        top: false,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
            Center(
              child: Container(width: 36, height: 4, decoration: BoxDecoration(color: handle, borderRadius: BorderRadius.circular(2))),
            ),
            const SizedBox(height: AppSpacing.x4),
            UpdateSheetHeader(info: widget.info, dark: dark, cardBg: cardBg, border: border, textPrimary: textPrimary, textSecondary: textSecondary),
            if (widget.info.releaseNotes != null) ...[
              const SizedBox(height: AppSpacing.x3),
              UpdateReleaseNotesCard(notes: widget.info.releaseNotes!, cardBg: cardBg, border: border, textPrimary: textPrimary, textSecondary: textSecondary),
            ],
            if (_phase != UpdateSheetPhase.ready || widget.info.matchedAsset == null) ...[
              const SizedBox(height: AppSpacing.x3),
              UpdateStatusCard(phase: _phase, received: _received, total: _total, errorMessage: _errorMessage, dark: dark, cardBg: cardBg, border: border, textPrimary: textPrimary, textSecondary: textSecondary),
            ],
            const SizedBox(height: AppSpacing.x4),
            UpdateSheetActions(
              phase: _phase,
              hasAsset: widget.info.matchedAsset != null,
              releasePageUrl: widget.info.releasePageUrl,
              dark: dark,
              border: border,
              textPrimary: textPrimary,
              onCancelDownload: _installer.cancelDownload,
              onStartInstall: _startDownloadAndInstall,
              onOpenSettings: () => AppUpdateInstaller.instance.openInstallPermissionSettings(),
              onOpenRelease: () => Navigator.of(context).pop(widget.info.releasePageUrl),
            ),
            ],
          ),
        ),
      ),
    );
  }
}
