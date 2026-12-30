import 'dart:async';
import 'package:flutter/material.dart';
import 'package:phosphoricons_flutter/phosphoricons_flutter.dart';
import '../../../theme/tokens/app_colors.dart';
import '../../../theme/tokens/app_radius.dart';
import '../../../theme/tokens/app_spacing.dart';
import '../../../theme/tokens/app_typography.dart';
import '../../settings/services/search_engine_settings_service.dart';
import '../models/history_item.dart';
import '../models/search_engine.dart';
import '../services/history_service.dart';
import '../services/recent_searches_service.dart';
import '../services/search_suggestions_service.dart';

/// Full-screen search/omnibox experience shared by the Home search box and
/// the toolbar URL bar, with an inline monochrome search engine dropdown,
/// voice search, up to 7 recent searches/history items, and live suggestions.
class BrowserSearchOverlay extends StatefulWidget {
  final String initialText;
  final bool isHome;
  final bool isPrivate;
  final SearchEngine initialEngine;
  final double initialTopOffset;
  final double initialScale;
  final Animation<double>? routeAnimation;
  final Future<String?> Function()? onVoiceSearch;

  const BrowserSearchOverlay({
    super.key,
    this.initialText = '',
    this.isHome = false,
    this.isPrivate = false,
    this.initialEngine = SearchEngine.google,
    this.initialTopOffset = 0,
    this.initialScale = 0.96,
    this.routeAnimation,
    this.onVoiceSearch,
  });

  static const int maxHistoryRows = RecentSearchesService.maxItems;

  /// Pushes the overlay with a single unified route-driven animation so the
  /// pill glides smoothly from its source position (home, top bar, or bottom
  /// bar) to the top slot on open and reverses smoothly on dismiss.
  static Future<String?> show(
    BuildContext context, {
    String initialText = '',
    bool isHome = false,
    bool isPrivate = false,
    required SearchEngine initialEngine,
    double initialTopOffset = 0,
    double initialScale = 0.96,
    Future<String?> Function()? onVoiceSearch,
  }) {
    return Navigator.of(context).push<String>(
      PageRouteBuilder<String>(
        transitionDuration: const Duration(milliseconds: 260),
        reverseTransitionDuration: const Duration(milliseconds: 200),
        pageBuilder: (ctx, animation, secondaryAnimation) => BrowserSearchOverlay(
          initialText: initialText,
          isHome: isHome,
          isPrivate: isPrivate,
          initialEngine: initialEngine,
          initialTopOffset: initialTopOffset,
          initialScale: initialScale,
          routeAnimation: animation,
          onVoiceSearch: onVoiceSearch,
        ),
        transitionsBuilder: (ctx, animation, secondaryAnimation, child) => child,
      ),
    );
  }

  @override
  State<BrowserSearchOverlay> createState() => _BrowserSearchOverlayState();
}

class _BrowserSearchOverlayState extends State<BrowserSearchOverlay> {
  late final TextEditingController _controller;
  late final FocusNode _focusNode;
  late SearchEngine _selectedEngine;
  List<SearchSuggestionItem> _suggestions = const [];
  Timer? _debounceTimer;
  int _requestId = 0;
  bool _hasEdited = false;
  bool _focusRequested = false;

  @override
  void initState() {
    super.initState();
    _selectedEngine = widget.initialEngine;
    _controller = TextEditingController(text: widget.initialText);
    _focusNode = FocusNode();
    _controller.addListener(_onTextChanged);
    RecentSearchesService.instance.addListener(_onHistoryChanged);
    HistoryService.instance.addListener(_onHistoryChanged);

    final anim = widget.routeAnimation;
    if (anim != null && anim.status != AnimationStatus.completed) {
      // Request keyboard focus once the pill finishes gliding into place so
      // IME resizing never drops frames mid-transition.
      anim.addStatusListener(_onRouteAnimationStatus);
    } else {
      WidgetsBinding.instance.addPostFrameCallback((_) => _requestInitialFocus());
    }
  }

  void _onRouteAnimationStatus(AnimationStatus status) {
    if (status == AnimationStatus.completed) {
      widget.routeAnimation?.removeStatusListener(_onRouteAnimationStatus);
      _requestInitialFocus();
    }
  }

