package com.dab.browser

import android.app.Activity
import android.content.Context
import android.os.Build
import android.view.autofill.AutofillManager
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import org.mozilla.geckoview.*

/**
 * Modular delegate builders and URL/error helpers for [GeckoTabSession]
 * to keep session lifecycle and delegate wiring cleanly separated.
 */
internal object GeckoTabSessionDelegates {

    private val downloadExtensions = listOf(
        ".apk", ".zip", ".rar", ".7z", ".tar", ".gz", ".bin", ".iso",
        ".pdf", ".dmg", ".exe", ".torrent"
    )
    private val mediaExtensions = listOf(
        ".mp4", ".mkv", ".webm", ".avi", ".mov", ".m4a", ".mp3", ".aac",
        ".wav", ".flac", ".ogg", ".opus", ".m3u8", ".ts"
    )

    fun isDisplayableWebUrl(url: String): Boolean {
        val lower = url.lowercase()
        return lower.startsWith("http://") ||
            lower.startsWith("https://") ||
            lower.startsWith("file:") ||
            lower.startsWith("data:")
    }

    fun isDisplayableLocation(url: String, requestedUrl: String): Boolean =
        isDisplayableWebUrl(url) || (url == "about:blank" && requestedUrl == "about:blank")

    fun isDownloadable(url: String): Boolean {
        val clean = url.substringBefore('?').substringBefore('#')
        return downloadExtensions.any { clean.endsWith(it) } || url.contains(".torrent")
    }

    fun isMediaStream(url: String): Boolean {
        val clean = url.substringBefore('?').substringBefore('#')
        return mediaExtensions.any { clean.endsWith(it) } ||
            url.contains("googlevideo.com/videoplayback") ||
            url.contains("/hls/") || url.contains(".m3u8?")
    }

    fun isSearchOrUiMedia(url: String, pageUrl: String): Boolean {
        val u = url.lowercase()
        val p = pageUrl.lowercase()
        if (u.contains("gstatic.com/") || u.contains("translate.google.") || u.contains("google.com/speech-api")) {
            return true
        }
        return p.contains("google.") && p.contains("/search") ||
            p.contains("bing.com/search") ||
            p.contains("duckduckgo.com/") ||
            p.contains("search.brave.com/") ||
            p.contains("startpage.com/")
    }

    fun getMediaType(url: String): String {
        return if (url.contains("audio") || url.endsWith(".mp3") || url.endsWith(".m4a") || url.endsWith(".aac")) "audio"
        else if (url.contains(".m3u8") || url.contains("/hls/")) "stream"
        else "video"
    }

    fun wrapPrivateAutofillDelegate(session: GeckoSession, context: Context, isPrivateMode: Boolean) {
        if (!isPrivateMode) return
        val base = session.autofillDelegate ?: return
        if (base is PrivateAutofillDelegate) return
        session.autofillDelegate = PrivateAutofillDelegate(context.applicationContext, base)
    }

