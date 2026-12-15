import 'package:flutter/material.dart';
import '../../browser/widgets/browser_toast.dart';
import '../services/download_service.dart';

/// Opens a completed downloaded file with Android's default viewer/chooser.
class DownloadOpenHelper {
  DownloadOpenHelper._();

  static Future<void> openFile(BuildContext context, String path) async {
    final result = await DownloadService().openDownloadedFile(path);
    if (!context.mounted || result == 'LAUNCHED') return;
    final message = switch (result) {
      'NO_APP' => 'No app found to open this file type.',
      'FILE_NOT_FOUND' => 'File is not available on this device yet.',
      _ => 'Unable to open file.',
    };
    BrowserToast.show(context, message: message);
  }
}
