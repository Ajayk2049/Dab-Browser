import 'dart:async';
import 'dart:io';
import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'update_cache.dart';

/// Metadata for a single APK asset attached to a GitHub release.
class AppReleaseAsset {
  final String name;
  final String downloadUrl;
  final int sizeBytes;
  final String? sha256;

  const AppReleaseAsset({
    required this.name,
    required this.downloadUrl,
    required this.sizeBytes,
    this.sha256,
  });

  static AppReleaseAsset? fromGitHubJson(Map<String, dynamic> json) {
    final name = (json['name'] as String? ?? '').trim();
    final url = (json['browser_download_url'] as String? ?? '').trim();
    if (name.isEmpty || url.isEmpty || !name.toLowerCase().endsWith('.apk')) {
      return null;
    }
    final rawDigest = (json['digest'] as String? ?? '').trim();
    final sha256 = rawDigest.toLowerCase().startsWith('sha256:')
        ? rawDigest.substring(7).trim()
        : null;
    return AppReleaseAsset(
      name: name,
      downloadUrl: url,
      sizeBytes: (json['size'] as num?)?.toInt() ?? 0,
      sha256: (sha256 != null && sha256.isNotEmpty) ? sha256 : null,
    );
  }
}

/// Outcome of attempting to download, verify, and install a release APK.
enum AppUpdateInstallStatus {
  launched,
  needsPermission,
  sha256Mismatch,
  fileNotFound,
  downloadFailed,
  packageMismatch,
  installError;

  static AppUpdateInstallStatus fromNativeCode(String? code) {
    switch (code) {
      case 'LAUNCHED':
        return AppUpdateInstallStatus.launched;
      case 'NEEDS_PERMISSION':
        return AppUpdateInstallStatus.needsPermission;
      case 'SHA256_MISMATCH':
        return AppUpdateInstallStatus.sha256Mismatch;
      case 'FILE_NOT_FOUND':
        return AppUpdateInstallStatus.fileNotFound;
      case 'PACKAGE_MISMATCH':
        return AppUpdateInstallStatus.packageMismatch;
      default:
        return AppUpdateInstallStatus.installError;
    }
  }
}

/// Handles ABI-matched APK selection, background download to cacheDir with
/// foreground notification progress, SHA-256 verification, and launching
/// Android's package installer via MethodChannel.
class AppUpdateInstaller extends ChangeNotifier {
  AppUpdateInstaller._();

  static final AppUpdateInstaller instance = AppUpdateInstaller._();
  static const MethodChannel _channel = MethodChannel('com.dab/downloader');

  static const List<String> _knownAbis = ['arm64-v8a', 'armeabi-v7a', 'x86_64', 'x86'];

  CancelToken? _activeCancelToken;
  String? _activeDownloadUrl;
  bool _isDownloading = false;
  int _receivedBytes = 0;
  int _totalBytes = 0;
  String? _downloadedPath;
  String? _lastError;
  DateTime _lastNotifyAt = DateTime.fromMillisecondsSinceEpoch(0);
  int _lastNotifyPercent = -1;

  bool get isDownloading => _isDownloading;
  String? get activeDownloadUrl => _activeDownloadUrl;
  int get receivedBytes => _receivedBytes;
  int get totalBytes => _totalBytes;
  String? get downloadedPath => _downloadedPath;
  String? get lastError => _lastError;

  bool isDownloadingAsset(AppReleaseAsset? asset) =>
      _isDownloading && asset != null && _activeDownloadUrl == asset.downloadUrl;

  void clearError() {
    if (_lastError == null) return;
    _lastError = null;
    notifyListeners();
  }

  void cancelDownload() {
    _activeCancelToken?.cancel();
  }