  void _requestInitialFocus() {
    if (!mounted || _focusRequested) return;
    _focusRequested = true;
    _focusNode.requestFocus();
    if (!widget.isHome && widget.initialText.isNotEmpty) {
      _controller.selection = TextSelection(
        baseOffset: 0,
        extentOffset: widget.initialText.length,
      );
    }
  }

  @override
  void dispose() {
    widget.routeAnimation?.removeStatusListener(_onRouteAnimationStatus);
    _debounceTimer?.cancel();
    _controller.removeListener(_onTextChanged);
    RecentSearchesService.instance.removeListener(_onHistoryChanged);
    HistoryService.instance.removeListener(_onHistoryChanged);
    _controller.dispose();
    _focusNode.dispose();
    super.dispose();
  }

  void _onHistoryChanged() {
    if (mounted) setState(() {});
  }

  void _onTextChanged() {
    final text = _controller.text;
    if (!_hasEdited && text != widget.initialText) {
      _hasEdited = true;
    }
    setState(() {});
    _debounceTimer?.cancel();
    final trimmed = text.trim();
    if (!_hasEdited || trimmed.isEmpty) {
      _requestId++;
      if (_suggestions.isNotEmpty) {
        setState(() => _suggestions = const []);
      }
      return;
    }
    _debounceTimer = Timer(
      const Duration(milliseconds: 180),
      () => _fetchSuggestions(text),
    );
  }

  Future<void> _fetchSuggestions(String rawText) async {
    final enabled = SearchEngineSettingsService.instance.settings.searchSuggestions;
    final trimmed = rawText.trim();
    if (!enabled || trimmed.isEmpty) {
      if (mounted) setState(() => _suggestions = const []);
      return;
    }
    final reqId = ++_requestId;
    final items = await SearchSuggestionsService.instance.getSuggestions(
      trimmed,
      _selectedEngine,
      includeRemote: !widget.isPrivate,
    );
    if (!mounted || reqId != _requestId || _controller.text != rawText) return;
    setState(() => _suggestions = items);
  }

  void _submit(String raw) {
    final trimmed = raw.trim();
    if (trimmed.isEmpty) return;
    _debounceTimer?.cancel();
    _focusNode.unfocus();
    Navigator.of(context).pop(trimmed);
  }

  void _fillQuery(String text) {
    _hasEdited = true;
    _controller.value = TextEditingValue(
      text: text,
      selection: TextSelection.collapsed(offset: text.length),
    );
    _focusNode.requestFocus();
  }

  Future<void> _selectEngine(SearchEngine engine) async {
    if (_selectedEngine == engine) return;
    setState(() => _selectedEngine = engine);
    unawaited(
      SearchEngineSettingsService.instance.updateSettings(
        (cur) => cur.copyWith(defaultEngine: engine),
      ),
    );
    if (_hasEdited && _controller.text.trim().isNotEmpty) {
      await _fetchSuggestions(_controller.text);
    }
  }

  Future<void> _handleVoiceSearch() async {
    final callback = widget.onVoiceSearch;
    if (callback == null) return;
    final spoken = await callback();
    final query = spoken?.trim() ?? '';
    if (!mounted || query.isEmpty) return;
    _submit(query);
  }

  List<SearchEngine> _availableEngines() {
    final settings = SearchEngineSettingsService.instance.settings;
    final list = List<SearchEngine>.from(settings.orderedActiveEngines);
    if (settings.customEngineUrl.trim().isNotEmpty && !list.contains(SearchEngine.custom)) {
      list.add(SearchEngine.custom);
    }
    if (!list.contains(_selectedEngine)) {
      list.insert(0, _selectedEngine);
    }
    return list;
  }