    private class PrivateAutofillDelegate(
        private val context: Context,
        private val delegate: Autofill.Delegate
    ) : Autofill.Delegate {
        override fun onSessionCommit(session: GeckoSession, node: Autofill.Node, data: Autofill.NodeData) {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                try {
                    context.getSystemService(AutofillManager::class.java)?.cancel()
                } catch (_: Throwable) {}
            }
        }
        override fun onNodeAdd(session: GeckoSession, node: Autofill.Node, data: Autofill.NodeData) = delegate.onNodeAdd(session, node, data)
        override fun onNodeRemove(session: GeckoSession, node: Autofill.Node, data: Autofill.NodeData) = delegate.onNodeRemove(session, node, data)
        override fun onNodeUpdate(session: GeckoSession, node: Autofill.Node, data: Autofill.NodeData) = delegate.onNodeUpdate(session, node, data)
        override fun onNodeFocus(session: GeckoSession, node: Autofill.Node, data: Autofill.NodeData) = delegate.onNodeFocus(session, node, data)
        override fun onNodeBlur(session: GeckoSession, node: Autofill.Node, data: Autofill.NodeData) = delegate.onNodeBlur(session, node, data)
    }

    fun bindActivityDelegates(tab: GeckoTabSession, activity: Activity) {
        val s = tab.session
        s.selectionActionDelegate = BrowserSelectionActionDelegate(activity) { text ->
            tab.invokeFlutter("onSearchSelectedText", mapOf("text" to text))
        }
        s.promptDelegate = BrowserPromptDelegate(activity)
        s.permissionDelegate = BrowserPermissionDelegate(activity, tab.isPrivateMode) { host, key ->
            tab.invokeFlutter("onSitePermissionGranted", mapOf("host" to host, "permission" to key))
        }
    }

    fun attachSessionDelegates(tab: GeckoTabSession, appContext: Context) {
        val s = tab.session
        s.mediaSessionDelegate = BrowserMediaCoordinator.createDelegate(appContext, s, tab.isPrivateMode)
        s.printDelegate = object : GeckoSession.PrintDelegate {
            override fun onPrintWithStatus(pdfStream: java.io.InputStream): GeckoResult<Boolean> {
                val activity = tab.currentActivity() ?: return GeckoResult.fromValue(false)
                val out = GeckoResult<Boolean>()
                CoroutineScope(Dispatchers.Main).launch {
                    val ok = BrowserPageActionHelper.printPdfStream(activity, pdfStream, tab.currentTitle)
                    out.complete(ok)
                }
                return out
            }
        }
        s.scrollDelegate = object : GeckoSession.ScrollDelegate {
            override fun onScrollChanged(session: GeckoSession, scrollX: Int, scrollY: Int) {
                val prev = tab.pageScrollY
                tab.pageScrollY = scrollY.coerceAtLeast(0)
                if (prev > 8 && tab.pageScrollY == 0) {
                    tab.hostViewRef?.get()?.onSessionScrolledToTop(tab)
                }
            }
        }
        s.compositorScrollDelegate = object : GeckoSession.CompositorScrollDelegate {
            override fun onScrollChanged(session: GeckoSession, update: GeckoSession.ScrollPositionUpdate) {
                val prevY = tab.lastCompositorScrollY
                val y = update.scrollY
                tab.lastCompositorScrollY = y
                if (update.source == GeckoSession.ScrollPositionUpdate.SOURCE_USER_INTERACTION &&
                    prevY > 8f && y <= 2f
                ) {
                    tab.hostViewRef?.get()?.onSessionScrolledToTop(tab)
                }
            }
        }
        s.navigationDelegate = buildNavigationDelegate(tab)
        s.progressDelegate = buildProgressDelegate(tab)
        s.contentDelegate = buildContentDelegate(tab, appContext)
    }

    private fun buildNavigationDelegate(tab: GeckoTabSession) = object : GeckoSession.NavigationDelegate {
        override fun onLocationChange(
            s: GeckoSession,
            url: String?,
            perms: MutableList<GeckoSession.PermissionDelegate.ContentPermission>,
            hasUserGesture: Boolean
        ) {
            val location = url ?: ""
            if (!isDisplayableLocation(location, tab.requestedUrl)) return
            tab.onLocationCommitted(location)
            tab.invokeFlutter("onLocationChange", mapOf("url" to location))
        }

        override fun onCanGoBack(s: GeckoSession, canGoBack: Boolean) {
            tab.invokeFlutter("onCanGoBack", mapOf("canGoBack" to canGoBack))
        }

        override fun onCanGoForward(s: GeckoSession, canGoForward: Boolean) {
            tab.invokeFlutter("onCanGoForward", mapOf("canGoForward" to canGoForward))
        }

        override fun onLoadRequest(
            s: GeckoSession,
            request: GeckoSession.NavigationDelegate.LoadRequest
        ): GeckoResult<AllowOrDeny>? {
            val uri = request.uri
            val lower = uri.lowercase()
            if (lower.startsWith("blob:") || lower.startsWith("data:")) {
                return GeckoResult.fromValue(AllowOrDeny.ALLOW)
            }
            if (lower.startsWith("magnet:") || isDownloadable(lower)) {
                tab.invokeFlutter("onDownloadPrompt", mapOf("url" to uri))
                return GeckoResult.fromValue(AllowOrDeny.DENY)
            }
            val originUrl = request.triggerUri?.takeIf { it.isNotBlank() } ?: tab.currentPageUrl
            if (ExternalAppLinkHandler.handleExternalUrl(
                    tab.currentActivity(),
                    uri,
                    currentPageUrl = originUrl,
                    onPromptUi = { payload, onDecision -> tab.requestAppLinkPrompt(payload, onDecision) }
                ) { fallback ->
                    tab.loadFallbackUri(fallback)
                }
            ) {
                return GeckoResult.fromValue(AllowOrDeny.DENY)
            }
            if (isMediaStream(lower) && !isSearchOrUiMedia(uri, tab.currentPageUrl)) {
                tab.invokeFlutter(
                    "onMediaDetected",
                    mapOf("url" to uri, "title" to tab.currentTitle.ifEmpty { "Media Stream" }, "type" to getMediaType(lower))
                )
            }
            return GeckoResult.fromValue(AllowOrDeny.ALLOW)
        }

        override fun onNewSession(s: GeckoSession, uri: String): GeckoResult<GeckoSession>? {
            val lower = uri.lowercase()
            if (lower.startsWith("magnet:") || isDownloadable(lower)) {
                tab.invokeFlutter("onDownloadPrompt", mapOf("url" to uri))
                return null
            }
            if (ExternalAppLinkHandler.handleExternalUrl(
                    tab.currentActivity(),
                    uri,
                    currentPageUrl = tab.currentPageUrl,
                    onPromptUi = { payload, onDecision -> tab.requestAppLinkPrompt(payload, onDecision) }
                ) { fallback ->
                    tab.loadFallbackUri(fallback)
                }
            ) {
                return null
            }
            if (isMediaStream(lower) && !isSearchOrUiMedia(uri, tab.currentPageUrl)) {
                tab.invokeFlutter(
                    "onMediaDetected",
                    mapOf("url" to uri, "title" to tab.currentTitle.ifEmpty { "Media Stream" }, "type" to getMediaType(lower))
                )
            }
            val newTabId = GeckoSessionManager.generateNativeTabId()
            // GeckoView requires onNewSession to return an unopened GeckoSession;
            // it opens the session itself so window.opener stays intact.
            val child = GeckoSessionManager.ensureSession(
                tabId = newTabId,
                isPrivate = tab.isPrivateMode,
                isDesktopMode = tab.isDesktopMode,
                fontSizeFactor = 1.0f,
                initialUrl = null,
                openImmediately = false,
                persistKey = if (tab.isPrivateMode) null else newTabId,
            ) ?: return null
            if (isDisplayableLocation(uri, uri)) {
                child.onNavigationStarted(uri)
            }
            GeckoSessionManager.invokeFlutter(
                "onNewTabRequested",
                mapOf(
                    "tabId" to newTabId,
                    "parentTabId" to tab.tabId,
                    "parentIsPrivate" to tab.isPrivateMode,
                    "url" to uri,
                    "isPrivate" to tab.isPrivateMode,
                    "isDesktopMode" to tab.isDesktopMode,
                )
            )
            return GeckoResult.fromValue(child.session)
        }

        override fun onLoadError(s: GeckoSession, uri: String?, error: WebRequestError): GeckoResult<String>? {
            tab.onNavigationError()
            tab.invokeFlutter(
                "onWebResourceError",
                mapOf(
                    "uri" to (uri ?: ""),
                    "code" to error.code,
                    "errorKey" to mapErrorKey(error.code),
                    "categoryName" to mapCategoryName(error.category)
                )
            )
            return null
        }
    }

    private fun buildProgressDelegate(tab: GeckoTabSession) = object : GeckoSession.ProgressDelegate {
        override fun onPageStart(s: GeckoSession, url: String) {
            if (!isDisplayableLocation(url, tab.requestedUrl)) return
            tab.onNavigationStarted(url)
            tab.hostViewRef?.get()?.onSessionPageStart(tab)
            tab.invokeFlutter("onPageStart", mapOf("url" to url))
        }

        override fun onPageStop(s: GeckoSession, success: Boolean) {
            tab.onNavigationStopped(success)
            tab.hostViewRef?.get()?.onSessionPageStop(tab)
            tab.restoreInsecureSetting()
            tab.invokeFlutter("onPageStop", mapOf("success" to success))
        }

        override fun onProgressChange(s: GeckoSession, progress: Int) {
            tab.invokeFlutter("onProgressChange", mapOf("progress" to progress))
        }

        override fun onSessionStateChange(s: GeckoSession, sessionState: GeckoSession.SessionState) {
            tab.savedSessionState = sessionState
            tab.schedulePersistSessionState(sessionState)
        }
    }

    private fun buildContentDelegate(tab: GeckoTabSession, appContext: Context) = object : GeckoSession.ContentDelegate {
        override fun onTitleChange(s: GeckoSession, title: String?) {
            tab.currentTitle = title ?: ""
            BrowserMediaCoordinator.onTabTitleChanged(s, tab.currentTitle)
            tab.invokeFlutter("onTitleChange", mapOf("title" to tab.currentTitle))
        }

        override fun onCloseRequest(s: GeckoSession) {
            GeckoSessionManager.invokeFlutter(
                "onCloseTabRequested",
                mapOf("tabId" to tab.tabId)
            )
        }

        override fun onFullScreen(s: GeckoSession, fullScreen: Boolean) {
            tab.isContentFullScreen = fullScreen
            BrowserMediaCoordinator.setFullscreen(s, fullScreen)
            tab.hostViewRef?.get()?.onSessionFullScreenChanged(tab, fullScreen)
            tab.invokeFlutter("onFullScreen", mapOf("fullScreen" to fullScreen))
        }

        override fun onKill(s: GeckoSession) {
            tab.needsSessionRecovery = true
            if (tab.isTabAttached) tab.hostViewRef?.get()?.onSessionNeedsRecovery(tab)
        }

        override fun onCrash(s: GeckoSession) {
            tab.needsSessionRecovery = true
            if (tab.isTabAttached) tab.hostViewRef?.get()?.onSessionNeedsRecovery(tab)
        }

        override fun onPaintStatusReset(s: GeckoSession) {
            android.util.Log.w("NavPerf", "Paint status reset (tab=${tab.tabId})")
        }

        override fun onContextMenu(
            s: GeckoSession,
            screenX: Int,
            screenY: Int,
            element: GeckoSession.ContentDelegate.ContextElement
        ) {
            val hasLink = !element.linkUri.isNullOrEmpty()
            val hasSrc = !element.srcUri.isNullOrEmpty()
            if (!hasLink && !hasSrc) return
            val mediaType = when (element.type) {
                GeckoSession.ContentDelegate.ContextElement.TYPE_IMAGE -> "image"
                GeckoSession.ContentDelegate.ContextElement.TYPE_VIDEO -> "video"
                GeckoSession.ContentDelegate.ContextElement.TYPE_AUDIO -> "audio"
                else -> "none"
            }
            tab.hostViewRef?.get()?.performLongPressHaptic()
            tab.invokeFlutter(
                "onContextMenu",
                mapOf(
                    "baseUri" to (element.baseUri ?: ""),
                    "linkUri" to (element.linkUri ?: ""),
                    "srcUri" to (element.srcUri ?: ""),
                    "title" to (element.title ?: ""),
                    "altText" to (element.altText ?: ""),
                    "textContent" to (element.linkText ?: ""),
                    "type" to mediaType
                )
            )
        }

        override fun onExternalResponse(s: GeckoSession, response: WebResponse) {
            val url = response.uri
            val direct = response.body != null && WebResponseDownloader.shouldStreamDirectly(url)
            if (direct) {
                WebResponseDownloader.streamToDownloads(appContext, response)
                return
            }
            var contentType = ""
            var contentDisposition = ""
            for ((k, v) in response.headers) {
                if (k.equals("content-type", ignoreCase = true)) contentType = v.lowercase()
                else if (k.equals("content-disposition", ignoreCase = true)) contentDisposition = v.lowercase()
            }
            try { response.body?.close() } catch (_: Exception) {}
            val lower = url.lowercase()
            val isAttachment = contentDisposition.contains("attachment")
            val isInlineMedia = isMediaStream(lower) || contentType.startsWith("audio/") || contentType.startsWith("video/")
            if (isAttachment) {
                tab.invokeFlutter("onDownloadPrompt", mapOf("url" to url))
            } else if (isInlineMedia) {
                if (!isSearchOrUiMedia(url, tab.currentPageUrl)) {
                    val type = if (contentType.startsWith("audio/")) "audio" else getMediaType(lower)
                    tab.invokeFlutter(
                        "onMediaDetected",
                        mapOf("url" to url, "title" to tab.currentTitle.ifEmpty { "Media Stream" }, "type" to type)
                    )
                }
            } else {
                tab.invokeFlutter("onDownloadPrompt", mapOf("url" to url))
            }
        }
    }

    private fun mapErrorKey(code: Int): String = when (code) {
        WebRequestError.ERROR_OFFLINE -> "OFFLINE"
        WebRequestError.ERROR_UNKNOWN_HOST -> "UNKNOWN_HOST"
        WebRequestError.ERROR_NET_TIMEOUT -> "NET_TIMEOUT"
        WebRequestError.ERROR_CONNECTION_REFUSED -> "CONNECTION_REFUSED"
        WebRequestError.ERROR_NET_RESET -> "NET_RESET"
        WebRequestError.ERROR_NET_INTERRUPT -> "NET_INTERRUPT"
        WebRequestError.ERROR_MALFORMED_URI -> "MALFORMED_URI"
        WebRequestError.ERROR_UNKNOWN_PROTOCOL -> "UNSUPPORTED_PROTOCOL"
        WebRequestError.ERROR_HTTPS_ONLY -> "HTTPS_ONLY"
        WebRequestError.ERROR_BAD_HSTS_CERT -> "BAD_HSTS_CERT"
        WebRequestError.ERROR_SECURITY_SSL -> "SECURITY_SSL"
        WebRequestError.ERROR_SECURITY_BAD_CERT -> "SECURITY_BAD_CERT"
        WebRequestError.ERROR_REDIRECT_LOOP -> "REDIRECT_LOOP"
        WebRequestError.ERROR_UNKNOWN_PROXY_HOST -> "UNKNOWN_PROXY_HOST"
        WebRequestError.ERROR_PROXY_CONNECTION_REFUSED -> "PROXY_CONNECTION_REFUSED"
        WebRequestError.ERROR_CONTENT_CRASHED -> "CONTENT_CRASHED"
        WebRequestError.ERROR_SAFEBROWSING_MALWARE_URI,
        WebRequestError.ERROR_SAFEBROWSING_PHISHING_URI,
        WebRequestError.ERROR_SAFEBROWSING_UNWANTED_URI,
        WebRequestError.ERROR_SAFEBROWSING_HARMFUL_URI -> "SAFEBROWSING"
        else -> "UNKNOWN"
    }

    private fun mapCategoryName(category: Int): String = when (category) {
        WebRequestError.ERROR_CATEGORY_SECURITY -> "SECURITY"
        WebRequestError.ERROR_CATEGORY_NETWORK -> "NETWORK"
        WebRequestError.ERROR_CATEGORY_CONTENT -> "CONTENT"
        WebRequestError.ERROR_CATEGORY_URI -> "URI"
        WebRequestError.ERROR_CATEGORY_PROXY -> "PROXY"
        WebRequestError.ERROR_CATEGORY_SAFEBROWSING -> "SAFEBROWSING"
        else -> "UNKNOWN"
    }
}