  /// Selects the best APK asset matching [supportedAbis], falling back to a universal APK.
  static AppReleaseAsset? selectBestAsset(
    List<AppReleaseAsset> assets,
    List<String> supportedAbis, {
    bool betaChannel = false,
  }) {
    final apks = assets.where((a) {
      final lower = a.name.toLowerCase();
      return lower.endsWith('.apk') && lower.contains('beta') == betaChannel;
    }).toList();
    if (apks.isEmpty) return null;

    for (final abi in supportedAbis) {
      final token = abi.toLowerCase().trim();
      final underscoreToken = token.replaceAll('-', '_');
      // `_` may join an ABI suffix (x86_64), `-` is a real separator.
      final exact = RegExp('(^|[^a-z0-9])${RegExp.escape(token)}(?![a-z0-9_])');
      final exactUnderscore =
          RegExp('(^|[^a-z0-9])${RegExp.escape(underscoreToken)}(?![a-z0-9_])');
      for (final asset in apks) {
        final lower = asset.name.toLowerCase();
        if (exact.hasMatch(lower) || exactUnderscore.hasMatch(lower)) {
          return asset;
        }
      }
    }

    for (final asset in apks) {
      final lower = asset.name.toLowerCase();
      final hasOtherAbi = _knownAbis.any(
        (abi) => lower.contains(abi) || lower.contains(abi.replaceAll('-', '_')),
      );
      if (!hasOtherAbi) return asset;
    }
    return null;
  }

  Future<bool> canInstallUpdates() async {
    try {
      return await _channel.invokeMethod<bool>('canInstallUpdates') ?? false;
    } catch (_) {
      return false;
    }
  }

  Future<bool> openInstallPermissionSettings() async {
    try {
      return await _channel.invokeMethod<bool>('openInstallUnknownAppsSettings') ?? false;
    } catch (_) {
      return false;
    }
  }

  Future<String?> downloadApk(
    AppReleaseAsset asset, {
    void Function(int receivedBytes, int totalBytes)? onProgress,
    CancelToken? cancelToken,
  }) async {
    final updatesDir = await UpdateCache.instance.updatesDirectory(create: true);
    if (updatesDir == null) return null;

    // Only one update APK is allowed in the cache. Any completed APK from an
    // earlier release is removed before the new download starts.
    await UpdateCache.instance.clearCachedApks(includeParts: false);

    final safeName = UpdateCache.cacheFileName(asset.name, asset.downloadUrl);
    final targetPath = '${updatesDir.path}${Platform.pathSeparator}$safeName';
    final tmpPath = '$targetPath.part';
    final tmpFile = File(tmpPath);
    if (await tmpFile.exists()) {
      await tmpFile.delete();
    }

    final dio = Dio(
      BaseOptions(
        connectTimeout: const Duration(seconds: 15),
        receiveTimeout: const Duration(minutes: 5),
        headers: const {'User-Agent': 'Dab-Browser-Updater'},
      ),
    );
    try {
      await dio.download(
        asset.downloadUrl,
        tmpPath,
        cancelToken: cancelToken,
        onReceiveProgress: (received, total) {
          final resolvedTotal = total > 0 ? total : asset.sizeBytes;
          onProgress?.call(received, resolvedTotal);
        },
      );
      final targetFile = File(targetPath);
      if (await targetFile.exists()) {
        await targetFile.delete();
      }
      await tmpFile.rename(targetPath);
      return targetPath;
    } catch (_) {
      if (await tmpFile.exists()) {
        try { await tmpFile.delete(); } catch (_) {}
      }
      return null;
    } finally {
      dio.close(force: true);
    }
  }

  Future<String?> cachedApkPath(AppReleaseAsset asset) => UpdateCache.instance.findCachedApk(
        asset.name,
        asset.sizeBytes,
        downloadUrl: asset.downloadUrl,
      );

  Future<AppUpdateInstallStatus> installDownloadedApk(
    String filePath, {
    String? expectedSha256,
  }) async {
    try {
      final code = await _channel.invokeMethod<String>('installUpdateApk', {
        'filePath': filePath,
        'sha256': expectedSha256,
      });
      final status = AppUpdateInstallStatus.fromNativeCode(code);
      if (status == AppUpdateInstallStatus.launched) {
        unawaited(clearUpdateNotification());
      }
      return status;
    } catch (_) {
      return AppUpdateInstallStatus.installError;
    }
  }

