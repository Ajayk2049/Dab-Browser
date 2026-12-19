import 'package:flutter/material.dart';
import 'package:phosphoricons_flutter/phosphoricons_flutter.dart';
import '../../browser/utils/platform_view_rendering.dart';
import '../models/backup_models.dart';
import '../services/backup_service.dart';
import '../services/web_extension_service.dart';

/// Shared interactive flow for picking, decrypting, previewing, and restoring a
/// `.dabbackup` archive. Reused by both `BackupRestoreScreen` and onboarding.
class BackupRestoreFlow {
  BackupRestoreFlow._();

  static Future<BackupRestoreResult?> pickAndRestore(
    BuildContext context, {
    bool isOnboarding = false,
  }) async {
    final BackupFileHandle? handle;
    try {
      handle = await BackupService.instance.pickBackupFile();
    } on BackupException catch (e) {
      if (context.mounted) _showErrorSnack(context, e.message);
      return null;
    } catch (e) {
      if (context.mounted) _showErrorSnack(context, 'Could not open backup file: $e');
      return null;
    }

    if (handle == null || !context.mounted) return null;

    String? password;
    Map<String, dynamic>? decodedData;
    if (handle.manifest.encrypted) {
      final unlock = await BackupPasswordSheet.show(context, handle: handle);
      if (unlock == null || !context.mounted) return null;
      password = unlock.password;
      decodedData = unlock.decodedData;
    } else {
      try {
        decodedData = await BackupService.instance.decodeBackup(handle);
      } on BackupException catch (e) {
        if (context.mounted) _showErrorSnack(context, e.message);
        return null;
      }
    }

    if (!context.mounted) return null;
    final choice = await BackupRestorePreviewSheet.show(
      context,
      handle: handle,
      defaultReplace: isOnboarding,
    );
    if (choice == null || !context.mounted) return null;

    try {
      final result = await BackupService.instance.restoreFromHandle(
        handle,
        sections: choice.sections,
        mode: choice.mode,
        password: password,
        preDecodedData: decodedData,
      );
      if (context.mounted) {
        await BackupRestoreSummaryDialog.show(
          context,
          result: result,
          isOnboarding: isOnboarding,
        );
      }
      return result;
    } on BackupException catch (e) {
      if (context.mounted) _showErrorSnack(context, e.message);
      return null;
    } catch (e) {
      if (context.mounted) _showErrorSnack(context, 'Restore failed: $e');
      return null;
    }
  }

  static void _showErrorSnack(BuildContext context, String message) {
    ScaffoldMessenger.of(context)
      ..hideCurrentSnackBar()
      ..showSnackBar(
        SnackBar(
          content: Text(message),
          behavior: SnackBarBehavior.floating,
        ),
      );
  }
}

class BackupUnlockResult {
  final String password;
  final Map<String, dynamic> decodedData;

  const BackupUnlockResult({required this.password, required this.decodedData});
}

class BackupPasswordSheet extends StatefulWidget {
  final BackupFileHandle handle;

  const BackupPasswordSheet({super.key, required this.handle});

  static Future<BackupUnlockResult?> show(
    BuildContext context, {
    required BackupFileHandle handle,
  }) {
    return showModalBottomSheet<BackupUnlockResult>(
      context: context,
      isScrollControlled: true,
      backgroundColor: Colors.transparent,
      sheetAnimationStyle: PlatformViewRendering.overlayAnimationStyle,
      builder: (_) => BackupPasswordSheet(handle: handle),
    );
  }

  @override
  State<BackupPasswordSheet> createState() => _BackupPasswordSheetState();
}