  List<_OverlayEntryItem> _buildHistoryRows() {
    final rows = <_OverlayEntryItem>[];
    final seen = <String>{};

    // Prioritize recent search queries (up to 7).
    for (final q in RecentSearchesService.instance.queries) {
      final norm = q.trim().toLowerCase();
      if (norm.isNotEmpty && seen.add('q:$norm')) {
        rows.add(_OverlayEntryItem.recentSearch(q));
        if (rows.length >= BrowserSearchOverlay.maxHistoryRows) return rows;
      }
    }

    // Fill remaining slots (up to combined max of 7) with recently visited pages.
    for (final HistoryItem h in HistoryService.instance.items) {
      if (HistoryService.isHomeUrl(h.url)) continue;
      final normUrl = HistoryService.normalizeUrl(h.url);
      if (seen.add('u:$normUrl')) {
        rows.add(_OverlayEntryItem.historyPage(h));
        if (rows.length >= BrowserSearchOverlay.maxHistoryRows) return rows;
      }
    }
    return rows;
  }

  List<_OverlayEntryItem> _buildSuggestionRows() {
    final queryLower = _controller.text.trim().toLowerCase();
    final rows = <_OverlayEntryItem>[];
    final seen = <String>{};

    for (final q in RecentSearchesService.instance.queries) {
      if (q.toLowerCase().contains(queryLower) && seen.add('q:${q.toLowerCase()}')) {
        rows.add(_OverlayEntryItem.recentSearch(q));
        if (rows.length >= 3) break;
      }
    }

    for (final s in _suggestions) {
      final key = s.isUrl && s.subtitle != null
          ? 'u:${HistoryService.normalizeUrl(s.subtitle!)}'
          : 'q:${s.text.trim().toLowerCase()}';
      if (seen.add(key)) {
        rows.add(_OverlayEntryItem.suggestion(s));
        if (rows.length >= BrowserSearchOverlay.maxHistoryRows) break;
      }
    }
    return rows;
  }