  /// Starts (or joins) a persistent background APK download that survives
  /// leaving the Update screen or minimizing the app, with live Android
  /// notification bar progress.
  Future<String?> startBackgroundDownload(
    AppReleaseAsset asset, {
    String? versionLabel,
  }) async {
    if (_isDownloading && _activeDownloadUrl == asset.downloadUrl) {
      return null;
    }
    if (_isDownloading) {
      _activeCancelToken?.cancel();
    }

    final token = CancelToken();
    _activeCancelToken = token;
    _activeDownloadUrl = asset.downloadUrl;
    _isDownloading = true;
    _receivedBytes = 0;
    _totalBytes = asset.sizeBytes;
    _downloadedPath = null;
    _lastError = null;
    _lastNotifyPercent = -1;
    _lastNotifyAt = DateTime.fromMillisecondsSinceEpoch(0);
    notifyListeners();

    final title = (versionLabel != null && versionLabel.isNotEmpty)
        ? 'Updating to $versionLabel'
        : 'Updating Dab Browser';
    unawaited(_showUpdateNotification(
      title: title,
      text: 'Starting download…',
      max: asset.sizeBytes > 0 ? 100 : 0,
      progress: 0,
      ongoing: true,
    ));

    final path = await downloadApk(
      asset,
      cancelToken: token,
      onProgress: (r, t) {
        if (_activeCancelToken != token) return;
        _receivedBytes = r;
        _totalBytes = t;
        notifyListeners();
        _maybePostProgressNotification(title: title, received: r, total: t);
      },
    );

    if (_activeCancelToken != token) return path;

    _isDownloading = false;
    _activeCancelToken = null;
    if (token.isCancelled) {
      _lastError = null;
      _activeDownloadUrl = null;
      unawaited(clearUpdateNotification());
      notifyListeners();
      return null;
    }

    if (path == null) {
      _lastError = 'Download failed. Check your connection and try again.';
      unawaited(clearUpdateNotification());
      notifyListeners();
      return null;
    }

    _downloadedPath = path;
    _receivedBytes = _totalBytes > 0 ? _totalBytes : _receivedBytes;
    unawaited(_showUpdateNotification(
      title: 'Update ready to install',
      text: (versionLabel != null && versionLabel.isNotEmpty)
          ? 'Tap to install $versionLabel'
          : 'Tap to return to Dab Browser and install',
      max: 0,
      progress: 0,
      ongoing: false,
    ));
    notifyListeners();
    return path;
  }

  void _maybePostProgressNotification({
    required String title,
    required int received,
    required int total,
  }) {
    final now = DateTime.now();
    final pct = total > 0 ? ((received * 100) / total).floor().clamp(0, 100) : -1;
    final elapsedMs = now.difference(_lastNotifyAt).inMilliseconds;
    if (pct == _lastNotifyPercent && elapsedMs < 500) return;
    if (elapsedMs < 300 && pct < 100) return;
    _lastNotifyAt = now;
    _lastNotifyPercent = pct;

    final recMb = (received / (1024 * 1024)).toStringAsFixed(1);
    final text = total > 0
        ? '$pct% • $recMb / ${(total / (1024 * 1024)).toStringAsFixed(1)} MB'
        : '$recMb MB downloaded';
    unawaited(_showUpdateNotification(
      title: title,
      text: text,
      max: total > 0 ? 100 : 0,
      progress: pct > 0 ? pct : 0,
      ongoing: true,
    ));
  }

  Future<void> _showUpdateNotification({
    required String title,
    required String text,
    required int max,
    required int progress,
    required bool ongoing,
  }) async {
    try {
      await _channel.invokeMethod('updateAppUpdateNotification', {
        'title': title,
        'text': text,
        'max': max,
        'progress': progress,
        'ongoing': ongoing,
      });
    } catch (_) {}
  }

  Future<void> clearUpdateNotification() async {
    try {
      await _channel.invokeMethod('clearAppUpdateNotification');
    } catch (_) {}
  }
}
