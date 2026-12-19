import 'package:flutter/material.dart';
import 'package:phosphoricons_flutter/phosphoricons_flutter.dart';
import '../models/backup_models.dart';
import '../services/backup_service.dart';
import '../widgets/backup_restore_sheets.dart';
import '../widgets/settings_app_bar.dart';

/// Settings screen for exporting and restoring `.dabbackup` archives.
/// Matches the monochrome card/pill design system of `ClearBrowsingDataScreen`.
class BackupRestoreScreen extends StatefulWidget {
  const BackupRestoreScreen({super.key});

  @override
  State<BackupRestoreScreen> createState() => _BackupRestoreScreenState();
}

class _BackupRestoreScreenState extends State<BackupRestoreScreen> {
  final Set<BackupSection> _selected = BackupSection.defaults;
  final TextEditingController _passwordCtrl = TextEditingController();
  final TextEditingController _confirmCtrl = TextEditingController();

  Map<BackupSection, int> _counts = const {};
  bool _loadingCounts = true;
  bool _encrypt = false;
  bool _obscure = true;
  bool _isExporting = false;
  bool _isRestoring = false;
  String? _passwordError;
  BackupExportResult? _lastExport;

  @override
  void initState() {
    super.initState();
    _loadCounts();
  }

  @override
  void dispose() {
    _passwordCtrl.dispose();
    _confirmCtrl.dispose();
    super.dispose();
  }

  Future<void> _loadCounts() async {
    final counts = await BackupService.instance.getSectionCounts();
    if (!mounted) return;
    setState(() {
      _counts = counts;
      _loadingCounts = false;
    });
  }

  String _formatBytes(int bytes) {
    if (bytes < 1024) return '$bytes B';
    if (bytes < 1024 * 1024) return '${(bytes / 1024).toStringAsFixed(1)} KB';
    return '${(bytes / (1024 * 1024)).toStringAsFixed(2)} MB';
  }

  IconData _iconFor(BackupSection section) => switch (section) {
        BackupSection.bookmarks => PhosphorIcons.bookmarkSimple,
        BackupSection.quickLinks => PhosphorIcons.squaresFour,
        BackupSection.settings => PhosphorIcons.slidersHorizontal,
        BackupSection.tabs => PhosphorIcons.browsers,
        BackupSection.downloads => PhosphorIcons.downloadSimple,
        BackupSection.extensions => PhosphorIcons.puzzlePiece,
        BackupSection.history => PhosphorIcons.clockCounterClockwise,
        BackupSection.sitePermissions => PhosphorIcons.shieldCheck,
      };

  String _countLabel(BackupSection s) {
    if (_loadingCounts) return 'Counting…';
    final n = _counts[s] ?? 0;
    return switch (s) {
      BackupSection.bookmarks => '$n saved',
      BackupSection.quickLinks => '$n shortcuts',
      BackupSection.settings => '$n groups',
      BackupSection.tabs => '$n open',
      BackupSection.downloads => '$n records',
      BackupSection.extensions => '$n installed',
      BackupSection.history => '$n pages',
      BackupSection.sitePermissions => '$n sites',
    };
  }

