package com.dab.browser

import android.app.Activity
import android.app.ActivityManager
import android.content.ComponentCallbacks2
import android.content.Context
import android.os.Handler
import android.os.Looper
import io.flutter.plugin.common.BinaryMessenger
import io.flutter.plugin.common.MethodCall
import io.flutter.plugin.common.MethodChannel
import java.lang.ref.WeakReference
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicInteger

/**
 * Central registry of all live [GeckoTabSession]s across normal and private tabs.
 *
 * Only the currently selected tab is attached to the single [GeckoPlatformView];
 * background tabs keep their [GeckoSession] and per-tab [MethodChannel] alive here.
 */
object GeckoSessionManager : MethodChannel.MethodCallHandler {

    private val sessions = ConcurrentHashMap<String, GeckoTabSession>()
    private val nativeTabSeq = AtomicInteger(0)
    private val mainHandler = Handler(Looper.getMainLooper())
    private var appContext: Context? = null
    private var messenger: BinaryMessenger? = null
    private var controlChannel: MethodChannel? = null
    private var activityRef: WeakReference<Activity>? = null
    private var hostViewRef: WeakReference<GeckoPlatformView>? = null

    fun init(context: Context, binaryMessenger: BinaryMessenger) {
        // If a brand-new Flutter engine attaches while the process stayed alive
        // (for example because DownloadService was running after task removal),
        // dispose orphaned sessions from the dead engine so they cannot ghost or leak RAM.
        if (messenger != null && messenger !== binaryMessenger) {
            disposeAllSessions()
        }
        appContext = context.applicationContext
        messenger = binaryMessenger
        controlChannel?.setMethodCallHandler(null)
        controlChannel = MethodChannel(binaryMessenger, "com.dab/gecko_sessions").apply {
            setMethodCallHandler(this@GeckoSessionManager)
        }
    }

    fun disposeAllSessions() {
        val host = hostViewRef?.get()
        if (host != null) {
            try {
                host.detachCurrentSession()
            } catch (_: Throwable) {}
        }
        val stale = sessions.values.toList()
        sessions.clear()
        for (s in stale) {
            try {
                s.dispose()
            } catch (_: Throwable) {}
        }
    }

    fun setActivity(activity: Activity?) {
        activityRef = if (activity != null) WeakReference(activity) else null
        if (activity != null) {
            for (s in sessions.values) {
                s.updateActivity(activity)
            }
        }
    }

    fun currentActivity(): Activity? = activityRef?.get()

    fun registerHostView(view: GeckoPlatformView) {
        hostViewRef = WeakReference(view)
    }

    fun unregisterHostView(view: GeckoPlatformView) {
        if (hostViewRef?.get() === view) {
            hostViewRef = null
        }
    }

    fun getSession(tabId: String): GeckoTabSession? = sessions[tabId]

    fun allSessions(): Collection<GeckoTabSession> = sessions.values

    fun generateNativeTabId(): String =
        "tab-native-${System.currentTimeMillis().toString(36)}-${nativeTabSeq.incrementAndGet()}"

    fun invokeFlutter(method: String, arguments: Any?) {
        val ch = controlChannel ?: return
        if (Looper.myLooper() == Looper.getMainLooper()) {
            ch.invokeMethod(method, arguments)
        } else {
            mainHandler.post { controlChannel?.invokeMethod(method, arguments) }
        }
    }

    fun ensureSession(
        tabId: String,
        isPrivate: Boolean,
        isDesktopMode: Boolean,
        fontSizeFactor: Float,
        initialUrl: String?,
        openImmediately: Boolean = true,
        persistKey: String? = null,
        restoreSavedState: Boolean = false,
    ): GeckoTabSession? {
        sessions[tabId]?.let { return it }
        val ctx = appContext ?: return null
        val msg = messenger ?: return null
        val created = GeckoTabSession(
            tabId = tabId,
            appContext = ctx,
            messenger = msg,
            isPrivateMode = isPrivate,
            initialDesktopMode = isDesktopMode,
            initialFontFactor = fontSizeFactor,
            initialUrl = initialUrl,
            openImmediately = openImmediately,
            persistKey = if (isPrivate) null else persistKey,
            restoreSavedState = restoreSavedState,
        )
        sessions[tabId] = created
        trimBackgroundTabs()
        return created
    }

    fun flushAllPendingSessionStates() {
        for (s in sessions.values) {
            try {
                s.flushPendingSessionState()
            } catch (_: Throwable) {}
        }
    }

    fun liveBackgroundTabBudget(context: Context): Int {
        val am = context.getSystemService(Context.ACTIVITY_SERVICE) as? ActivityManager ?: return 4
        if (am.isLowRamDevice) return 1
        val info = ActivityManager.MemoryInfo()
        am.getMemoryInfo(info)
        val gb = 1024L * 1024L * 1024L
        return when {
            info.totalMem < 3L * gb -> 2
            info.totalMem < 5L * gb -> 4
            else -> 6
        }
    }

    fun trimBackgroundTabs(maxKeep: Int? = null) {
        val budget = maxKeep ?: appContext?.let { liveBackgroundTabBudget(it) } ?: 4
        val candidates = sessions.values
            .filter { it.canHibernate() }
            .sortedByDescending { it.lastActiveAtMs }
        if (candidates.size <= budget) return
        for (i in budget until candidates.size) {
            candidates[i].hibernate()
        }
    }

