package com.dab.browser

import android.app.Activity
import android.content.Context
import android.os.Handler
import android.os.Looper
import io.flutter.plugin.common.BinaryMessenger
import io.flutter.plugin.common.MethodCall
import io.flutter.plugin.common.MethodChannel
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import org.mozilla.geckoview.*
import java.lang.ref.WeakReference

/**
 * Owns a single tab's [GeckoSession] and per-tab [MethodChannel]
 * (`com.dab/gecko_session_<tabId>`). Delegate wiring lives in
 * [GeckoTabSessionDelegates].
 */
class GeckoTabSession(
    val tabId: String,
    private val appContext: Context,
    messenger: BinaryMessenger,
    val isPrivateMode: Boolean,
    initialDesktopMode: Boolean,
    initialFontFactor: Float,
    initialUrl: String?,
    openImmediately: Boolean = true,
    val persistKey: String? = null,
    restoreSavedState: Boolean = false,
) : MethodChannel.MethodCallHandler {

    private val mainHandler = Handler(Looper.getMainLooper())
    private val channel = MethodChannel(messenger, "com.dab/gecko_session_$tabId")
    private var runtime: GeckoRuntime? = null

    val session: GeckoSession = GeckoSession(
        GeckoSessionSettings.Builder()
            .usePrivateMode(isPrivateMode)
            .useTrackingProtection(true)
            .suspendMediaWhenInactive(!BrowserBehaviorStore.backgroundPlayEnabled)
            .build()
    )

    var hostViewRef: WeakReference<GeckoPlatformView>? = null
        private set
    private var activityRef: WeakReference<Activity>? = null

    var currentTitle: String = ""
    var currentPageUrl: String = ""
        private set
    var requestedUrl: String = ""
        private set
    private var loadInProgress: Boolean = false
    private var loadFailed: Boolean = false
    private var committedOk: Boolean = false
    var isDesktopMode: Boolean = initialDesktopMode
        private set
    var needsSessionRecovery: Boolean = false
    @Volatile var keptActiveAcrossPause: Boolean = false
    @Volatile var pageScrollY: Int = 0
    var lastCompositorScrollY: Float = 0f
    var isContentFullScreen: Boolean = false
    var isTabAttached: Boolean = false
        private set
    var savedSessionState: GeckoSession.SessionState? = null
    var isHibernated: Boolean = false
        private set
    var lastActiveAtMs: Long = System.currentTimeMillis()
        private set

    private var previousInsecureSetting: Int? = null
    private var snifferAttached: Boolean = false
    private var pendingPersistState: GeckoSession.SessionState? = null
    private val persistStateRunnable = Runnable { flushPendingSessionState() }
    private val resetInsecureBypassRunnable = Runnable { restoreInsecureSetting() }
    @Volatile private var disposed: Boolean = false

    init {
        channel.setMethodCallHandler(this)
        runtime = GeckoRuntimeProvider.get(appContext)
        applyDesktopModeSettings()
        if (openImmediately) {
            session.open(runtime!!)
            ExtensionManager.attachSession(session)
            snifferAttached = true
        }
        session.setActive(false)
        session.setPriorityHint(GeckoSession.PRIORITY_DEFAULT)
        currentActivity()?.let { GeckoTabSessionDelegates.bindActivityDelegates(this, it) }
        GeckoTabSessionDelegates.attachSessionDelegates(this, appContext)
        applyFontSizeFactor(initialFontFactor)

        if (openImmediately && !initialUrl.isNullOrEmpty()) {
            if (GeckoTabSessionDelegates.isDisplayableWebUrl(initialUrl)) requestedUrl = initialUrl
            val restored = if (restoreSavedState && !isPrivateMode && !persistKey.isNullOrBlank()) {
                SessionStateStore.load(appContext, persistKey)
            } else {
                null
            }
            if (restored != null) {
                savedSessionState = restored
                loadInProgress = true
                session.restoreState(restored)
            } else {
                loadInProgress = true
                session.loadUri(initialUrl)
            }
        }
    }

    fun currentActivity(): Activity? =
        activityRef?.get() ?: GeckoSessionManager.currentActivity()

    fun updateActivity(activity: Activity?) {
        if (activity != null) {
            activityRef = WeakReference(activity)
            GeckoTabSessionDelegates.bindActivityDelegates(this, activity)
        }
    }

    fun schedulePersistSessionState(state: GeckoSession.SessionState) {
        if (disposed || isPrivateMode || persistKey.isNullOrBlank()) return
        pendingPersistState = state
        mainHandler.removeCallbacks(persistStateRunnable)
        mainHandler.postDelayed(persistStateRunnable, 600L)
    }

    fun flushPendingSessionState() {
        mainHandler.removeCallbacks(persistStateRunnable)
        val state = pendingPersistState ?: return
        pendingPersistState = null
        val key = persistKey ?: return
        if (!disposed && !isPrivateMode && key.isNotBlank()) {
            SessionStateStore.saveAsync(appContext, key, state)
        }
    }

    fun cancelPendingPersist() {
        mainHandler.removeCallbacks(persistStateRunnable)
        pendingPersistState = null
    }

    fun onAttachedToHost(host: GeckoPlatformView, activity: Activity?) {
        hostViewRef = WeakReference(host)
        isTabAttached = true
        lastActiveAtMs = System.currentTimeMillis()
        updateActivity(activity)
        wrapPrivateAutofillDelegate(host.geckoContext)
        if (!snifferAttached && session.isOpen) {
            try {
                ExtensionManager.attachSession(session)
                snifferAttached = true
            } catch (_: Throwable) {}
        }
    }

    fun wrapPrivateAutofillDelegate(context: Context) {
        GeckoTabSessionDelegates.wrapPrivateAutofillDelegate(session, context, isPrivateMode)
    }

    fun onDetachedFromHost() {
        isTabAttached = false
        hostViewRef = null
    }

    fun onLocationCommitted(location: String) {
        currentPageUrl = location
        requestedUrl = location
    }

    fun onNavigationStarted(url: String) {
        currentPageUrl = url
        requestedUrl = url
        loadInProgress = true
        loadFailed = false
        committedOk = false
        pageScrollY = 0
        lastCompositorScrollY = 0f
    }

    fun onNavigationStopped(success: Boolean) {
        loadInProgress = false
        if (success) {
            loadFailed = false
            committedOk = true
        }
    }

    fun onNavigationError() {
        loadInProgress = false
        loadFailed = true
        restoreInsecureSetting()
    }

    fun loadFallbackUri(fallback: String) {
        mainHandler.post { if (!disposed && session.isOpen) session.loadUri(fallback) }
    }

    fun applyMediaPreferences() {
        val allowBackgroundMedia = BrowserBehaviorStore.backgroundPlayEnabled &&
            (isTabAttached || BrowserMediaCoordinator.shouldKeepSessionAliveOnPause(session))
        val suspend = !(allowBackgroundMedia ||
            BrowserMediaCoordinator.isInPipMode ||
            BrowserMediaCoordinator.canEnterPip())
        if (session.settings.suspendMediaWhenInactive != suspend) {
            session.settings.suspendMediaWhenInactive = suspend
        }
    }

    private fun applyDesktopModeSettings() {
        session.settings.userAgentMode = if (isDesktopMode) {
            GeckoSessionSettings.USER_AGENT_MODE_DESKTOP
        } else {
            GeckoSessionSettings.USER_AGENT_MODE_MOBILE
        }
        session.settings.viewportMode = if (isDesktopMode) {
            GeckoSessionSettings.VIEWPORT_MODE_DESKTOP
        } else {
            GeckoSessionSettings.VIEWPORT_MODE_MOBILE
        }
    }

    private fun applyFontSizeFactor(factor: Float) {
        val settings = runtime?.settings ?: return
        if (kotlin.math.abs(factor - 1.0f) < 0.01f) {
            settings.automaticFontSizeAdjustment = true
        } else {
            settings.automaticFontSizeAdjustment = false
            settings.fontSizeFactor = factor
        }
    }

    private fun beginInsecureBypass() {
        val settings = runtime?.settings ?: return
        if (previousInsecureSetting == null) {
            previousInsecureSetting = settings.allowInsecureConnections
        }
        settings.allowInsecureConnections = GeckoRuntimeSettings.ALLOW_ALL
        mainHandler.removeCallbacks(resetInsecureBypassRunnable)
        mainHandler.postDelayed(resetInsecureBypassRunnable, 30_000L)
    }

    fun restoreInsecureSetting() {
        val previous = previousInsecureSetting ?: return
        previousInsecureSetting = null
        mainHandler.removeCallbacks(resetInsecureBypassRunnable)
        try {
            runtime?.settings?.allowInsecureConnections = previous
        } catch (_: Exception) {}
    }

    fun canHibernate(): Boolean =
        !isTabAttached &&
            !isHibernated &&
            !loadInProgress &&
            session.isOpen &&
            !BrowserMediaCoordinator.shouldKeepSessionAliveOnPause(session)

    fun hibernate() {
        if (!canHibernate()) return
        isHibernated = true
        restoreInsecureSetting()
        try { session.setActive(false) } catch (_: Throwable) {}
        try { session.setPriorityHint(GeckoSession.PRIORITY_DEFAULT) } catch (_: Throwable) {}
        try { session.close() } catch (_: Throwable) {}
        android.util.Log.d("NavPerf", "Hibernated background GeckoSession (tab=$tabId)")
    }

    fun ensureSessionOpen(): Boolean {
        if (session.isOpen) return true
        val rt = runtime ?: return false
        return try {
            val wasHibernated = isHibernated
            isHibernated = false
            applyDesktopModeSettings()
            session.open(rt)
            ExtensionManager.attachSession(session)
            if (wasHibernated) {
                val state = savedSessionState
                if (state != null) {
                    session.restoreState(state)
                } else if (requestedUrl.isNotEmpty()) {
                    loadInProgress = true
                    session.loadUri(requestedUrl)
                }
            }
            true
        } catch (t: Throwable) {
            android.util.Log.e("NavPerf", "Session reopen failed (tab=$tabId)", t)
            false
        }
    }

    fun recoverSession() {
        if (!ensureSessionOpen()) return
        val url = requestedUrl.ifEmpty { currentPageUrl }
        if (url.isNotEmpty()) {
            loadFailed = false
            committedOk = false
            loadInProgress = true
            session.loadUri(url)
        } else {
            session.reload()
        }
    }

    fun retryNavigation() {
        if (needsSessionRecovery || !session.isOpen) {
            needsSessionRecovery = false
            recoverSession()
            return
        }
        val target = requestedUrl
        if ((loadInProgress || loadFailed || !committedOk) && target.isNotEmpty()) {
            loadFailed = false
            committedOk = false
            loadInProgress = true
            session.loadUri(target)
        } else {
            session.reload()
        }
    }

    fun invokeFlutter(method: String, arguments: Any?) {
        if (disposed) return
        if (Looper.myLooper() == Looper.getMainLooper()) {
            channel.invokeMethod(method, arguments)
        } else {
            mainHandler.post {
                if (!disposed) channel.invokeMethod(method, arguments)
            }
        }
    }

    fun requestAppLinkPrompt(
        payload: Map<String, Any?>,
        onDecision: (Boolean) -> Unit,
        attempt: Int = 0
    ) {
        mainHandler.post {
            if (disposed) {
                onDecision(false)
                return@post
            }
            channel.invokeMethod("onAppLinkPrompt", payload, object : MethodChannel.Result {
                override fun success(result: Any?) {
                    val map = result as? Map<*, *>
                    onDecision(map?.get("openInApp") as? Boolean ?: false)
                }
                override fun error(errorCode: String, errorMessage: String?, errorDetails: Any?) = onDecision(false)
                override fun notImplemented() {
                    if (attempt < 3 && !disposed) {
                        mainHandler.postDelayed({ requestAppLinkPrompt(payload, onDecision, attempt + 1) }, 120L)
                    } else {
                        onDecision(false)
                    }
                }
            })
        }
    }

    override fun onMethodCall(call: MethodCall, result: MethodChannel.Result) {
        when (call.method) {
            "loadUrl" -> {
                val url = call.argument<String>("url") ?: ""
                restoreInsecureSetting()
                needsSessionRecovery = false
                if (GeckoTabSessionDelegates.isDisplayableWebUrl(url) || url == "about:blank") requestedUrl = url
                loadFailed = false
                committedOk = false
                loadInProgress = true
                if (!ensureSessionOpen()) {
                    result.error("SESSION_CLOSED", "Unable to reopen GeckoSession", null)
                    return
                }
                hostViewRef?.get()?.onSessionWillLoad(this)
                session.loadUri(url)
                result.success(true)
            }
            "proceedInsecure" -> {
                val url = call.argument<String>("url") ?: ""
                beginInsecureBypass()
                needsSessionRecovery = false
                if (!ensureSessionOpen()) {
                    result.error("SESSION_CLOSED", "Unable to reopen GeckoSession", null)
                    return
                }
                hostViewRef?.get()?.onSessionWillLoad(this)
                if (url.isNotEmpty()) {
                    currentPageUrl = url
                    if (GeckoTabSessionDelegates.isDisplayableWebUrl(url)) requestedUrl = url
                    loadFailed = false
                    committedOk = false
                    loadInProgress = true
                    session.loadUri(url)
                } else {
                    session.reload()
                }
                result.success(true)
            }
            "goBack" -> {
                if (session.isOpen) session.goBack() else { needsSessionRecovery = false; recoverSession() }
                result.success(true)
            }
            "goForward" -> {
                if (session.isOpen) session.goForward() else { needsSessionRecovery = false; recoverSession() }
                result.success(true)
            }
            "reload", "retry" -> {
                retryNavigation()
                result.success(true)
            }
            "restoreCommittedUrl" -> {
                val url = call.argument<String>("url") ?: ""
                if (url.isNotEmpty()) {
                    currentPageUrl = url
                    requestedUrl = url
                    loadFailed = false
                    loadInProgress = false
                    committedOk = true
                    if (!ensureSessionOpen()) {
                        result.error("SESSION_CLOSED", "Unable to reopen GeckoSession", null)
                        return
                    }
                    hostViewRef?.get()?.onSessionWillLoad(this)
                    session.loadUri(url)
                }
                result.success(true)
            }
            "stop" -> {
                val wasLoading = loadInProgress
                if (session.isOpen) session.stop()
                loadInProgress = false
                hostViewRef?.get()?.onSessionPageStop(this)
                if (wasLoading) invokeFlutter("onPageStop", mapOf("success" to false))
                result.success(true)
            }
            "exitFullScreen" -> {
                isContentFullScreen = false
                hostViewRef?.get()?.onSessionFullScreenChanged(this, false)
                if (session.isOpen) session.exitFullScreen()
                result.success(true)
            }
            "setFontSizeFactor" -> {
                applyFontSizeFactor((call.argument<Number>("factor"))?.toFloat() ?: 1.0f)
                result.success(true)
            }
            "setDesktopMode" -> {
                isDesktopMode = call.argument<Boolean>("enabled") ?: false
                applyDesktopModeSettings()
                if (session.isOpen) session.reload(GeckoSession.LOAD_FLAGS_BYPASS_CACHE)
                result.success(true)
            }
            "findInPage" -> {
                val text = call.argument<String>("text") ?: ""
                val forward = call.argument<Boolean>("forward") ?: true
                if (session.isOpen) {
                    if (text.isNotEmpty()) {
                        val flags = if (forward) GeckoSession.FINDER_FIND_FORWARD else GeckoSession.FINDER_FIND_BACKWARDS
                        session.finder.find(text, flags).accept { res ->
                            invokeFlutter("onFinderResult", mapOf("current" to (res?.current ?: 0), "total" to (res?.total ?: 0), "searchString" to (res?.searchString ?: "")))
                        }
                    } else {
                        session.finder.clear()
                        invokeFlutter("onFinderResult", mapOf("current" to 0, "total" to 0, "searchString" to ""))
                    }
                }
                result.success(true)
            }
            "clearFindInPage" -> {
                if (session.isOpen) session.finder.clear()
                result.success(true)
            }
            "saveAsPdf" -> {
                if (!session.isOpen) { result.success(null); return }
                session.saveAsPdf().accept({ stream ->
                    if (stream == null) { result.success(null); return@accept }
                    CoroutineScope(Dispatchers.Main).launch {
                        result.success(BrowserPageActionHelper.savePdfToDownloads(appContext, stream, currentTitle))
                    }
                }, { result.success(null) })
            }
            "printPage" -> {
                if (!session.isOpen) { result.success(false); return }
                session.didPrintPageContent().accept({ ok -> result.success(ok == true) }, { result.success(false) })
            }
            else -> result.notImplemented()
        }
    }

    fun dispose() {
        disposed = true
        cancelPendingPersist()
        onDetachedFromHost()
        channel.setMethodCallHandler(null)
        restoreInsecureSetting()
        mainHandler.removeCallbacksAndMessages(null)
        BrowserMediaCoordinator.onSessionDisposed(session)
        try { session.setActive(false) } catch (_: Throwable) {}
        try { session.close() } catch (_: Throwable) {}
    }
}