  Future<void> _handleExport() async {
    if (_selected.isEmpty) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Select at least one category to export'),
          behavior: SnackBarBehavior.floating,
        ),
      );
      return;
    }

    String? password;
    if (_encrypt) {
      final p = _passwordCtrl.text;
      final c = _confirmCtrl.text;
      if (p.length < 4) {
        setState(() => _passwordError = 'Use at least 4 characters');
        return;
      }
      if (p != c) {
        setState(() => _passwordError = 'Passwords do not match');
        return;
      }
      password = p;
    }

    setState(() {
      _passwordError = null;
      _isExporting = true;
    });

    final result = await BackupService.instance.exportToDevice(
      sections: _selected,
      password: password,
    );

    if (!mounted) return;
    setState(() {
      _isExporting = false;
      if (result.saved) _lastExport = result;
    });

    if (result.cancelled) return;
    ScaffoldMessenger.of(context)
      ..hideCurrentSnackBar()
      ..showSnackBar(
        SnackBar(
          content: Text(
            result.saved
                ? 'Backup saved (${_formatBytes(result.sizeBytes)})'
                : (result.error ?? 'Backup export failed'),
          ),
          behavior: SnackBarBehavior.floating,
        ),
      );
  }

  Future<void> _handleShareLast() async {
    final last = _lastExport;
    if (last?.bytes == null || last?.fileName == null) return;
    final ok = await BackupService.instance.shareBackupBytes(
      fileName: last!.fileName!,
      bytes: last.bytes!,
    );
    if (!ok && mounted) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Could not open share sheet'),
          behavior: SnackBarBehavior.floating,
        ),
      );
    }
  }

  Future<void> _handleRestore() async {
    setState(() => _isRestoring = true);
    final res = await BackupRestoreFlow.pickAndRestore(context);
    if (!mounted) return;
    setState(() => _isRestoring = false);
    if (res != null) {
      await _loadCounts();
    }
  }

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final scaffoldBg = isDark ? const Color(0xFF0C0E14) : const Color(0xFFF8FAFC);
    final cardBg = isDark ? const Color(0xFF131722) : Colors.white;
    final border = isDark ? const Color(0xFF1F2636) : const Color(0xFFE8EEF5);
    final dividerColor = isDark ? const Color(0xFF1A202E) : const Color(0xFFF1F5F9);
    final fg = isDark ? Colors.white : const Color(0xFF0F172A);
    final muted = isDark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);
    const headerColor = Color(0xFF64748B);
    final allSelected = _selected.length == BackupSection.values.length;

    return Scaffold(
      backgroundColor: scaffoldBg,
      appBar: SettingsAppBar(
        title: 'Backup & restore',
        showSearch: false,
        onBack: () => Navigator.of(context).maybePop(),
      ),
      body: ListView(
        padding: const EdgeInsets.fromLTRB(16, 8, 16, 32),
        children: [
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              const Text(
                'DATA TO EXPORT',
                style: TextStyle(
                  fontSize: 11.5,
                  fontWeight: FontWeight.w700,
                  letterSpacing: 0.8,
                  color: headerColor,
                ),
              ),
              TextButton(
                onPressed: () {
                  setState(() {
                    if (allSelected) {
                      _selected
                        ..clear()
                        ..addAll(BackupSection.defaults);
                    } else {
                      _selected.addAll(BackupSection.values);
                    }
                  });
                },
                style: TextButton.styleFrom(
                  visualDensity: VisualDensity.compact,
                  foregroundColor: fg,
                ),
                child: Text(
                  allSelected ? 'Reset defaults' : 'Select all',
                  style: const TextStyle(fontSize: 12.5, fontWeight: FontWeight.w600),
                ),
              ),
            ],
          ),
          const SizedBox(height: 6),
          Container(
            decoration: BoxDecoration(
              color: cardBg,
              borderRadius: BorderRadius.circular(18),
              border: Border.all(color: border),
            ),
            clipBehavior: Clip.antiAlias,
            child: Column(
              children: [
                for (var i = 0; i < BackupSection.values.length; i++) ...[
                  if (i > 0)
                    Container(
                      height: 1,
                      margin: const EdgeInsets.only(left: 62, right: 12),
                      color: dividerColor,
                    ),
                  _BackupSectionRow(
                    section: BackupSection.values[i],
                    icon: _iconFor(BackupSection.values[i]),
                    countLabel: _countLabel(BackupSection.values[i]),
                    selected: _selected.contains(BackupSection.values[i]),
                    isDark: isDark,
                    onToggle: () {
                      final s = BackupSection.values[i];
                      setState(() {
                        if (!_selected.remove(s)) _selected.add(s);
                      });
                    },
                  ),
                ],
              ],
            ),
          ),
          const SizedBox(height: 20),
          const Text(
            'SECURITY',
            style: TextStyle(
              fontSize: 11.5,
              fontWeight: FontWeight.w700,
              letterSpacing: 0.8,
              color: headerColor,
            ),
          ),
          const SizedBox(height: 8),
          Container(
            padding: const EdgeInsets.all(14),
            decoration: BoxDecoration(
              color: cardBg,
              borderRadius: BorderRadius.circular(18),
              border: Border.all(color: border),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Row(
                  children: [
                    Container(
                      width: 38,
                      height: 38,
                      decoration: BoxDecoration(
                        color: isDark ? const Color(0xFF1E2433) : const Color(0xFFF1F5F9),
                        borderRadius: BorderRadius.circular(11),
                        border: Border.all(
                          color: isDark ? const Color(0xFF2A3245) : const Color(0xFFE2E8F0),
                        ),
                      ),
                      child: Icon(PhosphorIcons.lockKey, size: 19, color: fg),
                    ),
                    const SizedBox(width: 12),
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(
                            'Encrypt with password',
                            style: TextStyle(fontSize: 14.5, fontWeight: FontWeight.w600, color: fg),
                          ),
                          Text(
                            'AES-256-GCM protection for your .dabbackup file',
                            style: TextStyle(fontSize: 12, color: muted),
                          ),
                        ],
                      ),
                    ),
                    Switch(
                      value: _encrypt,
                      onChanged: (v) => setState(() {
                        _encrypt = v;
                        _passwordError = null;
                      }),
                    ),
                  ],
                ),
                if (_encrypt) ...[
                  const SizedBox(height: 14),
                  _PasswordInput(
                    controller: _passwordCtrl,
                    hint: 'Password (min 4 characters)',
                    obscure: _obscure,
                    isDark: isDark,
                    onToggleObscure: () => setState(() => _obscure = !_obscure),
                  ),
                  const SizedBox(height: 10),
                  _PasswordInput(
                    controller: _confirmCtrl,
                    hint: 'Confirm password',
                    obscure: _obscure,
                    isDark: isDark,
                    errorText: _passwordError,
                    onToggleObscure: () => setState(() => _obscure = !_obscure),
                  ),
                ],
              ],
            ),
          ),
          const SizedBox(height: 16),
          SizedBox(
            height: 50,
            child: FilledButton.icon(
              onPressed: _isExporting ? null : _handleExport,
              style: FilledButton.styleFrom(
                backgroundColor: isDark ? Colors.white : const Color(0xFF0F172A),
                foregroundColor: isDark ? const Color(0xFF0F172A) : Colors.white,
                shape: const StadiumBorder(),
              ),
              icon: _isExporting
                  ? SizedBox(
                      width: 18,
                      height: 18,
                      child: CircularProgressIndicator(
                        strokeWidth: 2,
                        color: isDark ? const Color(0xFF0F172A) : Colors.white,
                      ),
                    )
                  : const Icon(PhosphorIcons.export, size: 19),
              label: Text(
                _isExporting ? 'Creating backup…' : 'Export .dabbackup',
                style: const TextStyle(fontSize: 15, fontWeight: FontWeight.w600),
              ),
            ),
          ),
          if (_lastExport != null && _lastExport!.saved) ...[
            const SizedBox(height: 12),
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
              decoration: BoxDecoration(
                color: cardBg,
                borderRadius: BorderRadius.circular(18),
                border: Border.all(color: border),
              ),
              child: Row(
                children: [
                  Icon(PhosphorIcons.checkCircleFill, size: 20, color: fg),
                  const SizedBox(width: 10),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          _lastExport!.fileName ?? 'Backup saved',
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: TextStyle(fontSize: 13.5, fontWeight: FontWeight.w600, color: fg),
                        ),
                        Text(
                          '${_formatBytes(_lastExport!.sizeBytes)} • Saved safely',
                          style: TextStyle(fontSize: 12, color: muted),
                        ),
                      ],
                    ),
                  ),
                  TextButton.icon(
                    onPressed: _handleShareLast,
                    icon: Icon(PhosphorIcons.shareNetwork, size: 17, color: fg),
                    label: Text('Share', style: TextStyle(color: fg, fontWeight: FontWeight.w600)),
                  ),
                ],
              ),
            ),
          ],
          const SizedBox(height: 24),
          const Text(
            'RESTORE',
            style: TextStyle(
              fontSize: 11.5,
              fontWeight: FontWeight.w700,
              letterSpacing: 0.8,
              color: headerColor,
            ),
          ),
          const SizedBox(height: 8),
          Container(
            padding: const EdgeInsets.all(14),
            decoration: BoxDecoration(
              color: cardBg,
              borderRadius: BorderRadius.circular(18),
              border: Border.all(color: border),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Text(
                  'Keep your data across resets or reinstalls by selecting a saved .dabbackup file. You can pick which categories to merge or replace.',
                  style: TextStyle(fontSize: 13, height: 1.4, color: muted),
                ),
                const SizedBox(height: 14),
                SizedBox(
                  height: 48,
                  child: OutlinedButton.icon(
                    onPressed: _isRestoring ? null : _handleRestore,
                    style: OutlinedButton.styleFrom(
                      foregroundColor: fg,
                      side: BorderSide(color: border, width: 1.2),
                      shape: const StadiumBorder(),
                    ),
                    icon: const Icon(PhosphorIcons.folderOpen, size: 19),
                    label: Text(
                      _isRestoring ? 'Opening…' : 'Restore from .dabbackup',
                      style: const TextStyle(fontSize: 14.5, fontWeight: FontWeight.w600),
                    ),
                  ),
                ),
              ],
            ),
          ),
          const SizedBox(height: 12),
          Text(
            'Private tabs, cookies, logins, and downloaded files are excluded from backups.',
            textAlign: TextAlign.center,
            style: TextStyle(fontSize: 11.5, color: muted),
          ),
        ],
      ),
    );
  }
}

