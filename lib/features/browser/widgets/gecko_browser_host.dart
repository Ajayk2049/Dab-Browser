import 'package:flutter/foundation.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import '../../settings/services/appearance_settings_service.dart';
import '../utils/platform_view_rendering.dart';
import 'gecko_browser_controller.dart';

/// Single shared native AndroidView hosting official Mozilla GeckoView.
class GeckoBrowserHostView extends StatefulWidget {
  final String? activeTabId;

  const GeckoBrowserHostView({super.key, required this.activeTabId});

  @override
  State<GeckoBrowserHostView> createState() => _GeckoBrowserHostViewState();
}

class _GeckoBrowserHostViewState extends State<GeckoBrowserHostView> {
  int? _viewId;

  static bool _readAppForeground() {
    final state = WidgetsBinding.instance.lifecycleState;
    return state == null || state == AppLifecycleState.resumed;
  }

  @override
  void didUpdateWidget(covariant GeckoBrowserHostView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.activeTabId != widget.activeTabId) {
      GeckoBrowserHostBridge.attachTab(widget.activeTabId);
    }
  }

  void _onPlatformViewCreated(int id) {
    _viewId = id;
    GeckoBrowserHostBridge.attachHost(id);
    GeckoBrowserHostBridge.attachTab(widget.activeTabId);
  }

  @override
  void dispose() {
    if (_viewId != null) {
      GeckoBrowserHostBridge.detachHost(_viewId!);
    }
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    if (defaultTargetPlatform != TargetPlatform.android) {
      return const Center(child: Text('GeckoView is supported on Android only'));
    }

    const viewType = 'com.dab/geckoview';
    final colorScheme = Theme.of(context).colorScheme;
    final mediaQuery = MediaQuery.of(context);
    final creationParams = {
      'tabId': widget.activeTabId,
      'isAppForeground': _readAppForeground(),
      'keyboardOpen': mediaQuery.viewInsets.bottom > 0,
      'useHcpp': PlatformViewRendering.useHcpp,
      'toolbarPosition': mediaQuery.size.shortestSide >= 600
          ? 'tablet'
          : AppearanceSettingsService.instance.toolbarPosition.name,
      'surfaceColor': colorScheme.surface.toARGB32(),
      'refreshColor': colorScheme.primary.toARGB32(),
      'refreshBackgroundColor': colorScheme.surfaceContainerHighest.toARGB32(),
    };

    return PlatformViewLink(
      viewType: viewType,
      surfaceFactory: (context, controller) {
        return AndroidViewSurface(
          controller: controller as AndroidViewController,
          gestureRecognizers: const <Factory<OneSequenceGestureRecognizer>>{
            Factory<EagerGestureRecognizer>(EagerGestureRecognizer.new),
          },
          hitTestBehavior: PlatformViewHitTestBehavior.opaque,
        );
      },
      onCreatePlatformView: (params) {
        final controller = PlatformViewRendering.useHcpp
            ? PlatformViewsService.initHybridAndroidView(
                id: params.id,
                viewType: viewType,
                layoutDirection: TextDirection.ltr,
                creationParams: creationParams,
                creationParamsCodec: const StandardMessageCodec(),
                onFocus: () {
                  FocusManager.instance.primaryFocus?.unfocus();
                  params.onFocusChanged(true);
                },
              )
            : PlatformViewsService.initExpensiveAndroidView(
                id: params.id,
                viewType: viewType,
                layoutDirection: TextDirection.ltr,
                creationParams: creationParams,
                creationParamsCodec: const StandardMessageCodec(),
                onFocus: () {
                  FocusManager.instance.primaryFocus?.unfocus();
                  params.onFocusChanged(true);
                },
              );
        return controller
          ..addOnPlatformViewCreatedListener((id) {
            params.onPlatformViewCreated(id);
            _onPlatformViewCreated(id);
          })
          ..create();
      },
    );
  }
}
