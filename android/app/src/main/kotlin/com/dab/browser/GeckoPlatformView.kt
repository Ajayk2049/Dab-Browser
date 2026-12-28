package com.dab.browser

import android.animation.Animator
import android.animation.AnimatorListenerAdapter
import android.animation.ValueAnimator
import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import android.content.res.Configuration
import android.os.Build
import android.view.HapticFeedbackConstants
import android.view.MotionEvent
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.View
import android.view.ViewGroup
import android.view.animation.PathInterpolator
import android.widget.FrameLayout
import androidx.swiperefreshlayout.widget.SwipeRefreshLayout
import io.flutter.plugin.common.BinaryMessenger
import io.flutter.plugin.common.MethodCall
import io.flutter.plugin.common.MethodChannel
import io.flutter.plugin.platform.PlatformView
import org.mozilla.geckoview.*

/**
 * Single shared [PlatformView] hosting one [GeckoView] + [SurfaceView] for the
 * entire browser. Individual tabs live in [GeckoSessionManager] as
 * [GeckoTabSession]s and are swapped onto this view on tab switch.
 */
class GeckoPlatformView(
    context: Context,
    id: Int,
    creationParams: Map<String?, Any?>?,
    messenger: BinaryMessenger
) : PlatformView, MethodChannel.MethodCallHandler {

    val geckoContext: Context = context
    private val channel = MethodChannel(messenger, "com.dab/geckoview_$id")

    private val rootContainer: FrameLayout = object : FrameLayout(context) {
        init {
            clipChildren = true
            clipToPadding = true
        }

        override fun onConfigurationChanged(newConfig: Configuration) {
            super.onConfigurationChanged(newConfig)
            handleDensityChangeIfNeeded()
        }
    }

    private val geckoView = RefreshAwareGeckoView(context)
    private val pullToRefresh: SwipeRefreshLayout =
        object : SwipeRefreshLayout(context) {
            private var isMultiTouchGesture = false
            private var lastTouchScreenY = 0f
            private var activeTouchPointerId = MotionEvent.INVALID_POINTER_ID
            private val screenLoc = IntArray(2)

            override fun canChildScrollUp(): Boolean {
                val scrollY = attachedSession?.pageScrollY ?: 0
                return scrollY > 0 || isContentFullScreen || !geckoView.canOverscrollTop()
            }

            override fun dispatchTouchEvent(ev: MotionEvent): Boolean {
                trackChromeScrollTouch(ev)
                return super.dispatchTouchEvent(ev)
            }

            private fun pointerScreenY(ev: MotionEvent, pointerIndex: Int): Float {
                getLocationOnScreen(screenLoc)
                return ev.getY(pointerIndex) + screenLoc[1]
            }

            private fun trackChromeScrollTouch(ev: MotionEvent) {
                when (ev.actionMasked) {
                    MotionEvent.ACTION_DOWN -> {
                        isMultiTouchGesture = false
                        activeTouchPointerId = ev.getPointerId(0)
                        lastTouchScreenY = pointerScreenY(ev, 0)
                        scrollDragAccumPx = 0f
                    }
                    MotionEvent.ACTION_POINTER_DOWN -> {
                        isMultiTouchGesture = true
                        scrollDragAccumPx = 0f
                    }
                    MotionEvent.ACTION_MOVE -> {
                        if (isMultiTouchGesture || ev.pointerCount > 1 || isContentFullScreen || isRefreshing) return
                        val idx = ev.findPointerIndex(activeTouchPointerId)
                        if (idx < 0) return
                        val screenY = pointerScreenY(ev, idx)
                        val deltaY = lastTouchScreenY - screenY
                        lastTouchScreenY = screenY
                        handleScrollDragDelta(deltaY)
                    }
                    MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                        activeTouchPointerId = MotionEvent.INVALID_POINTER_ID
                        scrollDragAccumPx = 0f
                    }
                }
            }

            override fun onInterceptTouchEvent(ev: MotionEvent): Boolean {
                when (ev.actionMasked) {
                    MotionEvent.ACTION_DOWN -> isMultiTouchGesture = false
                    MotionEvent.ACTION_POINTER_DOWN -> isMultiTouchGesture = true
                }
                return !isMultiTouchGesture && super.onInterceptTouchEvent(ev)
            }
        }

    var attachedTabId: String? = null
        private set
    private var lastRequestedTabId: String? = null
    private var attachedSession: GeckoTabSession? = null

    private var isContentFullScreen: Boolean = false
    private var isChromeVisible: Boolean = true
    private var scrollDragAccumPx: Float = 0f
    private var lastChromeToggleAtMs: Long = 0L
    private var scrollHideThresholdPx: Float = 48f * context.resources.displayMetrics.density
    private var scrollShowThresholdPx: Float = 32f * context.resources.displayMetrics.density
    private var toolbarPosition: String = creationParams?.get("toolbarPosition") as? String ?: "bottom"
    private var surfaceColorInt: Int = (creationParams?.get("surfaceColor") as? Number)?.toInt() ?: android.graphics.Color.TRANSPARENT
    private var topBarOffsetPx: Float = 0f
    private var bottomBarHeightPx: Int = (64f * context.resources.displayMetrics.density + 0.5f).toInt()
    private var lastDynamicToolbarMaxHeight: Int = -1
    private var lastVerticalClipping: Int = Int.MIN_VALUE
    private var chromeVisibleFraction: Float = 1f
    private var chromeAnimator: ValueAnimator? = null
    private val useHcpp: Boolean = creationParams?.get("useHcpp") as? Boolean ?: true
    private var lastDensityDpi: Int = context.applicationContext.resources.configuration.densityDpi
    private var lastSmallestWidthDp: Int = context.applicationContext.resources.configuration.smallestScreenWidthDp
    private var keyboardOpen: Boolean = false
    private val refreshTimeout = Runnable { pullToRefresh.isRefreshing = false }

    /**
     * One fresh compositor frame after the IME animation settles. The Gecko
     * surface no longer resizes with the keyboard (the Flutter overlay chrome
     * owns the IME inset), but the compositor can still hold a stale
     * mid-animation buffer; this repaint clears it (Flutter #191094 class).
     */
    private val imeSettleRepaint = Runnable {
        val active = attachedSession ?: return@Runnable
        if (isAppForeground && active.session.isOpen) {
            geckoView.invalidate()
            geckoView.requestLayout()
        }
    }

    private var isAppForeground: Boolean = creationParams?.get("isAppForeground") as? Boolean ?: true
    @Volatile private var surfaceDestroyedSinceResume: Boolean = false
    private var lastEffectiveActive: Boolean = false
    private var lastChromeTranslationY: Float = Float.NaN
    private var guardedSurfaceView: SurfaceView? = null

    init {
        GeckoSessionManager.registerHostView(this)
        channel.setMethodCallHandler(this)
        refreshDensityMetrics()
        setupPullToRefresh(creationParams)
        keyboardOpen = creationParams?.get("keyboardOpen") as? Boolean ?: false
        applyDynamicToolbarMetrics(force = true)

        geckoView.autofillEnabled = true
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            geckoView.importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_YES
        }
        geckoView.isFocusable = true
        geckoView.isFocusableInTouchMode = true
        geckoView.descendantFocusability = ViewGroup.FOCUS_AFTER_DESCENDANTS
        geckoView.setOnTouchListener { v, event ->
            if (event.action == MotionEvent.ACTION_DOWN && !v.hasFocus()) {
                v.requestFocus()
            }
            false
        }

        BrowserMediaCoordinator.register(this, geckoContext)

        val initialTabId = creationParams?.get("tabId") as? String
        if (!initialTabId.isNullOrEmpty() && GeckoSessionManager.getSession(initialTabId) != null) {
            attachTab(initialTabId)
        } else {
            setContentVisible(false)
        }
    }

    private tailrec fun Context.findActivity(): Activity? = when (this) {
        is Activity -> this
        is ContextWrapper -> baseContext.findActivity()
        else -> null
    }

    private fun findSurfaceView(root: ViewGroup): SurfaceView? {
        for (i in 0 until root.childCount) {
            when (val child = root.getChildAt(i)) {
                is SurfaceView -> return child
                is ViewGroup -> findSurfaceView(child)?.let { return it }
            }
        }
        return null
    }

    private fun setContentVisible(visible: Boolean) {
        // Use INVISIBLE rather than GONE so Android keeps the SurfaceView alive
        // across quick visits to Home or tab switches, preventing Gecko compositor
        // freezes and blank surfaces on return.
        val target = if (visible) View.VISIBLE else View.INVISIBLE
        if (rootContainer.visibility != target) rootContainer.visibility = target
        if (geckoView.visibility != target) geckoView.visibility = target
        val surface = findSurfaceView(geckoView)
        if (surface != null && surface.visibility != target) {
            surface.visibility = target
        }
    }

    fun attachTab(tabId: String) {
        lastRequestedTabId = tabId
        val next = GeckoSessionManager.getSession(tabId)
        if (next == null) {
            detachCurrentSession()
            return
        }
        if (attachedTabId == tabId && attachedSession === next && geckoView.session === next.session) {
            setContentVisible(true)
            applyActiveState()
            return
        }

        val prev = attachedSession
        if (prev != null && prev !== next) {
            if (prev.session.isOpen && !BrowserMediaCoordinator.shouldKeepSessionAliveOnPause(prev.session)) {
                prev.session.setActive(false)
                prev.session.setPriorityHint(GeckoSession.PRIORITY_DEFAULT)
            }
            prev.onDetachedFromHost()
            prev.applyMediaPreferences()
        }

        // Only cover when swapping to a different session; returning to the
        // same already-painted session avoids a stuck solid cover.
        val swappingSession = geckoView.session !== next.session
        if (swappingSession) {
            geckoView.coverUntilFirstPaint(surfaceColorInt)
        }
        setContentVisible(true)

        if (!next.ensureSessionOpen()) {
            detachCurrentSession()
            return
        }
        if (swappingSession) {
            // GeckoView.setSession releases the previous session atomically
            // without creating an unattached gap frame.
            geckoView.setSession(next.session)
            geckoView.postDelayed({
                if (attachedSession === next && isAppForeground && next.session.isOpen) {
                    geckoView.invalidate()
                    geckoView.requestLayout()
                }
            }, 220L)
        }

        attachedTabId = tabId
        attachedSession = next
        next.onAttachedToHost(this, geckoContext.findActivity())
        attachBackgroundSurfaceGuard()

        surfaceDestroyedSinceResume = false
        isContentFullScreen = next.isContentFullScreen
        finishPullToRefresh()
        applyDynamicToolbarMetrics(force = true)
        updateChromeTranslation(isChromeVisible, animate = false)

        lastEffectiveActive = false
        applyActiveState()
        GeckoSessionManager.trimBackgroundTabs()
    }

    fun detachCurrentSession() {
        lastRequestedTabId = null
        detachInternal()
    }

    /** Detaches the active session for deep-background hibernation while keeping [lastRequestedTabId] for resume. */
    fun detachForHibernation() {
        detachInternal()
    }

    private fun detachInternal() {
        val prev = attachedSession
        attachedTabId = null
        attachedSession = null
        setContentVisible(false)
        if (prev != null) {
            if (prev.session.isOpen && !BrowserMediaCoordinator.shouldKeepSessionAliveOnPause(prev.session)) {
                prev.session.setActive(false)
                prev.session.setPriorityHint(GeckoSession.PRIORITY_DEFAULT)
            }
            prev.onDetachedFromHost()
            prev.applyMediaPreferences()
        }
        if (geckoView.session != null) {
            try { geckoView.releaseSession() } catch (_: Throwable) {}
        }
        isContentFullScreen = false
        lastEffectiveActive = false
        finishPullToRefresh()
    }

    private fun attachBackgroundSurfaceGuard() {
        val sv = findSurfaceView(geckoView) ?: return
        if (guardedSurfaceView === sv) return
        guardedSurfaceView = sv
        sv.holder.addCallback(object : SurfaceHolder.Callback {
            override fun surfaceCreated(holder: SurfaceHolder) {
                val active = attachedSession
                if (surfaceDestroyedSinceResume && active != null && isAppForeground && active.session.isOpen) {
                    surfaceDestroyedSinceResume = false
                    geckoView.post { forceRepaintAfterSurfaceRestore() }
                }
            }

            override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
                val active = attachedSession
                if (surfaceDestroyedSinceResume && active != null && isAppForeground && active.session.isOpen) {
                    surfaceDestroyedSinceResume = false
                    geckoView.post { forceRepaintAfterSurfaceRestore() }
                }
            }

            override fun surfaceDestroyed(holder: SurfaceHolder) {
                surfaceDestroyedSinceResume = true
                geckoView.post {
                    val active = attachedSession ?: return@post
                    if (active.session.isOpen &&
                        BrowserMediaCoordinator.shouldKeepSessionAliveOnPause(active.session)
                    ) {
                        active.keptActiveAcrossPause = true
                        active.session.setActive(true)
                        active.session.setPriorityHint(GeckoSession.PRIORITY_HIGH)
                    }
                }
            }
        })
    }

    private fun forceRepaintAfterSurfaceRestore() {
        val active = attachedSession ?: return
        if (!isAppForeground || !active.session.isOpen) return
        setContentVisible(true)
        if (geckoView.session !== active.session) {
            geckoView.setSession(active.session)
            active.wrapPrivateAutofillDelegate(geckoContext)
            attachBackgroundSurfaceGuard()
        }
        if (!BrowserMediaCoordinator.isInPipMode && active.keptActiveAcrossPause) {
            active.keptActiveAcrossPause = false
            active.session.setActive(false)
        }
        active.session.setActive(true)
        active.session.setPriorityHint(GeckoSession.PRIORITY_HIGH)
        geckoView.invalidate()
        geckoView.requestLayout()
    }

    private fun applyActiveState() {
        val active = attachedSession
        val effectiveActive = active != null && isAppForeground
        val wasEffectiveActive = lastEffectiveActive
        lastEffectiveActive = effectiveActive
        active?.applyMediaPreferences()

        if (active == null) {
            setContentVisible(false)
            return
        }

        if (effectiveActive) {
            setContentVisible(true)
            if (active.needsSessionRecovery) {
                active.needsSessionRecovery = false
                active.recoverSession()
            }
            if (!active.session.isOpen) return
            val needsAttach = geckoView.session !== active.session
            if (needsAttach) {
                geckoView.setSession(active.session)
                active.wrapPrivateAutofillDelegate(geckoContext)
                attachBackgroundSurfaceGuard()
            }
            if (!BrowserMediaCoordinator.isInPipMode && active.keptActiveAcrossPause && !surfaceDestroyedSinceResume) {
                active.keptActiveAcrossPause = false
                active.session.setActive(false)
            }
            active.session.setActive(true)
            active.session.setPriorityHint(GeckoSession.PRIORITY_HIGH)
            if (!wasEffectiveActive || needsAttach) {
                geckoView.invalidate()
                geckoView.requestLayout()
            }
        } else {
            if (active.session.isOpen && (wasEffectiveActive || isAppForeground)) {
                if (!BrowserMediaCoordinator.shouldKeepSessionAliveOnPause(active.session)) {
                    active.session.setActive(false)
                    active.session.setPriorityHint(GeckoSession.PRIORITY_DEFAULT)
                }
            }
        }
    }

    // --- Session callbacks ---

    fun onSessionWillLoad(tabSession: GeckoTabSession) {
        if (attachedSession === tabSession) {
            setContentVisible(true)
            if (geckoView.session !== tabSession.session) {
                geckoView.setSession(tabSession.session)
            }
            if (isAppForeground) {
                tabSession.session.setActive(true)
                tabSession.session.setPriorityHint(GeckoSession.PRIORITY_HIGH)
            }
        }
    }

    fun onSessionPageStart(tabSession: GeckoTabSession) {
        if (attachedSession === tabSession) {
            scrollDragAccumPx = 0f
            setChromeVisible(true)
        }
    }

    fun onSessionPageStop(tabSession: GeckoTabSession) {
        if (attachedSession === tabSession) {
            finishPullToRefresh()
        }
    }

    fun onSessionScrolledToTop(tabSession: GeckoTabSession) {
        if (attachedSession === tabSession) {
            setChromeVisible(true)
        }
    }

    fun onSessionFullScreenChanged(tabSession: GeckoTabSession, fullScreen: Boolean) {
        if (attachedSession === tabSession) {
            isContentFullScreen = fullScreen
            if (fullScreen) finishPullToRefresh()
            applyDynamicToolbarMetrics(force = true)
            updateChromeTranslation(isChromeVisible, animate = false)
        }
    }

    fun onSessionNeedsRecovery(tabSession: GeckoTabSession) {
        if (attachedSession === tabSession && isAppForeground) {
            applyActiveState()
        }
    }

    fun performLongPressHaptic() {
        geckoView.performHapticFeedback(HapticFeedbackConstants.LONG_PRESS)
    }

    // --- Pull-to-refresh & chrome metrics ---

    private fun setupPullToRefresh(params: Map<String?, Any?>?) {
        rootContainer.setBackgroundColor(surfaceColorInt)
        pullToRefresh.setBackgroundColor(surfaceColorInt)
        geckoView.coverUntilFirstPaint(surfaceColorInt)
        (params?.get("refreshColor") as? Number)?.let {
            pullToRefresh.setColorSchemeColors(it.toInt())
        }
        (params?.get("refreshBackgroundColor") as? Number)?.let {
            pullToRefresh.setProgressBackgroundColorSchemeColor(it.toInt())
        }
        pullToRefresh.addView(
            geckoView,
            ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT
            )
        )
        rootContainer.addView(
            pullToRefresh,
            FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT
            )
        )
        pullToRefresh.setOnRefreshListener { startPullToRefresh() }
        pullToRefresh.translationY = topBarOffsetPx
        lastChromeTranslationY = topBarOffsetPx
    }

    private fun startPullToRefresh() {
        val active = attachedSession
        if (active == null || isContentFullScreen) {
            pullToRefresh.isRefreshing = false
            return
        }
        geckoView.removeCallbacks(refreshTimeout)
        geckoView.postDelayed(refreshTimeout, 12_000)
        active.retryNavigation()
    }

    private fun finishPullToRefresh() {
        geckoView.removeCallbacks(refreshTimeout)
        if (pullToRefresh.isRefreshing) {
            pullToRefresh.isRefreshing = false
        }
    }

    private fun handleDensityChangeIfNeeded() {
        val appCfg = geckoContext.applicationContext.resources.configuration
        val currentDpi = appCfg.densityDpi
        val currentSw = appCfg.smallestScreenWidthDp
        if (currentDpi == lastDensityDpi && currentSw == lastSmallestWidthDp) return
        lastDensityDpi = currentDpi
        lastSmallestWidthDp = currentSw
        runCatching { GeckoRuntimeProvider.get(geckoContext).configurationChanged(appCfg) }
        refreshDensityMetrics()
        applyDynamicToolbarMetrics(force = true)
        updateChromeTranslation(isChromeVisible, animate = false)
        geckoView.requestLayout()
        geckoView.invalidate()
    }

    private fun refreshDensityMetrics() {
        val density = geckoContext.applicationContext.resources.displayMetrics.density
        scrollHideThresholdPx = 48f * density
        scrollShowThresholdPx = 32f * density
        when (toolbarPosition) {
            "top" -> {
                topBarOffsetPx = 64f * density
                bottomBarHeightPx = 0
            }
            "tablet" -> {
                // TabletTabStrip (40dp) + TabletNavigationBar (60dp)
                topBarOffsetPx = 100f * density
                bottomBarHeightPx = 0
            }
            else -> {
                topBarOffsetPx = 0f
                bottomBarHeightPx = (64f * density + 0.5f).toInt()
            }
        }
    }

    /**
     * Reserve the hideable app-chrome height via Gecko's dynamic-toolbar API
     * (same model as Firefox for Android / ClintGecko). Keeping this constant
     * across keyboard toggles avoids ICB reflows while typing, and animating
     * vertical clipping from 0 (chrome visible) to -maxHeight (chrome hidden)
     * keeps site-fixed bottom bars flush above the app bar when shown and
     * flush at the screen edge when hidden.
     */
    private fun dynamicChromeMaxHeightPx(): Int =
        if (isContentFullScreen || BrowserMediaCoordinator.isInPipMode) {
            0
        } else {
            topBarOffsetPx.toInt() + bottomBarHeightPx
        }

    private fun applyDynamicToolbarMetrics(force: Boolean = false) {
        val maxHeight = dynamicChromeMaxHeightPx()
        if (force || maxHeight != lastDynamicToolbarMaxHeight) {
            lastDynamicToolbarMaxHeight = maxHeight
            // GeckoView.Display.setDynamicToolbarMaxHeight resets clipping to 0.
            lastVerticalClipping = 0
            geckoView.setDynamicToolbarMaxHeight(maxHeight)
        }
        applyVerticalClipping(force = force)
    }

    private fun applyVerticalClipping(force: Boolean = false) {
        val maxHeight = dynamicChromeMaxHeightPx()
        val clipping = if (maxHeight <= 0) {
            0
        } else {
            val hiddenFraction = (1f - chromeVisibleFraction).coerceIn(0f, 1f)
            -kotlin.math.round(maxHeight * hiddenFraction).toInt()
        }
        if (force || clipping != lastVerticalClipping) {
            lastVerticalClipping = clipping
            geckoView.setVerticalClipping(clipping)
        }
    }

    private fun applyChromeFraction(fraction: Float) {
        chromeVisibleFraction = fraction.coerceIn(0f, 1f)
        val targetY = if (isContentFullScreen || BrowserMediaCoordinator.isInPipMode) {
            0f
        } else {
            topBarOffsetPx * chromeVisibleFraction
        }
        if (kotlin.math.abs(pullToRefresh.translationY - targetY) >= 0.5f) {
            pullToRefresh.translationY = targetY
        }
        lastChromeTranslationY = targetY
        applyVerticalClipping()
    }

    private fun updateChromeTranslation(visible: Boolean, animate: Boolean = true) {
        val targetFraction = if (isContentFullScreen || BrowserMediaCoordinator.isInPipMode || visible) 1f else 0f
        val shouldAnimate = animate && useHcpp && !isContentFullScreen && !BrowserMediaCoordinator.isInPipMode
        if (!shouldAnimate) {
            chromeAnimator?.cancel()
            chromeAnimator = null
            applyChromeFraction(targetFraction)
            return
        }
        val activeAnim = chromeAnimator
        if (kotlin.math.abs(chromeVisibleFraction - targetFraction) < 0.001f &&
            (activeAnim == null || !activeAnim.isRunning)
        ) {
            applyChromeFraction(targetFraction)
            return
        }
        activeAnim?.cancel()
        val startFraction = chromeVisibleFraction
        chromeAnimator = ValueAnimator.ofFloat(startFraction, targetFraction).apply {
            duration = 200L
            interpolator = PathInterpolator(0.215f, 0.61f, 0.355f, 1.0f)
            addUpdateListener { anim ->
                applyChromeFraction(anim.animatedValue as Float)
            }
            addListener(object : AnimatorListenerAdapter() {
                private var cancelled = false

                override fun onAnimationCancel(animation: Animator) {
                    cancelled = true
                }

                override fun onAnimationEnd(animation: Animator) {
                    if (!cancelled) {
                        applyChromeFraction(targetFraction)
                        geckoView.requestLayout()
                    }
                    if (chromeAnimator === animation) {
                        chromeAnimator = null
                    }
                }
            })
            start()
        }
    }

    private fun setChromeVisible(visible: Boolean, notifyFlutter: Boolean = true) {
        val target = if (isContentFullScreen) true else visible
        if (isChromeVisible == target) {
            if (!notifyFlutter) updateChromeTranslation(target, animate = true)
            return
        }
        isChromeVisible = target
        scrollDragAccumPx = 0f
        lastChromeToggleAtMs = android.os.SystemClock.uptimeMillis()
        updateChromeTranslation(target, animate = true)
        if (notifyFlutter) {
            attachedSession?.invokeFlutter("onChromeVisibilityChanged", mapOf("visible" to target))
        }
    }

    private fun handleScrollDragDelta(deltaY: Float) {
        if (android.os.SystemClock.uptimeMillis() - lastChromeToggleAtMs < 400L) {
            scrollDragAccumPx = 0f
            return
        }
        if (geckoView.isContentHandlingTouch() || !geckoView.canScrollVerticallyInGesture()) {
            scrollDragAccumPx = 0f
            return
        }
        if ((deltaY > 0f && scrollDragAccumPx < 0f) || (deltaY < 0f && scrollDragAccumPx > 0f)) {
            scrollDragAccumPx = 0f
        }
        scrollDragAccumPx += deltaY
        if (scrollDragAccumPx >= scrollHideThresholdPx) {
            setChromeVisible(false)
        } else if (scrollDragAccumPx <= -scrollShowThresholdPx) {
            setChromeVisible(true)
        }
    }

    // --- Media / Lifecycle hooks ---

    fun applyMediaPreferences() {
        attachedSession?.applyMediaPreferences()
    }

    fun onPipModeChanged(inPip: Boolean) {
        applyMediaPreferences()
        pullToRefresh.isEnabled = !inPip
        if (inPip) finishPullToRefresh()
        applyDynamicToolbarMetrics(force = true)
        updateChromeTranslation(isChromeVisible, animate = false)
        val active = attachedSession ?: return
        if (!active.session.isOpen) return
        if (inPip) {
            active.keptActiveAcrossPause = true
            active.session.setActive(true)
            active.session.setPriorityHint(GeckoSession.PRIORITY_HIGH)
            geckoView.invalidate()
            geckoView.requestLayout()
        }
    }

    fun onActivityResumed() {
        if (isAppForeground && !BrowserMediaCoordinator.isInPipMode) return
        if (!isAppForeground) {
            isAppForeground = true
            BrowserMediaCoordinator.setAppForeground(geckoContext, true)
        }
        handleDensityChangeIfNeeded()
        if (attachedSession == null) {
            val resumeTabId = lastRequestedTabId
            if (resumeTabId != null && GeckoSessionManager.getSession(resumeTabId) != null) {
                geckoView.postOnAnimation {
                    if (isAppForeground && attachedSession == null) {
                        attachTab(resumeTabId)
                    }
                }
            }
            return
        }
        applyMediaPreferences()
        pullToRefresh.isEnabled = !BrowserMediaCoordinator.isInPipMode
        updateChromeTranslation(isChromeVisible, animate = false)
        lastEffectiveActive = false
        geckoView.postOnAnimation {
            if (isAppForeground && attachedSession != null) applyActiveState()
        }
    }

    fun onActivityStopped() {
        if (BrowserMediaCoordinator.isInPipMode) return
        if (!isAppForeground) return
        isAppForeground = false
        lastEffectiveActive = false
        val active = attachedSession ?: return
        if (!active.session.isOpen) return
        if (!BrowserMediaCoordinator.shouldKeepSessionAliveOnPause(active.session)) {
            if (!BrowserBehaviorStore.backgroundPlayEnabled) {
                BrowserMediaCoordinator.dispatchPause()
            }
            if (isContentFullScreen) {
                isContentFullScreen = false
                active.isContentFullScreen = false
                applyDynamicToolbarMetrics(force = true)
                active.session.exitFullScreen()
            }
            active.session.setActive(false)
            active.session.setPriorityHint(GeckoSession.PRIORITY_DEFAULT)
        } else {
            active.keptActiveAcrossPause = true
            active.session.setActive(true)
            active.session.setPriorityHint(GeckoSession.PRIORITY_HIGH)
        }
    }

    override fun getView(): View = rootContainer

    override fun onMethodCall(call: MethodCall, result: MethodChannel.Result) {
        when (call.method) {
            "attachTab" -> {
                val tabId = call.argument<String>("tabId") ?: ""
                if (tabId.isEmpty()) detachCurrentSession() else attachTab(tabId)
                result.success(true)
            }
            "detachTab" -> {
                detachCurrentSession()
                result.success(true)
            }
            "setChromeVisible" -> {
                val visible = call.argument<Boolean>("visible") ?: true
                setChromeVisible(visible, notifyFlutter = false)
                result.success(true)
            }
            "setRoutePaused" -> {
                val paused = call.argument<Boolean>("paused") ?: false
                if (paused) {
                    setContentVisible(false)
                } else if (attachedSession != null) {
                    setContentVisible(true)
                    geckoView.invalidate()
                    geckoView.requestLayout()
                }
                result.success(true)
            }
            "setChromeMetrics" -> {
                call.argument<String>("toolbarPosition")?.let { toolbarPosition = it }
                (call.argument<Number>("surfaceColor") as? Number)?.let { color ->
                    surfaceColorInt = color.toInt()
                    rootContainer.setBackgroundColor(surfaceColorInt)
                    pullToRefresh.setBackgroundColor(surfaceColorInt)
                    // coverUntilFirstPaint is intentionally NOT re-armed here:
                    // its cover only clears on the compositor's next FirstPaint,
                    // so arming it mid-session (every keyboard toggle ships
                    // surfaceColor) left a stale opaque cover over a live
                    // page. It stays reserved for session attach (attachTab)
                    // and view init (setupPullToRefresh).
                }
                refreshDensityMetrics()
                val keyboardNowOpen = call.argument<Boolean>("keyboardOpen") ?: false
                if (keyboardNowOpen != keyboardOpen) {
                    keyboardOpen = keyboardNowOpen
                    if (!keyboardOpen) {
                        geckoView.removeCallbacks(imeSettleRepaint)
                        geckoView.postDelayed(imeSettleRepaint, 300L)
                    }
                }
                applyDynamicToolbarMetrics()
                updateChromeTranslation(isChromeVisible, animate = false)
                geckoView.requestLayout()
                result.success(true)
            }
            else -> result.notImplemented()
        }
    }

    override fun dispose() {
        GeckoSessionManager.unregisterHostView(this)
        channel.setMethodCallHandler(null)
        BrowserMediaCoordinator.unregister(this)
        geckoView.removeCallbacks(refreshTimeout)
        geckoView.removeCallbacks(imeSettleRepaint)
        chromeAnimator?.cancel()
        chromeAnimator = null
        pullToRefresh.setOnRefreshListener(null)
        detachCurrentSession()
    }
}
