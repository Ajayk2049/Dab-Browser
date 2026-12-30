import 'dart:async';
import 'dart:convert';
import 'package:flutter/foundation.dart';
import '../utils/storage_persistence_helper.dart';

/// Persists the user's most recent search queries (up to [maxItems]).
class RecentSearchesService extends ChangeNotifier {
  static final RecentSearchesService instance = RecentSearchesService._internal();

  RecentSearchesService._internal();

  static const String _fileName = 'recent_searches.json';
  static const int maxItems = 7;

  final List<String> _queries = [];
  bool _isInitialized = false;

  List<String> get queries => List.unmodifiable(_queries);

  Future<void> init() async {
    if (_isInitialized) return;
    _isInitialized = true;
    try {
      final content = await StoragePersistenceHelper.readInternalOnly(_fileName);
      if (content != null && content.trim().isNotEmpty) {
        final decoded = jsonDecode(content);
        if (decoded is List) {
          _queries.clear();
          final seen = <String>{};
          for (final item in decoded) {
            final q = item.toString().trim();
            if (q.isNotEmpty && seen.add(q.toLowerCase())) {
              _queries.add(q);
              if (_queries.length >= maxItems) break;
            }
          }
          notifyListeners();
        }
      }
    } catch (e) {
      debugPrint('RecentSearchesService.init error: $e');
    }
  }

  /// Records a search query at the top of the list (deduplicated, capped at 7).
  Future<void> recordSearch(String rawQuery) async {
    final q = rawQuery.trim();
    if (q.isEmpty) return;
    _queries.removeWhere((item) => item.toLowerCase() == q.toLowerCase());
    _queries.insert(0, q);
    if (_queries.length > maxItems) {
      _queries.removeRange(maxItems, _queries.length);
    }
    notifyListeners();
    await _persist();
  }

  /// Removes a single saved query.
  Future<void> removeQuery(String query) async {
    final lower = query.trim().toLowerCase();
    _queries.removeWhere((item) => item.toLowerCase() == lower);
    notifyListeners();
    await _persist();
  }

  /// Clears all saved search queries.
  Future<void> clearAll() async {
    _queries.clear();
    notifyListeners();
    await _persist();
  }

  Future<void> _persist() async {
    try {
      await StoragePersistenceHelper.writeInternalOnly(_fileName, jsonEncode(_queries));
    } catch (e) {
      debugPrint('RecentSearchesService._persist error: $e');
    }
  }
}