    private fun isLowRamOrUnder4Gb(): Boolean {
        val ctx = appContext ?: return false
        val am = ctx.getSystemService(Context.ACTIVITY_SERVICE) as? ActivityManager ?: return false
        if (am.isLowRamDevice) return true
        val info = ActivityManager.MemoryInfo()
        am.getMemoryInfo(info)
        return info.totalMem < 4L * 1024L * 1024L * 1024L
    }

    fun hibernateActiveTabIfHidden() {
        if (BrowserMediaCoordinator.isActivityResumed || BrowserMediaCoordinator.isInPipMode) return
        val host = hostViewRef?.get() ?: return
        val activeId = host.attachedTabId ?: return
        val tab = sessions[activeId] ?: return
        if (!tab.session.isOpen || BrowserMediaCoordinator.shouldKeepSessionAliveOnPause(tab.session)) return
        host.detachForHibernation()
        tab.hibernate()
    }

    fun onTrimMemory(level: Int) {
        when {
            level >= ComponentCallbacks2.TRIM_MEMORY_COMPLETE -> {
                trimBackgroundTabs(maxKeep = 0)
                hibernateActiveTabIfHidden()
            }
            level >= ComponentCallbacks2.TRIM_MEMORY_MODERATE -> {
                trimBackgroundTabs(maxKeep = 1)
                if (isLowRamOrUnder4Gb()) hibernateActiveTabIfHidden()
            }
            level >= ComponentCallbacks2.TRIM_MEMORY_BACKGROUND -> trimBackgroundTabs(maxKeep = 1)
            level == ComponentCallbacks2.TRIM_MEMORY_UI_HIDDEN -> trimBackgroundTabs()
            level == ComponentCallbacks2.TRIM_MEMORY_RUNNING_CRITICAL -> trimBackgroundTabs(maxKeep = 1)
            level == ComponentCallbacks2.TRIM_MEMORY_RUNNING_LOW -> trimBackgroundTabs()
        }
    }

    fun closeSession(tabId: String) {
        val session = sessions.remove(tabId) ?: return
        val host = hostViewRef?.get()
        val wasAttached = host != null && host.attachedTabId == tabId
        android.util.Log.d("TabsClose", "closeSession tabId=$tabId attached=${host?.attachedTabId} wasAttached=$wasAttached remaining=${sessions.size}")
        if (wasAttached) {
            host?.detachCurrentSession()
        }
        // Defer native session disposal by one main-looper turn so Gecko finishes
        // releasing any active compositor/media work cleanly without freezing sibling tabs.
        android.os.Handler(android.os.Looper.getMainLooper()).post {
            try {
                session.dispose()
            } catch (_: Throwable) {}
        }
    }

    fun closeAllPrivateSessions() {
        val privateIds = sessions.values.filter { it.isPrivateMode }.map { it.tabId }
        for (id in privateIds) {
            closeSession(id)
        }
    }

    /**
     * Immediately hides the host GeckoView surface if it is currently showing
     * a private tab, and closes every live private [GeckoSession].
     * Called from the notification action while the activity may be stopped.
     */
    fun hideAllPrivateSessions() {
        val host = hostViewRef?.get()
        if (host != null) {
            val attachedId = host.attachedTabId
            val attached = attachedId?.let { sessions[it] }
            if (attached?.isPrivateMode == true) {
                try {
                    host.detachCurrentSession()
                } catch (_: Throwable) {}
            }
        }
        closeAllPrivateSessions()
    }

    override fun onMethodCall(call: MethodCall, result: MethodChannel.Result) {
        when (call.method) {
            "ensureSession" -> {
                val tabId = call.argument<String>("tabId") ?: ""
                if (tabId.isEmpty()) {
                    result.error("INVALID_TAB_ID", "tabId is required", null)
                    return
                }
                val isPrivate = call.argument<Boolean>("isPrivate") ?: false
                val isDesktopMode = call.argument<Boolean>("isDesktopMode") ?: false
                val fontFactor = (call.argument<Number>("fontSizeFactor"))?.toFloat() ?: 1.0f
                val initialUrl = call.argument<String>("initialUrl")
                val persistKey = call.argument<String>("persistKey")
                val restoreSavedState = call.argument<Boolean>("restoreSavedState") ?: false
                ensureSession(
                    tabId,
                    isPrivate,
                    isDesktopMode,
                    fontFactor,
                    initialUrl,
                    persistKey = persistKey,
                    restoreSavedState = restoreSavedState,
                )
                result.success(true)
            }
            "deleteSessionState" -> {
                val key = call.argument<String>("persistKey") ?: ""
                val ctx = appContext
                if (ctx != null && key.isNotEmpty()) {
                    SessionStateStore.deleteAsync(ctx, key)
                }
                result.success(true)
            }
            "pruneSessionStates" -> {
                val rawKeys = call.argument<List<*>>("keepKeys") ?: emptyList<Any?>()
                val keepKeys = rawKeys.filterIsInstance<String>().toSet()
                val ctx = appContext
                if (ctx != null) {
                    SessionStateStore.pruneExceptAsync(ctx, keepKeys)
                }
                result.success(true)
            }
            "closeSession" -> {
                val tabId = call.argument<String>("tabId") ?: ""
                if (tabId.isNotEmpty()) closeSession(tabId)
                result.success(true)
            }
            "closeAllPrivateSessions" -> {
                closeAllPrivateSessions()
                result.success(true)
            }
            "getPlayingTabId" -> {
                result.success(BrowserMediaCoordinator.activePlayingTabId())
            }
            else -> result.notImplemented()
        }
    }
}