class _BackupSectionRow extends StatelessWidget {
  final BackupSection section;
  final IconData icon;
  final String countLabel;
  final bool selected;
  final bool isDark;
  final VoidCallback onToggle;

  const _BackupSectionRow({
    required this.section,
    required this.icon,
    required this.countLabel,
    required this.selected,
    required this.isDark,
    required this.onToggle,
  });

  @override
  Widget build(BuildContext context) {
    final fg = isDark ? Colors.white : const Color(0xFF0F172A);
    final muted = isDark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);
    final iconBg = isDark ? const Color(0xFF1E2433) : const Color(0xFFF1F5F9);
    final iconBorder = isDark ? const Color(0xFF2A3245) : const Color(0xFFE2E8F0);

    return Material(
      color: Colors.transparent,
      child: InkWell(
        onTap: onToggle,
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 11),
          child: Row(
            children: [
              Container(
                width: 38,
                height: 38,
                decoration: BoxDecoration(
                  color: iconBg,
                  borderRadius: BorderRadius.circular(11),
                  border: Border.all(color: iconBorder),
                ),
                child: Icon(icon, size: 19, color: fg),
              ),
              const SizedBox(width: 12),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        Flexible(
                          child: Text(
                            section.title,
                            style: TextStyle(fontSize: 14.5, fontWeight: FontWeight.w600, color: fg),
                          ),
                        ),
                        if (section.isSensitive) ...[
                          const SizedBox(width: 6),
                          Container(
                            padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                            decoration: BoxDecoration(
                              color: iconBg,
                              borderRadius: BorderRadius.circular(6),
                              border: Border.all(color: iconBorder),
                            ),
                            child: Text(
                              'Private',
                              style: TextStyle(fontSize: 10, fontWeight: FontWeight.w600, color: muted),
                            ),
                          ),
                        ],
                      ],
                    ),
                    const SizedBox(height: 2),
                    Text(
                      '$countLabel • ${section.description}',
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(fontSize: 12, color: muted),
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 6),
              Checkbox(
                value: selected,
                onChanged: (_) => onToggle(),
                activeColor: isDark ? Colors.white : const Color(0xFF0F172A),
                checkColor: isDark ? const Color(0xFF0F172A) : Colors.white,
                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(5)),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _PasswordInput extends StatelessWidget {
  final TextEditingController controller;
  final String hint;
  final bool obscure;
  final bool isDark;
  final String? errorText;
  final VoidCallback onToggleObscure;

  const _PasswordInput({
    required this.controller,
    required this.hint,
    required this.obscure,
    required this.isDark,
    this.errorText,
    required this.onToggleObscure,
  });

  @override
  Widget build(BuildContext context) {
    final fg = isDark ? Colors.white : const Color(0xFF0F172A);
    final muted = isDark ? const Color(0xFF94A3B8) : const Color(0xFF64748B);
    final border = isDark ? const Color(0xFF272E3F) : const Color(0xFFE2E8F0);
    final fill = isDark ? const Color(0xFF0C0E14) : const Color(0xFFF8FAFC);

    return TextField(
      controller: controller,
      obscureText: obscure,
      style: TextStyle(color: fg, fontSize: 14),
      decoration: InputDecoration(
        hintText: hint,
        hintStyle: TextStyle(color: muted, fontSize: 13.5),
        errorText: errorText,
        filled: true,
        fillColor: fill,
        contentPadding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
        border: OutlineInputBorder(
          borderRadius: BorderRadius.circular(13),
          borderSide: BorderSide(color: border),
        ),
        enabledBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(13),
          borderSide: BorderSide(color: border),
        ),
        focusedBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(13),
          borderSide: BorderSide(color: fg, width: 1.4),
        ),
        suffixIcon: IconButton(
          icon: Icon(
            obscure ? PhosphorIcons.eye : PhosphorIcons.eyeSlash,
            size: 18,
            color: muted,
          ),
          onPressed: onToggleObscure,
        ),
      ),
    );
  }
}
