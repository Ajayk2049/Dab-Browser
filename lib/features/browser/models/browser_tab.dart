import '../utils/url_helper.dart';
import '../widgets/gecko_browser_view.dart';
import 'browser_page_error.dart';

/// Immutable snapshot of one open tab, as rendered by the tabs sheet.
/// Complies with rules.md §13, §29.1, and §29.2 (< 200 lines).
class BrowserTabInfo {
  final String id;
  final String title;
  final String url;
  final bool isActive;
  final bool isPrivate;
  final bool isPlayingMedia;

  const BrowserTabInfo({
    required this.id,
    required this.title,
    required this.url,
    required this.isActive,
    this.isPrivate = false,
    this.isPlayingMedia = false,
  });

  /// Page title, falling back to the host so a tab is never a blank row.
  String get displayTitle {
    final internalTitle = internalPageTitle(url);
    if (internalTitle != null) return internalTitle;

    final trimmed = title.trim();
    if (trimmed.isNotEmpty) return trimmed;

    if (url == 'Welcome to Dab Browser' || url == 'dab.app/home' || url.isEmpty) {
      return isPrivate ? 'Private Tab' : 'Home';
    }

    final host = Uri.tryParse(url)?.host ?? '';
    if (host.isNotEmpty) return host;

    return isPrivate ? 'New Private Tab' : 'New tab';
  }

  String get displayUrl => (url.isEmpty || url == 'Welcome to Dab Browser' || url == 'dab.app/home')
      ? 'Welcome to Dab Browser'
      : url;

  static String? internalPageTitle(String url) {
    switch (url) {
      case 'dab://settings':
        return 'Settings';
      case 'dab://downloads':
        return 'Downloads';
      case 'dab://bookmarks':
        return 'Bookmarks';
      case 'dab://history':
        return 'History';
      default:
        return null;
    }
  }
}

/// Live mutable tab state maintained by the browser screen.
class BrowserTabSession {
  BrowserTabSession({
    required this.id,
    required this.controller,
    required this.url,
    this.isPrivate = false,
    String? persistKey,
    this.parentTabId,
    this.parentIsPrivate = false,
    int? lastAccessedAtMs,
  })  : persistKey = (persistKey != null && persistKey.isNotEmpty) ? persistKey : id,
        requestedUrl = UrlHelper.isDisplayableWebUrl(url) ? url : '',
        lastAccessedAtMs = lastAccessedAtMs ?? DateTime.now().millisecondsSinceEpoch;

  final String id;
  /// Stable key across cold restarts used for per-tab SessionState storage.
  /// Separate from [id] so ephemeral runtime tab IDs still prevent ghosting.
  final String persistKey;
  final GeckoBrowserController controller;
  final bool isPrivate;

  /// Parent tab that spawned this tab via "Open in new tab" (or similar).
  /// Back-pressing on this tab's initial page closes it and returns here.
  String? parentTabId;
  bool parentIsPrivate;

  /// Last user-intended destination. Kept across errors, blank commits and
  /// external-scheme prompts so retries always target the right page.
  String requestedUrl;
  /// Last URL that actually committed in GeckoView. Preserved across
  /// failed navigations so pressing Back on an error screen reveals the
  /// previous page (e.g. search results) even when canGoBack is false.
  String? lastCommittedUrl;
  String url;
  String title = '';
  int lastAccessedAtMs;
  bool isLoading = false;
  double progress = 0.0;
  String? error;
  BrowserPageError? pageError;
  bool canGoBack = false;
  bool canGoForward = false;
  bool isBookmarked = false;
  bool isLoaded = false;
  bool isDesktopMode = false;
  bool isPlayingMedia = false;
  /// True only for normal tabs restored from disk on cold start so fresh
  /// tabs/Home navigations never restore a stale saved SessionState.
  bool shouldRestoreSessionState = false;

  bool get isHome => url == 'Welcome to Dab Browser' || url == 'dab.app/home' || url.isEmpty;

  bool get isInternalPage => url.startsWith('dab://');

  BrowserTabInfo info({required bool isActive}) {
    String computedTitle;
    final internalTitle = BrowserTabInfo.internalPageTitle(url);
    if (internalTitle != null) {
      computedTitle = internalTitle;
    } else if (isHome) {
      computedTitle = isPrivate ? 'Private Tab' : 'Home';
    } else if (title.trim().isNotEmpty && title.trim().toLowerCase() != 'home') {
      computedTitle = title.trim();
    } else {
      final host = Uri.tryParse(url)?.host ?? '';
      computedTitle = host.isNotEmpty ? host : 'Web Page';
    }

    return BrowserTabInfo(
      id: id,
      title: computedTitle,
      url: url,
      isActive: isActive,
      isPrivate: isPrivate,
      isPlayingMedia: isPlayingMedia,
    );
  }
}

/// Snapshot of a recently closed normal tab for Undo & reopening.
class RecentlyClosedTab {
  final String url;
  final String title;
  final bool isDesktopMode;

  const RecentlyClosedTab({
    required this.url,
    required this.title,
    this.isDesktopMode = false,
  });

  String get displayTitle {
    final trimmed = title.trim();
    if (trimmed.isNotEmpty && trimmed.toLowerCase() != 'home') return trimmed;
    final host = Uri.tryParse(url)?.host ?? '';
    return host.isNotEmpty ? host : url;
  }
}