  @override
  Widget build(BuildContext context) {
    final colorScheme = Theme.of(context).colorScheme;
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final darkStyle = isDark || widget.isPrivate;

    final bgColor = darkStyle ? AppColors.homeBackgroundDark : AppColors.homeBackgroundLight;
    final pillBg = darkStyle ? const Color(0xFF131722) : colorScheme.surfaceContainerLowest;
    final engineChipBg = darkStyle ? const Color(0xFF1E2433) : const Color(0xFFF1F5F9);
    final engineChipBorder = darkStyle ? const Color(0xFF334155) : const Color(0xFFE2E8F0);
    final borderColor = widget.isPrivate
        ? Colors.white.withValues(alpha: 0.45)
        : (isDark
            ? const Color(0xFF272E3F)
            : colorScheme.outlineVariant.withValues(alpha: 0.45));
    final textColor = darkStyle ? Colors.white : colorScheme.onSurface;
    final subColor = darkStyle ? const Color(0xFF94A3B8) : colorScheme.onSurfaceVariant;

    final showSuggestions = _hasEdited && _controller.text.trim().isNotEmpty;
    final rows = showSuggestions ? _buildSuggestionRows() : _buildHistoryRows();
    final hasRecentSearches = RecentSearchesService.instance.queries.isNotEmpty;

    final pill = Padding(
      padding: const EdgeInsets.fromLTRB(AppSpacing.x3, AppSpacing.x3, AppSpacing.x3, AppSpacing.x2),
      child: _buildSearchPill(
        pillBg: pillBg,
        engineChipBg: engineChipBg,
        engineChipBorder: engineChipBorder,
        borderColor: borderColor,
        textColor: textColor,
        subColor: subColor,
        darkStyle: darkStyle,
      ),
    );

    final listContent = ListView(
      keyboardDismissBehavior: ScrollViewKeyboardDismissBehavior.onDrag,
      padding: const EdgeInsets.only(top: AppSpacing.x1, bottom: AppSpacing.x4),
      children: [
        if (!showSuggestions && rows.isNotEmpty)
          Padding(
            padding: const EdgeInsets.fromLTRB(AppSpacing.x4, AppSpacing.x2, AppSpacing.x3, AppSpacing.x1),
            child: Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Text(
                  'History',
                  style: AppTypography.bodySm.copyWith(
                    fontWeight: FontWeight.w600,
                    color: subColor,
                  ),
                ),
                if (hasRecentSearches)
                  TextButton(
                    onPressed: () => unawaited(RecentSearchesService.instance.clearAll()),
                    style: TextButton.styleFrom(
                      visualDensity: VisualDensity.compact,
                      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
                    ),
                    child: Text(
                      'Clear searches',
                      style: AppTypography.bodyXs.copyWith(
                        color: subColor,
                        fontWeight: FontWeight.w500,
                      ),
                    ),
                  ),
              ],
            ),
          ),
        for (final row in rows)
          _buildRow(row, textColor: textColor, subColor: subColor, darkStyle: darkStyle),
      ],
    );

    final anim = widget.routeAnimation;
    final scaffold = Scaffold(
      backgroundColor: Colors.transparent,
      resizeToAvoidBottomInset: true,
      body: SafeArea(
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            if (anim != null)
              AnimatedBuilder(
                animation: anim,
                builder: (context, child) {
                  final t = Curves.easeOutQuart.transform(anim.value);
                  final offsetY = widget.initialTopOffset * (1.0 - t);
                  final scale = widget.initialScale + (1.0 - widget.initialScale) * t;
                  return Transform.translate(
                    offset: Offset(0, offsetY),
                    child: Transform.scale(
                      scale: scale,
                      alignment: Alignment.center,
                      child: child,
                    ),
                  );
                },
                child: pill,
              )
            else
              pill,
            Expanded(
              child: anim != null
                  ? AnimatedBuilder(
                      animation: anim,
                      builder: (context, child) {
                        final listT = CurvedAnimation(
                          parent: anim,
                          curve: const Interval(0.18, 1.0, curve: Curves.easeOutCubic),
                          reverseCurve: Curves.easeIn,
                        ).value;
                        return Opacity(
                          opacity: listT,
                          child: Transform.translate(
                            offset: Offset(0, 18.0 * (1.0 - listT)),
                            child: child,
                          ),
                        );
                      },
                      child: listContent,
                    )
                  : listContent,
            ),
          ],
        ),
      ),
    );

    if (anim == null) {
      return ColoredBox(color: bgColor, child: scaffold);
    }

    return AnimatedBuilder(
      animation: anim,
      builder: (context, child) {
        final bgT = Curves.easeOutCubic.transform(anim.value);
        return ColoredBox(
          color: bgColor.withValues(alpha: bgT),
          child: child,
        );
      },
      child: scaffold,
    );
  }

  Widget _buildSearchPill({
    required Color pillBg,
    required Color engineChipBg,
    required Color engineChipBorder,
    required Color borderColor,
    required Color textColor,
    required Color subColor,
    required bool darkStyle,
  }) {
    final engines = _availableEngines();
    final hasText = _controller.text.isNotEmpty;
    final menuBg = darkStyle ? const Color(0xFF161B26) : Colors.white;

    return Container(
      height: 52,
      decoration: BoxDecoration(
        color: pillBg,
        borderRadius: BorderRadius.circular(AppRadius.pill),
        border: Border.all(color: borderColor, width: 1.0),
        boxShadow: [
          BoxShadow(
            color: darkStyle
                ? Colors.black.withValues(alpha: 0.28)
                : const Color(0xFF0F172A).withValues(alpha: 0.05),
            blurRadius: 12,
            offset: const Offset(0, 3),
          ),
        ],
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.center,
        children: [
          const SizedBox(width: 7),
          PopupMenuButton<SearchEngine>(
            tooltip: 'Change search engine',
            initialValue: _selectedEngine,
            offset: const Offset(0, 46),
            color: menuBg,
            elevation: 8,
            shape: RoundedRectangleBorder(
              borderRadius: BorderRadius.circular(16),
              side: BorderSide(color: borderColor),
            ),
            onSelected: (engine) => unawaited(_selectEngine(engine)),
            itemBuilder: (ctx) => [
              for (final engine in engines)
                PopupMenuItem<SearchEngine>(
                  value: engine,
                  height: 46,
                  child: Row(
                    children: [
                      _buildMonochromeEngineBadge(
                        engine,
                        size: 30,
                        bg: engineChipBg,
                        border: engineChipBorder,
                        fg: textColor,
                      ),
                      const SizedBox(width: 12),
                      Expanded(
                        child: Text(
                          engine.displayName,
                          style: AppTypography.bodyMd.copyWith(
                            color: textColor,
                            fontWeight: engine == _selectedEngine ? FontWeight.w700 : FontWeight.w500,
                          ),
                        ),
                      ),
                      if (engine == _selectedEngine)
                        Icon(PhosphorIcons.check, size: 16, color: textColor),
                    ],
                  ),
                ),
            ],
            child: Container(
              height: 36,
              padding: const EdgeInsets.only(left: 11, right: 8),
              decoration: BoxDecoration(
                color: engineChipBg,
                borderRadius: BorderRadius.circular(AppRadius.pill),
                border: Border.all(color: engineChipBorder, width: 1.0),
              ),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.center,
                children: [
                  Text(
                    _selectedEngine.badgeGlyph,
                    style: TextStyle(
                      fontFamily: 'Inter',
                      fontSize: 15,
                      fontWeight: FontWeight.w700,
                      height: 1.0,
                      color: textColor,
                    ),
                  ),
                  const SizedBox(width: 4),
                  Icon(PhosphorIcons.caretDown, size: 11, color: subColor),
                ],
              ),
            ),
          ),
          const SizedBox(width: 10),
          Expanded(
            child: TextField(
              controller: _controller,
              focusNode: _focusNode,
              keyboardType: TextInputType.url,
              textInputAction: TextInputAction.search,
              autocorrect: false,
              maxLines: 1,
              textAlignVertical: TextAlignVertical.center,
              onSubmitted: _submit,
              style: AppTypography.bodyLg.copyWith(
                fontSize: 15,
                color: textColor,
                fontWeight: FontWeight.w500,
                height: 1.2,
              ),
              decoration: InputDecoration(
                isDense: true,
                filled: false,
                fillColor: Colors.transparent,
                border: InputBorder.none,
                enabledBorder: InputBorder.none,
                focusedBorder: InputBorder.none,
                hintText: 'Search ${_selectedEngine.displayName} or type URL',
                hintStyle: AppTypography.bodyLg.copyWith(
                  fontSize: 15,
                  color: subColor,
                  fontWeight: FontWeight.w400,
                  height: 1.2,
                ),
                contentPadding: EdgeInsets.zero,
              ),
            ),
          ),
          if (hasText)
            IconButton(
              tooltip: 'Clear',
              onPressed: () {
                _hasEdited = true;
                _controller.clear();
                setState(() => _suggestions = const []);
              },
              icon: Icon(PhosphorIcons.xCircle, size: 19, color: subColor),
              style: IconButton.styleFrom(
                minimumSize: const Size(34, 34),
                padding: EdgeInsets.zero,
                tapTargetSize: MaterialTapTargetSize.shrinkWrap,
              ),
            ),
          if (widget.onVoiceSearch != null)
            Padding(
              padding: const EdgeInsets.only(right: 6),
              child: IconButton(
                tooltip: 'Voice search',
                onPressed: _handleVoiceSearch,
                icon: Icon(PhosphorIcons.microphone, size: 20, color: textColor),
                style: IconButton.styleFrom(
                  minimumSize: const Size(36, 36),
                  padding: EdgeInsets.zero,
                  tapTargetSize: MaterialTapTargetSize.shrinkWrap,
                ),
              ),
            )
          else
            const SizedBox(width: 12),
        ],
      ),
    );
  }

  Widget _buildMonochromeEngineBadge(
    SearchEngine engine, {
    required double size,
    required Color bg,
    required Color border,
    required Color fg,
  }) {
    return Container(
      width: size,
      height: size,
      decoration: BoxDecoration(
        color: bg,
        borderRadius: BorderRadius.circular(size * 0.28),
        border: Border.all(color: border),
      ),
      alignment: Alignment.center,
      child: Text(
        engine.badgeGlyph,
        style: TextStyle(
          fontFamily: 'Inter',
          fontSize: size * 0.46,
          fontWeight: FontWeight.w600,
          height: 1.0,
          color: fg,
        ),
      ),
    );
  }

  Widget _buildRow(
    _OverlayEntryItem item, {
    required Color textColor,
    required Color subColor,
    required bool darkStyle,
  }) {
    final host = item.subtitle != null ? (Uri.tryParse(item.subtitle!)?.host ?? item.subtitle!) : null;
    final cleanSubtitle = host != null && host.startsWith('www.') ? host.substring(4) : host;

    return InkWell(
      onTap: () => _submit(item.submitValue),
      onLongPress: item.isRecentSearch
          ? () => unawaited(RecentSearchesService.instance.removeQuery(item.title))
          : null,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: AppSpacing.x4, vertical: 12),
        child: Row(
          children: [
            _buildLeadingIcon(item, subColor: subColor, darkStyle: darkStyle),
            const SizedBox(width: 14),
            Expanded(
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    item.title,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: AppTypography.bodyLg.copyWith(
                      fontSize: 15,
                      color: textColor,
                      fontWeight: FontWeight.w500,
                      height: 1.25,
                    ),
                  ),
                  if (cleanSubtitle != null && cleanSubtitle.isNotEmpty) ...[
                    const SizedBox(height: 2),
                    Text(
                      cleanSubtitle,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: AppTypography.bodyXs.copyWith(
                        fontSize: 12.5,
                        color: subColor,
                        height: 1.2,
                      ),
                    ),
                  ],
                ],
              ),
            ),
            IconButton(
              tooltip: 'Insert into search box',
              onPressed: () => _fillQuery(item.fillValue),
              icon: Icon(PhosphorIcons.arrowUpLeft, size: 18, color: subColor),
              style: IconButton.styleFrom(
                minimumSize: const Size(36, 36),
                tapTargetSize: MaterialTapTargetSize.shrinkWrap,
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildLeadingIcon(
    _OverlayEntryItem item, {
    required Color subColor,
    required bool darkStyle,
  }) {
    if (item.isRecentSearch) {
      return SizedBox(
        width: 28,
        height: 28,
        child: Center(
          child: Icon(PhosphorIcons.clockCounterClockwise, size: 20, color: subColor),
        ),
      );
    }
    if (item.isUrl) {
      final host = Uri.tryParse(item.submitValue)?.host ?? '';
      final faviconUrl = host.isNotEmpty
          ? 'https://www.google.com/s2/favicons?domain=$host&sz=64'
          : '';
      return Container(
        width: 28,
        height: 28,
        decoration: BoxDecoration(
          color: darkStyle ? const Color(0xFF1E2433) : const Color(0xFFF1F5F9),
          borderRadius: BorderRadius.circular(8),
        ),
        clipBehavior: Clip.antiAlias,
        child: faviconUrl.isNotEmpty
            ? Image.network(
                faviconUrl,
                width: 20,
                height: 20,
                fit: BoxFit.contain,
                errorBuilder: (_, _, _) => Icon(PhosphorIcons.globe, size: 16, color: subColor),
              )
            : Icon(PhosphorIcons.globe, size: 16, color: subColor),
      );
    }
    return SizedBox(
      width: 28,
      height: 28,
      child: Center(
        child: Icon(PhosphorIcons.magnifyingGlass, size: 19, color: subColor),
      ),
    );
  }
}

class _OverlayEntryItem {
  final String title;
  final String? subtitle;
  final String submitValue;
  final String fillValue;
  final bool isRecentSearch;
  final bool isUrl;

  const _OverlayEntryItem({
    required this.title,
    this.subtitle,
    required this.submitValue,
    required this.fillValue,
    this.isRecentSearch = false,
    this.isUrl = false,
  });

  factory _OverlayEntryItem.recentSearch(String query) => _OverlayEntryItem(
        title: query,
        submitValue: query,
        fillValue: query,
        isRecentSearch: true,
      );

  factory _OverlayEntryItem.historyPage(HistoryItem item) => _OverlayEntryItem(
        title: item.title.isNotEmpty ? item.title : item.url,
        subtitle: item.url,
        submitValue: item.url,
        fillValue: item.url,
        isUrl: true,
      );

  factory _OverlayEntryItem.suggestion(SearchSuggestionItem item) => _OverlayEntryItem(
        title: item.text,
        subtitle: item.subtitle,
        submitValue: item.isUrl && item.subtitle != null ? item.subtitle! : item.text,
        fillValue: item.isUrl && item.subtitle != null ? item.subtitle! : item.text,
        isUrl: item.isUrl,
      );
}