class _BackupPasswordSheetState extends State<BackupPasswordSheet> {
  final TextEditingController _controller = TextEditingController();
  bool _obscure = true;
  bool _checking = false;
  String? _error;

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  Future<void> _unlock() async {
    final pwd = _controller.text;
    if (pwd.isEmpty) {
      setState(() => _error = 'Enter your backup password');
      return;
    }
    setState(() {
      _checking = true;
      _error = null;
    });
    try {
      final decoded = await BackupService.instance.decodeBackup(
        widget.handle,
        password: pwd,
      );
      if (!mounted) return;
      Navigator.of(context).pop(BackupUnlockResult(password: pwd, decodedData: decoded));
    } on BackupException catch (e) {
      if (!mounted) return;
      setState(() {
        _error = e.message;
        _checking = false;
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final bg = isDark ? const Color(0xFF131722) : Colors.white;
    final fg = isDark ? Colors.white : const Color(0xFF0F172A);
    final muted = isDark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);
    final border = isDark ? const Color(0xFF272E3F) : const Color(0xFFE2E8F0);
    final fieldBg = isDark ? const Color(0xFF0C0E14) : const Color(0xFFF8FAFC);
    final bottomInset = MediaQuery.viewInsetsOf(context).bottom;

    return Padding(
      padding: EdgeInsets.only(bottom: bottomInset),
      child: ClipRRect(
        borderRadius: const BorderRadius.vertical(top: Radius.circular(24)),
        child: DecoratedBox(
          decoration: BoxDecoration(
            color: bg,
            border: Border(top: BorderSide(color: border)),
          ),
          child: SafeArea(
            top: false,
            child: Padding(
              padding: const EdgeInsets.fromLTRB(20, 12, 20, 20),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Center(
                    child: Container(
                      width: 36,
                      height: 4,
                      decoration: BoxDecoration(
                        color: isDark ? const Color(0xFF334155) : const Color(0xFFCBD5E1),
                        borderRadius: BorderRadius.circular(2),
                      ),
                    ),
                  ),
                  const SizedBox(height: 18),
                  Row(
                    children: [
                      Container(
                        width: 40,
                        height: 40,
                        decoration: BoxDecoration(
                          color: isDark ? const Color(0xFF1E2433) : const Color(0xFFF1F5F9),
                          borderRadius: BorderRadius.circular(12),
                          border: Border.all(color: border),
                        ),
                        child: Icon(PhosphorIcons.lockKey, size: 20, color: fg),
                      ),
                      const SizedBox(width: 12),
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              'Encrypted backup',
                              style: TextStyle(fontSize: 17, fontWeight: FontWeight.w700, color: fg),
                            ),
                            Text(
                              widget.handle.fileName,
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: TextStyle(fontSize: 12.5, color: muted),
                            ),
                          ],
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 16),
                  TextField(
                    controller: _controller,
                    obscureText: _obscure,
                    autofocus: true,
                    onSubmitted: (_) => _unlock(),
                    style: TextStyle(color: fg, fontSize: 14.5),
                    decoration: InputDecoration(
                      hintText: 'Backup password',
                      hintStyle: TextStyle(color: muted),
                      filled: true,
                      fillColor: fieldBg,
                      errorText: _error,
                      border: OutlineInputBorder(
                        borderRadius: BorderRadius.circular(14),
                        borderSide: BorderSide(color: border),
                      ),
                      enabledBorder: OutlineInputBorder(
                        borderRadius: BorderRadius.circular(14),
                        borderSide: BorderSide(color: border),
                      ),
                      focusedBorder: OutlineInputBorder(
                        borderRadius: BorderRadius.circular(14),
                        borderSide: BorderSide(color: fg, width: 1.5),
                      ),
                      suffixIcon: IconButton(
                        icon: Icon(
                          _obscure ? PhosphorIcons.eye : PhosphorIcons.eyeSlash,
                          color: muted,
                          size: 19,
                        ),
                        onPressed: () => setState(() => _obscure = !_obscure),
                      ),
                    ),
                  ),
                  const SizedBox(height: 16),
                  SizedBox(
                    height: 48,
                    child: FilledButton(
                      onPressed: _checking ? null : _unlock,
                      style: FilledButton.styleFrom(
                        backgroundColor: isDark ? Colors.white : const Color(0xFF0F172A),
                        foregroundColor: isDark ? const Color(0xFF0F172A) : Colors.white,
                        shape: const StadiumBorder(),
                      ),
                      child: _checking
                          ? SizedBox(
                              width: 18,
                              height: 18,
                              child: CircularProgressIndicator(
                                strokeWidth: 2,
                                color: isDark ? const Color(0xFF0F172A) : Colors.white,
                              ),
                            )
                          : const Text('Unlock backup', style: TextStyle(fontWeight: FontWeight.w600)),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

class RestoreSelectionChoice {
  final Set<BackupSection> sections;
  final RestoreMode mode;

  const RestoreSelectionChoice({required this.sections, required this.mode});
}

class BackupRestorePreviewSheet extends StatefulWidget {
  final BackupFileHandle handle;
  final bool defaultReplace;

  const BackupRestorePreviewSheet({
    super.key,
    required this.handle,
    this.defaultReplace = false,
  });

  static Future<RestoreSelectionChoice?> show(
    BuildContext context, {
    required BackupFileHandle handle,
    bool defaultReplace = false,
  }) {
    return showModalBottomSheet<RestoreSelectionChoice>(
      context: context,
      isScrollControlled: true,
      backgroundColor: Colors.transparent,
      sheetAnimationStyle: PlatformViewRendering.overlayAnimationStyle,
      builder: (_) => BackupRestorePreviewSheet(
        handle: handle,
        defaultReplace: defaultReplace,
      ),
    );
  }

  @override
  State<BackupRestorePreviewSheet> createState() => _BackupRestorePreviewSheetState();
}

class _BackupRestorePreviewSheetState extends State<BackupRestorePreviewSheet> {
  late Set<BackupSection> _selected;
  late RestoreMode _mode;

  @override
  void initState() {
    super.initState();
    _selected = widget.handle.manifest.sections.toSet();
    _mode = widget.defaultReplace ? RestoreMode.replace : RestoreMode.merge;
  }

  String _formatDate(DateTime dt) {
    final l = dt.toLocal();
    final y = l.year.toString().padLeft(4, '0');
    final m = l.month.toString().padLeft(2, '0');
    final d = l.day.toString().padLeft(2, '0');
    final hh = l.hour.toString().padLeft(2, '0');
    final mm = l.minute.toString().padLeft(2, '0');
    return '$y-$m-$d • $hh:$mm';
  }

  String _countLabel(BackupSection s) {
    final counts = widget.handle.manifest.counts;
    final n = counts[s.key] ?? 0;
    return switch (s) {
      BackupSection.bookmarks => '$n saved (${counts['bookmarkFolders'] ?? 0} folders)',
      BackupSection.settings => '$n groups',
      BackupSection.history => '$n visits',
      BackupSection.tabs => '$n tabs',
      BackupSection.quickLinks => '$n shortcuts',
      BackupSection.downloads => '$n records',
      BackupSection.extensions => '$n extensions',
      BackupSection.sitePermissions => '$n sites',
    };
  }

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final bg = isDark ? const Color(0xFF131722) : Colors.white;
    final cardBg = isDark ? const Color(0xFF0C0E14) : const Color(0xFFF8FAFC);
    final fg = isDark ? Colors.white : const Color(0xFF0F172A);
    final muted = isDark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);
    final border = isDark ? const Color(0xFF272E3F) : const Color(0xFFE2E8F0);
    final manifest = widget.handle.manifest;

    return ConstrainedBox(
      constraints: BoxConstraints(maxHeight: MediaQuery.sizeOf(context).height * 0.85),
      child: ClipRRect(
        borderRadius: const BorderRadius.vertical(top: Radius.circular(24)),
        child: DecoratedBox(
          decoration: BoxDecoration(
            color: bg,
            border: Border(top: BorderSide(color: border)),
          ),
          child: SafeArea(
            top: false,
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Padding(
                  padding: const EdgeInsets.only(top: 12, bottom: 8),
                  child: Center(
                    child: Container(
                      width: 36,
                      height: 4,
                      decoration: BoxDecoration(
                        color: isDark ? const Color(0xFF334155) : const Color(0xFFCBD5E1),
                        borderRadius: BorderRadius.circular(2),
                      ),
                    ),
                  ),
                ),
                Padding(
                  padding: const EdgeInsets.fromLTRB(20, 4, 20, 12),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        'Restore backup',
                        style: TextStyle(fontSize: 19, fontWeight: FontWeight.w700, color: fg),
                      ),
                      const SizedBox(height: 4),
                      Text(
                        '${_formatDate(manifest.createdAt)}${manifest.appVersion.isNotEmpty ? ' • ${manifest.appVersion}' : ''}',
                        style: TextStyle(fontSize: 12.5, color: muted),
                      ),
                    ],
                  ),
                ),
                Flexible(
                  child: SingleChildScrollView(
                    padding: const EdgeInsets.symmetric(horizontal: 20),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.stretch,
                      children: [
                        Container(
                          decoration: BoxDecoration(
                            color: cardBg,
                            borderRadius: BorderRadius.circular(18),
                            border: Border.all(color: border),
                          ),
                          child: Column(
                            children: [
                              for (var i = 0; i < manifest.sections.length; i++) ...[
                                if (i > 0) Divider(height: 1, color: border),
                                _PreviewRow(
                                  section: manifest.sections[i],
                                  subtitle: _countLabel(manifest.sections[i]),
                                  selected: _selected.contains(manifest.sections[i]),
                                  isDark: isDark,
                                  onChanged: (v) {
                                    setState(() {
                                      if (v) {
                                        _selected.add(manifest.sections[i]);
                                      } else {
                                        _selected.remove(manifest.sections[i]);
                                      }
                                    });
                                  },
                                ),
                              ],
                            ],
                          ),
                        ),
                        const SizedBox(height: 14),
                        Row(
                          children: [
                            for (final m in RestoreMode.values)
                              Expanded(
                                child: Padding(
                                  padding: EdgeInsets.only(
                                    right: m == RestoreMode.merge ? 6 : 0,
                                    left: m == RestoreMode.replace ? 6 : 0,
                                  ),
                                  child: InkWell(
                                    onTap: () => setState(() => _mode = m),
                                    borderRadius: BorderRadius.circular(14),
                                    child: Container(
                                      padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
                                      decoration: BoxDecoration(
                                        color: _mode == m
                                            ? (isDark ? Colors.white : const Color(0xFF0F172A))
                                            : cardBg,
                                        borderRadius: BorderRadius.circular(14),
                                        border: Border.all(
                                          color: _mode == m
                                              ? (isDark ? Colors.white : const Color(0xFF0F172A))
                                              : border,
                                        ),
                                      ),
                                      child: Column(
                                        crossAxisAlignment: CrossAxisAlignment.start,
                                        children: [
                                          Text(
                                            m.label,
                                            style: TextStyle(
                                              fontSize: 13.5,
                                              fontWeight: FontWeight.w700,
                                              color: _mode == m
                                                  ? (isDark ? const Color(0xFF0F172A) : Colors.white)
                                                  : fg,
                                            ),
                                          ),
                                          const SizedBox(height: 2),
                                          Text(
                                            m == RestoreMode.merge
                                                ? 'Add missing items'
                                                : 'Overwrite selected',
                                            style: TextStyle(
                                              fontSize: 11,
                                              color: _mode == m
                                                  ? (isDark
                                                      ? const Color(0xFF475569)
                                                      : const Color(0xFFCBD5E1))
                                                  : muted,
                                            ),
                                          ),
                                        ],
                                      ),
                                    ),
                                  ),
                                ),
                              ),
                          ],
                        ),
                      ],
                    ),
                  ),
                ),
                Padding(
                  padding: const EdgeInsets.fromLTRB(20, 16, 20, 16),
                  child: SizedBox(
                    height: 48,
                    child: FilledButton(
                      onPressed: _selected.isEmpty
                          ? null
                          : () => Navigator.of(context).pop(
                                RestoreSelectionChoice(sections: _selected, mode: _mode),
                              ),
                      style: FilledButton.styleFrom(
                        backgroundColor: isDark ? Colors.white : const Color(0xFF0F172A),
                        foregroundColor: isDark ? const Color(0xFF0F172A) : Colors.white,
                        shape: const StadiumBorder(),
                      ),
                      child: Text(
                        _selected.isEmpty
                            ? 'Select data to restore'
                            : 'Restore ${_selected.length} ${_selected.length == 1 ? 'category' : 'categories'}',
                        style: const TextStyle(fontWeight: FontWeight.w600),
                      ),
                    ),
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _PreviewRow extends StatelessWidget {
  final BackupSection section;
  final String subtitle;
  final bool selected;
  final bool isDark;
  final ValueChanged<bool> onChanged;

  const _PreviewRow({
    required this.section,
    required this.subtitle,
    required this.selected,
    required this.isDark,
    required this.onChanged,
  });

  @override
  Widget build(BuildContext context) {
    final fg = isDark ? Colors.white : const Color(0xFF0F172A);
    final muted = isDark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);

    return CheckboxListTile(
      value: selected,
      onChanged: (v) => onChanged(v ?? false),
      activeColor: isDark ? Colors.white : const Color(0xFF0F172A),
      checkColor: isDark ? const Color(0xFF0F172A) : Colors.white,
      controlAffinity: ListTileControlAffinity.trailing,
      contentPadding: const EdgeInsets.symmetric(horizontal: 14, vertical: 2),
      title: Text(
        section.title,
        style: TextStyle(fontSize: 14, fontWeight: FontWeight.w600, color: fg),
      ),
      subtitle: Text(subtitle, style: TextStyle(fontSize: 12, color: muted)),
    );
  }
}

class BackupRestoreSummaryDialog extends StatelessWidget {
  final BackupRestoreResult result;
  final bool isOnboarding;

  const BackupRestoreSummaryDialog({
    super.key,
    required this.result,
    required this.isOnboarding,
  });

  static Future<void> show(
    BuildContext context, {
    required BackupRestoreResult result,
    bool isOnboarding = false,
  }) {
    return showDialog<void>(
      context: context,
      builder: (_) => BackupRestoreSummaryDialog(
        result: result,
        isOnboarding: isOnboarding,
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final bg = isDark ? const Color(0xFF131722) : Colors.white;
    final fg = isDark ? Colors.white : const Color(0xFF0F172A);
    final muted = isDark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);

    return AlertDialog(
      backgroundColor: bg,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(20)),
      title: Text(
        'Backup restored',
        style: TextStyle(color: fg, fontWeight: FontWeight.w700, fontSize: 18),
      ),
      content: SingleChildScrollView(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            for (final entry in result.restoredCounts.entries)
              Padding(
                padding: const EdgeInsets.only(bottom: 6),
                child: Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Text(entry.key.title, style: TextStyle(fontSize: 13.5, color: fg)),
                    Text(
                      '${entry.value}',
                      style: TextStyle(fontSize: 13.5, fontWeight: FontWeight.w700, color: fg),
                    ),
                  ],
                ),
              ),
            if (result.restoredTabs && !isOnboarding) ...[
              const SizedBox(height: 8),
              Text(
                'Restored open tabs will load next time the browser starts.',
                style: TextStyle(fontSize: 12, color: muted),
              ),
            ],
            if (result.extensionsToReinstall.isNotEmpty) ...[
              const SizedBox(height: 12),
              Text(
                'Extensions to reinstall:',
                style: TextStyle(fontSize: 12.5, fontWeight: FontWeight.w700, color: fg),
              ),
              const SizedBox(height: 6),
              for (final ext in result.extensionsToReinstall)
                _MissingExtensionRow(ext: ext, isDark: isDark),
            ],
          ],
        ),
      ),
      actions: [
        FilledButton(
          onPressed: () => Navigator.of(context).pop(),
          style: FilledButton.styleFrom(
            backgroundColor: isDark ? Colors.white : const Color(0xFF0F172A),
            foregroundColor: isDark ? const Color(0xFF0F172A) : Colors.white,
            shape: const StadiumBorder(),
          ),
          child: Text(isOnboarding ? 'Start browsing' : 'Done'),
        ),
      ],
    );
  }
}

class _MissingExtensionRow extends StatefulWidget {
  final BackupExtensionHint ext;
  final bool isDark;

  const _MissingExtensionRow({required this.ext, required this.isDark});

  @override
  State<_MissingExtensionRow> createState() => _MissingExtensionRowState();
}

class _MissingExtensionRowState extends State<_MissingExtensionRow> {
  bool _installing = false;
  bool _done = false;

  String? get _downloadUrl {
    for (final item in WebExtensionService.curatedMarketplace) {
      if (item.id.toLowerCase() == widget.ext.id.toLowerCase()) {
        return item.downloadUrl;
      }
    }
    return null;
  }

  Future<void> _install() async {
    final url = _downloadUrl;
    if (url == null) return;
    setState(() => _installing = true);
    try {
      await WebExtensionService.instance.install(url);
      if (mounted) setState(() => _done = true);
    } catch (_) {}
    if (mounted) setState(() => _installing = false);
  }

  @override
  Widget build(BuildContext context) {
    final fg = widget.isDark ? Colors.white : const Color(0xFF0F172A);
    final muted = widget.isDark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);
    final canInstall = _downloadUrl != null;

    return Padding(
      padding: const EdgeInsets.only(bottom: 4),
      child: Row(
        children: [
          Expanded(
            child: Text(
              widget.ext.name.isNotEmpty ? widget.ext.name : widget.ext.id,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(fontSize: 12.5, color: muted),
            ),
          ),
          if (_done)
            Icon(PhosphorIcons.checkCircleFill, size: 18, color: fg)
          else if (canInstall)
            TextButton(
              onPressed: _installing ? null : _install,
              child: Text(_installing ? 'Installing…' : 'Install', style: TextStyle(color: fg)),
            ),
        ],
      ),
    );
  }
}
