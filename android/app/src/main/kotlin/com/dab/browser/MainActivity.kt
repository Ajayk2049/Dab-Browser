package com.dab.browser

import android.Manifest
import android.util.Log
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.*
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.graphics.Color
import android.net.Uri
import android.os.*
import android.provider.Settings
import android.speech.RecognizerIntent
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.view.autofill.AutofillManager
import androidx.core.app.ActivityCompat
import androidx.core.app.NotificationCompat
import androidx.core.content.ContextCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.*
import kotlinx.coroutines.*
import org.mozilla.geckoview.StorageController
import java.io.File
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicInteger

class MainActivity : FlutterActivity() {
    companion object {
        const val EXTRA_RESOLVED_EXTERNAL_URL = "com.dab.browser.EXTRA_RESOLVED_EXTERNAL_URL"
        const val ACTION_CLOSE_PRIVATE_TABS = "com.dab.browser.CLOSE_PRIVATE_TABS"
        const val ACTION_NEW_TAB = "com.dab.browser.ACTION_NEW_TAB"
        const val ACTION_NEW_PRIVATE_TAB = "com.dab.browser.ACTION_NEW_PRIVATE_TAB"
        const val PRIVATE_NOTIFICATION_ID_PUBLIC = 9002
        private const val PRIVATE_NOTIFICATION_ID = PRIVATE_NOTIFICATION_ID_PUBLIC
        private val nextRequestCode = AtomicInteger(4000)
        private val pendingActivityResults = ConcurrentHashMap<Int, (Int, Intent?) -> Unit>()
        private val pendingPermissionRequests = ConcurrentHashMap<Int, (Boolean) -> Unit>()

        @Volatile
        private var privateTabsChannel: MethodChannel? = null

        @Volatile
        private var activeActivity: MainActivity? = null

        /**
         * Handles the notification's close action without bringing the activity
         * to the foreground. Only the already-running Flutter engine is told to
         * drop its private tabs; if the engine is gone, the notification is
         * simply cancelled.
         */
        fun closePrivateTabsFromNotification(context: Context) {
            val nm = context.getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager
            nm?.cancel(PRIVATE_NOTIFICATION_ID)
            Handler(Looper.getMainLooper()).post {
                // Flutter cannot render while the activity is stopped, so its
                // last frame (and any live GeckoView surface) must be hidden
                // immediately. Otherwise the private page is briefly visible
                // again while the app resumes and rebuilds its tabs.
                GeckoSessionManager.hideAllPrivateSessions()
                val activity = activeActivity
                if (activity != null && !activity.isActivityResumed &&
                    !activity.isFinishing && !activity.isDestroyed
                ) {
                    activity.showPrivateCloseMask()
                }
                val channel = privateTabsChannel
                if (channel != null) {
                    activity?.privateTabsCloseInFlight = true
                    try {
                        channel.invokeMethod("closeAllPrivateTabs", null, object : MethodChannel.Result {
                            override fun success(result: Any?) {
                                (activeActivity ?: activity)?.onPrivateTabsCloseCompleted()
                            }

                            override fun error(errorCode: String, errorMessage: String?, errorDetails: Any?) {
                                (activeActivity ?: activity)?.onPrivateTabsCloseCompleted()
                            }

                            override fun notImplemented() {
                                (activeActivity ?: activity)?.onPrivateTabsCloseCompleted()
                            }
                        })
                    } catch (_: Exception) {
                        (activeActivity ?: activity)?.onPrivateTabsCloseCompleted()
                    }
                }
            }
        }

        fun shortcutActionForIntent(intent: Intent?): String? = when (intent?.action) {
            ACTION_NEW_TAB -> "new_tab"
            ACTION_NEW_PRIVATE_TAB -> "new_private_tab"
            else -> null
        }

        fun extractIncomingIntentUrl(context: Context, intent: Intent?): String? {
            if (intent?.action == Intent.ACTION_SEND && intent.type?.startsWith("text/") == true) {
                val shared = intent.getStringExtra(Intent.EXTRA_TEXT)?.trim() ?: return null
                val urlMatch = Regex("""https?://[^\s<>'"]+""", RegexOption.IGNORE_CASE).find(shared)
                if (urlMatch != null) return urlMatch.value.trimEnd('.', ',', ')', ']', ';')
                return null
            }
            if (intent?.action != Intent.ACTION_VIEW) return null
            val preResolved = intent.getStringExtra(EXTRA_RESOLVED_EXTERNAL_URL)?.trim()
            if (!preResolved.isNullOrEmpty()) return preResolved
            val uri = intent.data ?: return null
            val url = intent.dataString?.trim() ?: uri.toString().trim()
            if (url.startsWith("http://", true) ||
                url.startsWith("https://", true) ||
                url.startsWith("magnet:", true)
            ) {
                return url
            }
            val scheme = uri.scheme?.lowercase()
            if (scheme == "file") {
                val path = uri.path ?: return null
                return if (path.lowercase().endsWith(".torrent")) path else null
            }
            if (scheme == "content") {
                return TorrentMetadataHelper.extractContentTorrentIfApplicable(context, uri, intent.type)
            }
            return null
        }

        fun launchActivityForResult(
            activity: android.app.Activity,
            intent: Intent,
            onResult: (Int, Intent?) -> Unit
        ): Boolean {
            return try {
                val code = nextRequestCode.getAndIncrement()
                pendingActivityResults[code] = onResult
                activity.startActivityForResult(intent, code)
                true
            } catch (_: Exception) {
                false
            }
        }

        fun requestRuntimePermissions(
            activity: android.app.Activity,
            permissions: Array<out String>,
            onResult: (Boolean) -> Unit
        ) {
            val missing = permissions.filter {
                ContextCompat.checkSelfPermission(activity, it) != PackageManager.PERMISSION_GRANTED
            }.toTypedArray()
            if (missing.isEmpty()) {
                onResult(true)
                return
            }
            val code = nextRequestCode.getAndIncrement()
            pendingPermissionRequests[code] = onResult
            ActivityCompat.requestPermissions(activity, missing, code)
        }
    }
    private val methodChannelName = "com.dab/downloader"
    private val eventChannelName = "com.dab/downloads/updates"
    private var downloadService: DownloadService? = null
    private var isBound = false
    private var eventSink: EventChannel.EventSink? = null
    private var downloaderChannel: MethodChannel? = null
    private var extensionManager: ExtensionManager? = null
    private var pendingExternalUrl: String? = null
    private var pendingShortcutAction: String? = null
    @Volatile private var isActivityResumed = false
    @Volatile private var privateSessionActive = false
    @Volatile private var flutterUiDisplayed = false
    @Volatile private var dartUiFrameReady = false
    @Volatile private var privateTabsCloseInFlight = false
    private var privateCloseMask: View? = null
    private val maskHandler = Handler(Looper.getMainLooper())
    private var pendingMaskDismissRunnable: Runnable? = null
    private val maskSafetyDismissRunnable = Runnable {
        if (isActivityResumed && !privateTabsCloseInFlight) {
            dismissPrivateCloseMask()
        }
    }

    private val connection = object : ServiceConnection {
        override fun onServiceConnected(name: ComponentName?, service: IBinder?) {
            downloadService = (service as DownloadService.LocalBinder).getService()
            isBound = true
        }
        override fun onServiceDisconnected(name: ComponentName?) {
            downloadService = null; isBound = false
        }
    }

    private fun ensureDownloadServiceBound() {
        if (!isBound) {
            val intent = Intent(this, DownloadService::class.java)
            startService(intent); bindService(intent, connection, Context.BIND_AUTO_CREATE)
        }
    }

    override fun attachBaseContext(newBase: Context) {
        super.attachBaseContext(AppThemeSurfaces.wrapBaseContext(newBase))
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        activeActivity = this
        GeckoSessionManager.setActivity(this)
        if (savedInstanceState == null && (intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) == 0) {
            shortcutActionForIntent(intent)?.let { action ->
                pendingShortcutAction = action
                intent.action = null
            }
        }
        extractIncomingIntentUrl(applicationContext, intent)?.let { pendingExternalUrl = it }
        val appCtx = applicationContext
        CoroutineScope(Dispatchers.IO).launch {
            AppUpdateInstaller.cleanupInstalledOrOlderApks(appCtx)
        }
    }

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        GeckoSessionManager.init(applicationContext, flutterEngine.dartExecutor.binaryMessenger)
        GeckoSessionManager.setActivity(this)
        flutterEngine.platformViewsController.registry.registerViewFactory("com.dab/geckoview", GeckoViewFactory(flutterEngine.dartExecutor.binaryMessenger))
        extensionManager = ExtensionManager(this, flutterEngine.dartExecutor.binaryMessenger)

        downloaderChannel = MethodChannel(flutterEngine.dartExecutor.binaryMessenger, methodChannelName)
        privateTabsChannel = downloaderChannel
        downloaderChannel?.setMethodCallHandler { call, result ->
            when (call.method) {
                "setAppThemeMode" -> {
                    AppThemeSurfaces.applyMode(
                        applicationContext,
                        call.argument<String>("mode") ?: "system",
                    )
                    result.success(true)
                }
                "warmupGecko" -> {
                    ensureDownloadServiceBound()
                    CoroutineScope(Dispatchers.Default).launch {
                        try {
                            GeckoRuntimeProvider.get(applicationContext)
                            runOnUiThread { extensionManager?.ensureInitialized() }
                        } catch (_: Exception) {}
                    }
                    result.success(true)
                }
                "startDownload" -> {
                    if (!hasNotificationPermission()) {
                        ActivityCompat.requestPermissions(this, arrayOf(Manifest.permission.POST_NOTIFICATIONS), 101)
                    }
                    ensureDownloadServiceBound()
                    val id = call.argument<String>("taskId") ?: ""
                    val url = call.argument<String>("url") ?: ""
                    val dest = call.argument<String>("destinationPath") ?: ""
                    val segs = call.argument<Int>("segmentsCount") ?: 8
                    val startNow = call.argument<Boolean>("startNow") ?: true
                    val ref = call.argument<String>("referer")
                    val audioUrl = call.argument<String>("audioUrl")
                    val audioBytes = (call.argument<Number>("audioBytes"))?.toLong() ?: 0L
                    val totalBytes = (call.argument<Number>("totalBytes"))?.toLong() ?: -1L
                    val rawHeaders = call.argument<Any?>("requestHeaders")
                    val reqHeadersJson = when (rawHeaders) {
                        is String -> rawHeaders.takeIf { it.isNotBlank() }
                        is Map<*, *> -> org.json.JSONObject(rawHeaders.filterKeys { it != null }.mapKeys { it.key.toString() }.mapValues { it.value?.toString() ?: "" }).toString()
                        else -> null
                    }
                    val rawSelected = call.argument<List<*>>("selectedFileIndices")
                    val selectedFilesStr = rawSelected?.mapNotNull { (it as? Number)?.toInt() }?.joinToString(",")
                    if (id.isNotEmpty() && url.isNotEmpty() && dest.isNotEmpty()) {
                        val bound = downloadService
                        if (bound != null) {
                            bound.startDownload(id, url, dest, segs, startNow, ref, totalBytes, audioUrl, audioBytes, reqHeadersJson, selectedFilesStr)
                            result.success(true)
                        } else {
                            CoroutineScope(Dispatchers.Main).launch {
                                for (i in 0 until 30) {
                                    if (downloadService != null) break
                                    delay(100)
                                }
                                val service = downloadService
                                if (service == null) {
                                    result.success(false)
                                } else {
                                    service.startDownload(id, url, dest, segs, startNow, ref, totalBytes, audioUrl, audioBytes, reqHeadersJson, selectedFilesStr)
                                    result.success(true)
                                }
                            }
                        }
                    } else result.error("INVALID_ARGS", "Missing args", null)
                }
                "getPublicDownloadDirectory" -> {
                    val publicDir = Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS)
                    val dabFolder = File(publicDir, "Dab Browser")
                    if (!dabFolder.exists()) dabFolder.mkdirs()
                    for (sub in listOf("Videos", "Audio", "Documents", "Images", "Torrents", "Others")) {
                        val subDir = File(dabFolder, sub)
                        if (!subDir.exists()) subDir.mkdirs()
                    }
                    result.success(dabFolder.absolutePath)
                }
                "requestStoragePermission" -> {
                    if (Build.VERSION.SDK_INT <= Build.VERSION_CODES.S_V2) {
                        val hasRead = ContextCompat.checkSelfPermission(this, Manifest.permission.READ_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED
                        val hasWrite = ContextCompat.checkSelfPermission(this, Manifest.permission.WRITE_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED
                        if (!hasRead || !hasWrite) {
                            ActivityCompat.requestPermissions(this, arrayOf(Manifest.permission.READ_EXTERNAL_STORAGE, Manifest.permission.WRITE_EXTERNAL_STORAGE), 102)
                        }
                    }
                    result.success(true)
                }
                "probeUrl" -> {
                    val url = call.argument<String>("url") ?: ""
                    val ref = call.argument<String>("referer")
                    val rawHeaders = call.argument<Map<*, *>>("headers")
                    val extraHeaders = rawHeaders?.mapNotNull { (k, v) -> if (k is String && v != null) k to v.toString() else null }?.toMap() ?: emptyMap()
                    if (url.isNotEmpty()) {
                        CoroutineScope(Dispatchers.IO).launch {
                            val probe = DownloadHttpHelper.probeUrl(url, ref, extraHeaders)
                            runOnUiThread { result.success(probe.toMap()) }
                        }
                    } else result.error("INVALID_ARGS", "Missing url", null)
                }
                "inspectPlaylist" -> {
                    val url = call.argument<String>("url") ?: ""
                    val ref = call.argument<String>("referer")
                    val rawHeaders = call.argument<Map<*, *>>("headers")
                    val extraHeaders = rawHeaders?.mapNotNull { (k, v) -> if (k is String && v != null) k to v.toString() else null }?.toMap() ?: emptyMap()
                    if (url.isNotEmpty()) {
                        CoroutineScope(Dispatchers.IO).launch {
                            try {
                                val list = PlaylistDownloadHelper.inspectVariants(url, ref, extraHeaders)
                                runOnUiThread { result.success(list) }
                            } catch (e: Exception) {
                                runOnUiThread { result.success(emptyList<Map<String, Any?>>()) }
                            }
                        }
                    } else result.success(emptyList<Map<String, Any?>>())
                }
                "inspectTorrent" -> {
                    val url = call.argument<String>("url") ?: ""
                    val ref = call.argument<String>("referer")
                    val rawHeaders = call.argument<Map<*, *>>("headers")
                    val extraHeaders = rawHeaders?.mapNotNull { (k, v) -> if (k is String && v != null) k to v.toString() else null }?.toMap() ?: emptyMap()
                    if (url.isNotEmpty()) {
                        CoroutineScope(Dispatchers.IO).launch {
                            val meta = TorrentMetadataHelper.inspect(applicationContext, url, ref, extraHeaders)
                            runOnUiThread { result.success(meta) }
                        }
                    } else result.success(null)
                }
                "getTorrentFileProgress" -> {
                    val taskId = call.argument<String>("taskId") ?: ""
                    val service = downloadService
                    if (service == null) {
                        result.success(emptyList<Map<String, Any>>())
                    } else {
                        CoroutineScope(Dispatchers.IO).launch {
                            val list = service.getTorrentFileProgress(taskId)
                            runOnUiThread { result.success(list) }
                        }
                    }
                }
                "getDiskSpace" -> {
                    val path = call.argument<String>("path") ?: getExternalFilesDir(null)?.path ?: filesDir.path
                    try {
                        val stat = StatFs(path)
                        result.success(mapOf("available" to stat.availableBytes, "total" to stat.totalBytes))
                    } catch (_: Exception) { result.success(mapOf("available" to 0L, "total" to 0L)) }
                }
                "pauseDownload" -> { downloadService?.pauseDownload(call.argument<String>("taskId") ?: ""); result.success(true) }
                "resumeDownload" -> { downloadService?.resumeDownload(call.argument<String>("taskId") ?: ""); result.success(true) }
                "cancelDownload" -> { downloadService?.cancelDownload(call.argument<String>("taskId") ?: ""); result.success(true) }
                "deleteDownload" -> { downloadService?.deleteDownload(call.argument<String>("taskId") ?: "", call.argument<Boolean>("deleteFile") ?: false); result.success(true) }
                "pauseAll" -> { downloadService?.pauseAll(); result.success(true) }
                "resumeAll" -> { downloadService?.resumeAll(); result.success(true) }
                "setMaxConcurrent" -> { downloadService?.setMaxConcurrent(call.argument<Int>("limit") ?: 3); result.success(true) }
                "setDnsConfig" -> {
                    val provider = call.argument<String>("provider") ?: "system"
                    val dohUrl = call.argument<String>("dohUrl") ?: ""
                    DownloadDns.configure(provider, dohUrl)
                    GeckoRuntimeProvider.updateDnsConfig(provider, dohUrl)
                    result.success(true)
                }
                "setSpeedLimit" -> {
                    downloadService?.setSpeedLimit(
                        call.argument<String?>("taskId"),
                        (call.argument<Number>("bytesPerSec") ?: 0L).toLong(),
                        call.argument<Boolean>("isUpload") ?: false
                    )
                    result.success(true)
                }
                "getGlobalSpeedLimits" -> {
                    result.success(mapOf(
                        "downloadBytesPerSec" to DownloadService.globalSpeedLimitBytesPerSec,
                        "uploadBytesPerSec" to DownloadService.globalUploadLimitBytesPerSec
                    ))
                }
                "muxMedia" -> {
                    val v = call.argument<String>("videoPath") ?: ""; val a = call.argument<String>("audioPath") ?: ""; val o = call.argument<String>("outputPath") ?: ""
                    CoroutineScope(Dispatchers.IO).launch { val res = MediaMuxerHelper.mux(File(v), File(a), File(o)); withContext(Dispatchers.Main) { result.success(res.success) } }
                }
                "updateDownloadNotification" -> {
                    val t = call.argument<String>("title") ?: "Downloading"; val tx = call.argument<String>("text") ?: ""
                    downloadService?.showCustomNotification(t, tx, call.argument<Int>("max") ?: 100, call.argument<Int>("progress") ?: 0)
                    result.success(true)
                }
                "startForegroundDownload" -> { ensureDownloadServiceBound(); downloadService?.showCustomNotification("Downloading", "Starting download...", 100, 0); result.success(true) }
                "stopForegroundDownload" -> { downloadService?.stopForegroundCustom(); result.success(true) }
                "updateAppUpdateNotification" -> {
                    ensureDownloadServiceBound()
                    val title = call.argument<String>("title") ?: "Updating Dab Browser"
                    val text = call.argument<String>("text") ?: ""
                    val max = call.argument<Int>("max") ?: 100
                    val progress = call.argument<Int>("progress") ?: 0
                    val ongoing = call.argument<Boolean>("ongoing") ?: true
                    val bound = downloadService
                    if (bound != null) {
                        bound.showUpdateNotification(title, text, max, progress, ongoing)
                        result.success(true)
                    } else {
                        CoroutineScope(Dispatchers.Main).launch {
                            for (i in 0 until 20) {
                                if (downloadService != null) break
                                delay(50)
                            }
                            downloadService?.showUpdateNotification(title, text, max, progress, ongoing)
                            result.success(downloadService != null)
                        }
                    }
                }
                "clearAppUpdateNotification" -> {
                    downloadService?.clearUpdateNotification()
                    result.success(true)
                }
                "updateTaskUrls" -> {
                    val id = call.argument<String>("taskId") ?: ""; val newUrl = call.argument<String>("newUrl") ?: ""; val newAudio = call.argument<String>("newAudioUrl")
                    val ds = downloadService
                    if (id.isEmpty() || newUrl.isEmpty()) result.error("INVALID_ARGS", "Missing args", null)
                    else if (ds == null) { Log.e("DLREFRESH", "updateTaskUrls: downloadService null"); result.error("SERVICE_UNAVAILABLE", "DownloadService not bound", null) }
                    else {
                        CoroutineScope(Dispatchers.IO).launch {
                            val ok = ds.updateTaskUrls(id, newUrl, newAudio)
                            Log.d("DLREFRESH", "MainActivity updateTaskUrls id=$id res=$ok")
                            withContext(Dispatchers.Main) { result.success(ok) }
                        }
                    }
                }
                "deleteFileIfExists" -> {
                    val path = call.argument<String>("path") ?: ""
                    result.success(
                        if (path.isEmpty()) true
                        else runCatching {
                            val f = java.io.File(path)
                            !f.exists() || f.deleteRecursively()
                        }.getOrDefault(false)
                    )
                }
                "mintPoToken" -> {
                    val identifier = call.argument<String>("identifier") ?: ""
                    if (identifier.isEmpty()) {
                        result.success(null)
                    } else {
                        CoroutineScope(Dispatchers.IO).launch {
                            val pot = PoTokenProvider.mint(applicationContext, identifier)
                            withContext(Dispatchers.Main) { result.success(pot) }
                        }
                    }
                }
                "solveNChallenge" -> {
                    val modules = call.argument<String>("modules") ?: ""
                    val jsCall = call.argument<String>("call") ?: ""
                    if (modules.isBlank() || jsCall.isBlank()) {
                        result.success(null)
                    } else {
                        CoroutineScope(Dispatchers.IO).launch {
                            val solved = NChallengeSolver.solve(applicationContext, modules, jsCall)
                            withContext(Dispatchers.Main) { result.success(solved) }
                        }
                    }
                }
                "failDownload" -> {                    val id = call.argument<String>("taskId") ?: ""; val reason = call.argument<String>("reason") ?: "Download failed"
                    DownloadService.allTasks[id]?.let { it.status = DownloadStatus.FAILED; it.errorMessage = reason; downloadService?.db?.upsertTask(it); DownloadService.dispatchProgress(it, isStateChange = true) }
                    result.success(true)
                }
                "getTasks" -> result.success(DownloadService.allTasks.values.map { it.toMap() })
                "getTaskStatus" -> {
                    val id = call.argument<String>("taskId") ?: ""
                    result.success(DownloadService.allTasks[id]?.status?.name?.lowercase())
                }
                "getQueueState" -> {
                    result.success(
                        mapOf(
                            "activeCount" to DownloadService.activeDownloadCount(),
                            "maxConcurrent" to DownloadService.maxConcurrentDownloads,
                            "queuedCount" to DownloadService.taskQueue.size,
                        )
                    )
                }
                "shareUrl" -> {
                    val url = call.argument<String>("url") ?: ""
                    if (url.isNotEmpty()) {
                        val send = Intent(Intent.ACTION_SEND).apply { type = "text/plain"; putExtra(Intent.EXTRA_TEXT, url) }
                        startActivity(Intent.createChooser(send, "Share via").addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)); result.success(true)
                    } else result.error("INVALID_URL", "URL is empty", null)
                }
                "listDownloadedFiles" -> {
                    val path = call.argument<String>("path") ?: ""
                    CoroutineScope(Dispatchers.IO).launch {
                        val files = DownloadShareHelper.listDownloadFiles(path)
                        runOnUiThread { result.success(files) }
                    }
                }
                "openDownloadedFile" -> {
                    val path = call.argument<String>("path") ?: ""
                    result.success(DownloadShareHelper.openFile(this, path))
                }
                "shareFiles" -> {
                    val paths = call.argument<List<*>>("paths")?.mapNotNull { it as? String } ?: emptyList()
                    val title = call.argument<String>("title")
                    result.success(DownloadShareHelper.shareFiles(this, paths, title))
                }
                "getCacheSize" -> {
                    val cSize = getFolderSize(cacheDir) + getFolderSize(externalCacheDir)
                    result.success(cSize)
                }
                "clearBrowsingData" -> {
                    val cookies = call.argument<Boolean>("clearCookies") ?: false
                    val cache = call.argument<Boolean>("clearCache") ?: false
                    var flags = 0L
                    if (cookies) flags = flags or StorageController.ClearFlags.COOKIES or StorageController.ClearFlags.DOM_STORAGES
                    if (cache) flags = flags or StorageController.ClearFlags.NETWORK_CACHE or StorageController.ClearFlags.IMAGE_CACHE
                    if (flags != 0L) {
                        try { GeckoRuntimeProvider.get(this).storageController.clearData(flags) } catch (_: Exception) {}
                    }
                    if (cache) {
                        try {
                            cacheDir.deleteRecursively(); cacheDir.mkdirs()
                            externalCacheDir?.deleteRecursively(); externalCacheDir?.mkdirs()
                        } catch (_: Exception) {}
                    }
                    result.success(true)
                }
                "updatePrivateNotification" -> {
                    updatePrivateNotification(call.argument<Int>("count") ?: 0)
                    result.success(true)
                }
                "setPrivateSessionActive" -> {
                    privateSessionActive = when (val args = call.arguments) {
                        is Map<*, *> -> args["active"] as? Boolean ?: false
                        is Boolean -> args
                        else -> false
                    }
                    updatePrivateWindowSecurity()
                    result.success(true)
                }
                "browserUiFrameReady" -> {
                    // Ignore frame-ready signals emitted while the activity is
                    // paused/stopped so a background tab close cannot remove the
                    // privacy shield before the user reopens the app.
                    if (isActivityResumed) {
                        dartUiFrameReady = true
                        tryDismissPrivateCloseMask()
                    }
                    result.success(true)
                }
                "setImmersiveSystemUi" -> {
                    applyImmersiveSystemUi(call.argument<Boolean>("enabled") ?: false)
                    result.success(true)
                }
                "getAutofillStatus" -> {
                    result.success(getAutofillStatus())
                }
                "getAppVersionInfo" -> {
                    result.success(getAppVersionInfo())
                }
                "canInstallUpdates" -> {
                    result.success(AppUpdateInstaller.canRequestPackageInstalls(this))
                }
                "openInstallUnknownAppsSettings" -> {
                    result.success(AppUpdateInstaller.openUnknownAppSourcesSettings(this))
                }
                "installUpdateApk" -> {
                    val path = call.argument<String>("filePath") ?: ""
                    val expectedSha256 = call.argument<String?>("sha256")
                    val file = java.io.File(path)
                    if (!file.exists() || file.length() <= 0L) {
                        result.success("FILE_NOT_FOUND")
                    } else if (!AppUpdateInstaller.canRequestPackageInstalls(this)) {
                        result.success("NEEDS_PERMISSION")
                    } else {
                        CoroutineScope(Dispatchers.IO).launch {
                            val ok = AppUpdateInstaller.verifySha256(file, expectedSha256)
                            withContext(Dispatchers.Main) {
                                if (!ok) {
                                    runCatching { file.delete() }
                                    result.success("SHA256_MISMATCH")
                                } else {
                                    val apkPackage = packageManager
                                        .getPackageArchiveInfo(file.absolutePath, 0)
                                        ?.packageName
                                    if (apkPackage != null && apkPackage != packageName) {
                                        runCatching { file.delete() }
                                        result.success("PACKAGE_MISMATCH")
                                    } else {
                                        result.success(AppUpdateInstaller.launchInstaller(this@MainActivity, file))
                                    }
                                }
                            }
                        }
                    }
                }
                "openAutofillSettings" -> {
                    result.success(openAutofillSettings())
                }
                "syncSitePermissions" -> {
                    val map = call.arguments as? Map<*, *>
                    SitePermissionsStore.replaceAll(map)
                    result.success(true)
                }
                "syncBrowserBehavior" -> {
                    BrowserBehaviorStore.updateFromMap(call.arguments as? Map<*, *>)
                    result.success(true)
                }
                "consumePendingExternalUrl" -> {
                    val url = pendingExternalUrl
                    pendingExternalUrl = null
                    result.success(url)
                }
                "consumePendingShortcutAction" -> {
                    val action = pendingShortcutAction
                    pendingShortcutAction = null
                    result.success(action)
                }
                "copyImageToClipboard" -> {
                    val url = call.argument<String>("url") ?: ""
                    CoroutineScope(Dispatchers.Main).launch {
                        val ok = BrowserPageActionHelper.copyImageToClipboard(this@MainActivity, url)
                        result.success(ok)
                    }
                }
                "addToHomeScreen" -> {
                    val url = call.argument<String>("url") ?: ""
                    val title = call.argument<String>("title") ?: ""
                    CoroutineScope(Dispatchers.Main).launch {
                        val status = BrowserPageActionHelper.addToHomeScreen(this@MainActivity, url, title)
                        result.success(status)
                    }
                }
                "getMediaPermissionsStatus" -> {
                    result.success(
                        mapOf(
                            "notifications" to hasNotificationPermission()
                        )
                    )
                }
                "requestNotificationPermission" -> {
                    if (hasNotificationPermission()) {
                        result.success(true)
                    } else if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
                        requestRuntimePermissions(this, arrayOf(Manifest.permission.POST_NOTIFICATIONS)) { granted ->
                            result.success(granted)
                        }
                    } else {
                        result.success(true)
                    }
                }
                "openNotificationSettings" -> {
                    result.success(openNotificationSettings())
                }
                "saveBackupFile" -> {
                    val fileName = call.argument<String>("fileName") ?: "dab-browser-backup.dabbackup"
                    val bytes = call.argument<ByteArray>("bytes")
                    if (bytes == null || bytes.isEmpty()) {
                        result.success(mapOf("status" to "error", "error" to "Empty backup payload"))
                    } else {
                        BackupFileHelper.createBackupDocument(this, fileName, bytes) { payload ->
                            runOnUiThread { result.success(payload) }
                        }
                    }
                }
                "openBackupFile" -> {
                    BackupFileHelper.openBackupDocument(this) { payload ->
                        runOnUiThread { result.success(payload) }
                    }
                }
                "shareBackupFile" -> {
                    val fileName = call.argument<String>("fileName") ?: "dab-browser-backup.dabbackup"
                    val bytes = call.argument<ByteArray>("bytes")
                    if (bytes == null || bytes.isEmpty()) {
                        result.success(false)
                    } else {
                        result.success(BackupFileHelper.shareBackupBytes(this, fileName, bytes))
                    }
                }
                "backupSha256" -> {
                    val bytes = call.argument<ByteArray>("bytes") ?: ByteArray(0)
                    result.success(BackupFileHelper.sha256Hex(bytes))
                }
                "backupEncrypt" -> {
                    val plaintext = call.argument<ByteArray>("plaintext")
                    val password = call.argument<String>("password")
                    val iterations = call.argument<Int>("iterations") ?: 120_000
                    if (plaintext == null || password.isNullOrEmpty()) {
                        result.error("INVALID_ARGS", "Missing plaintext or password", null)
                    } else {
                        CoroutineScope(Dispatchers.Default).launch {
                            val enc = BackupFileHelper.encryptAesGcm(plaintext, password, iterations)
                            withContext(Dispatchers.Main) { result.success(enc) }
                        }
                    }
                }
                "backupDecrypt" -> {
                    val ciphertext = call.argument<ByteArray>("ciphertext")
                    val password = call.argument<String>("password")
                    val salt = call.argument<String>("salt")
                    val iv = call.argument<String>("iv")
                    val iterations = call.argument<Int>("iterations") ?: 120_000
                    if (ciphertext == null || password.isNullOrEmpty() || salt.isNullOrEmpty() || iv.isNullOrEmpty()) {
                        result.success(mapOf("status" to "error", "error" to "INVALID_ARGS"))
                    } else {
                        CoroutineScope(Dispatchers.Default).launch {
                            val dec = BackupFileHelper.decryptAesGcm(ciphertext, password, salt, iv, iterations)
                            withContext(Dispatchers.Main) { result.success(dec) }
                        }
                    }
                }
                "exportDownloadHistory" -> {
                    CoroutineScope(Dispatchers.IO).launch {
                        val rows = BackupFileHelper.exportDownloadHistory(applicationContext)
                        withContext(Dispatchers.Main) { result.success(rows) }
                    }
                }
                "importDownloadHistory" -> {
                    val rawRows = call.argument<List<*>>("rows") ?: emptyList<Any?>()
                    val rows = rawRows.filterIsInstance<Map<*, *>>()
                    val replace = call.argument<Boolean>("replace") ?: false
                    CoroutineScope(Dispatchers.IO).launch {
                        val count = BackupFileHelper.importDownloadHistory(applicationContext, rows, replace)
                        withContext(Dispatchers.Main) { result.success(count) }
                    }
                }
                "exportExtensionPrefs" -> {
                    result.success(BackupFileHelper.exportExtensionPrefs(applicationContext))
                }
                "startVoiceSearch" -> {
                    val voiceIntent = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
                        putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
                        putExtra(RecognizerIntent.EXTRA_PROMPT, "Search Dab Browser")
                        putExtra(RecognizerIntent.EXTRA_MAX_RESULTS, 1)
                    }
                    var completed = false
                    val launched = launchActivityForResult(this, voiceIntent) { resultCode, data ->
                        if (completed) return@launchActivityForResult
                        completed = true
                        if (resultCode == RESULT_OK) {
                            val matches = data?.getStringArrayListExtra(RecognizerIntent.EXTRA_RESULTS)
                            val query = matches?.firstOrNull()?.trim()
                            result.success(query?.takeIf { it.isNotEmpty() })
                        } else {
                            result.success(null)
                        }
                    }
                    if (!launched) {
                        result.error("UNAVAILABLE", "Voice search is not available on this device", null)
                    }
                }
                "importExtensionPrefs" -> {
                    val prefs = call.argument<Map<*, *>>("prefs") ?: emptyMap<String, Any?>()
                    val replace = call.argument<Boolean>("replace") ?: false
                    BackupFileHelper.importExtensionPrefs(applicationContext, prefs, replace)
                    result.success(true)
                }
                else -> result.notImplemented()
            }
        }

        EventChannel(flutterEngine.dartExecutor.binaryMessenger, eventChannelName).setStreamHandler(
            object : EventChannel.StreamHandler {
                override fun onListen(arguments: Any?, events: EventChannel.EventSink?) {
                    eventSink = events
                    DownloadService.onProgressCallback = { task -> runOnUiThread { eventSink?.success(task.toMap()) } }
                }
                override fun onCancel(arguments: Any?) { eventSink = null; DownloadService.onProgressCallback = null }
            }
        )
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        val cb = pendingActivityResults.remove(requestCode)
        if (cb != null) {
            cb(resultCode, data)
            return
        }
        super.onActivityResult(requestCode, resultCode, data)
    }

    override fun onRequestPermissionsResult(
        requestCode: Int,
        permissions: Array<out String>,
        grantResults: IntArray
    ) {
        val cb = pendingPermissionRequests.remove(requestCode)
        if (cb != null) {
            val granted = grantResults.isNotEmpty() && grantResults.all { it == PackageManager.PERMISSION_GRANTED }
            cb(granted)
            return
        }
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
    }

    override fun onFlutterUiDisplayed() {
        super.onFlutterUiDisplayed()
        flutterUiDisplayed = true
        tryDismissPrivateCloseMask()
    }

    override fun onFlutterUiNoLongerDisplayed() {
        super.onFlutterUiNoLongerDisplayed()
        flutterUiDisplayed = false
    }

    override fun onResume() {
        super.onResume()
        isActivityResumed = true
        Log.d("NavPerf", "MainActivity.onResume")
        maskHandler.removeCallbacks(maskSafetyDismissRunnable)
        if (privateCloseMask != null) {
            // Safety net in case the Dart frame-ready signal never arrives.
            maskHandler.postDelayed(maskSafetyDismissRunnable, 2000L)
        }
        BrowserMediaCoordinator.onActivityResumed()
    }

    override fun onUserLeaveHint() {
        // Cover private content before the system snapshots/shrinks the window
        // for the app switcher. The shield stays until Flutter's resumed frame.
        if (privateSessionActive && !isChangingConfigurations) {
            showPrivateCloseMask()
            window.decorView.invalidate()
        }
        super.onUserLeaveHint()
    }

    override fun onPause() {
        isActivityResumed = false
        dartUiFrameReady = false
        maskHandler.removeCallbacks(maskSafetyDismissRunnable)
        cancelPendingMaskDismiss()
        if (privateSessionActive && !isChangingConfigurations) {
            showPrivateCloseMask()
            window.decorView.invalidate()
        }
        super.onPause()
        GeckoSessionManager.flushAllPendingSessionStates()
        Log.d("NavPerf", "MainActivity.onPause")
        BrowserMediaCoordinator.onActivityPaused()
    }

    override fun onStop() {
        super.onStop()
        Log.d("NavPerf", "MainActivity.onStop changingCfg=$isChangingConfigurations")
        if (!isChangingConfigurations) {
            BrowserMediaCoordinator.onActivityStopped()
        }
    }

    override fun onDestroy() {
        if (isBound) { unbindService(connection); isBound = false }
        if (activeActivity === this) {
            activeActivity = null
            GeckoSessionManager.setActivity(null)
        }
        maskHandler.removeCallbacks(maskSafetyDismissRunnable)
        cancelPendingMaskDismiss()
        dismissPrivateCloseMask()
        if (privateTabsChannel === downloaderChannel) privateTabsChannel = null
        downloaderChannel = null
        val nm = getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager
        nm?.cancel(PRIVATE_NOTIFICATION_ID)
        super.onDestroy()
    }

    override fun onConfigurationChanged(newConfig: android.content.res.Configuration) {
        super.onConfigurationChanged(newConfig)
        Log.d("NavPerf", "MainActivity.onConfigurationChanged dpi=${newConfig.densityDpi} sw=${newConfig.smallestScreenWidthDp}")
        runCatching { GeckoRuntimeProvider.get(this).configurationChanged(newConfig) }
        BrowserMediaCoordinator.onActivityResumed()
    }

    override fun onTrimMemory(level: Int) {
        super.onTrimMemory(level)
        GeckoSessionManager.onTrimMemory(level)
    }

    private fun hasNotificationPermission(): Boolean =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU ||
            ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS) == PackageManager.PERMISSION_GRANTED

    private fun openNotificationSettings(): Boolean {
        return try {
            val intent = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).apply {
                    putExtra(Settings.EXTRA_APP_PACKAGE, packageName)
                }
            } else {
                Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS).apply {
                    data = Uri.parse("package:$packageName")
                }
            }
            startActivity(intent)
            true
        } catch (_: Exception) {
            false
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        val shortcutAction = shortcutActionForIntent(intent)
        if (shortcutAction != null) {
            intent.action = null
            pendingShortcutAction = shortcutAction
            val ch = downloaderChannel
            if (ch != null) {
                // Keep the action pending unless Dart confirms it handled it
                // (for example, BrowserScreen is not mounted during onboarding).
                ch.invokeMethod("openShortcutAction", shortcutAction, object : MethodChannel.Result {
                    override fun success(result: Any?) {
                        if (pendingShortcutAction == shortcutAction) pendingShortcutAction = null
                    }

                    override fun error(errorCode: String, errorMessage: String?, errorDetails: Any?) {}

                    override fun notImplemented() {}
                })
            }
            return
        }
        if (intent.action == ACTION_CLOSE_PRIVATE_TABS) {
            closePrivateTabsFromNotification(this)
            return
        }
        val incomingUrl = extractIncomingIntentUrl(applicationContext, intent)
        if (incomingUrl != null) {
            val ch = downloaderChannel
            if (ch == null) {
                pendingExternalUrl = incomingUrl
                return
            }
            // Keep the URL pending until a Dart receiver confirms it handled it.
            // If BrowserScreen is not mounted (for example while onboarding is on
            // screen), the invoke is not implemented and the URL is consumed when
            // BrowserScreen mounts and calls consumePendingExternalUrl.
            pendingExternalUrl = incomingUrl
            ch.invokeMethod("openExternalUrl", incomingUrl, object : MethodChannel.Result {
                override fun success(result: Any?) {
                    pendingExternalUrl = null
                }

                override fun error(errorCode: String, errorMessage: String?, errorDetails: Any?) {
                    // Leave the URL pending for the next BrowserScreen mount.
                }

                override fun notImplemented() {
                    // Leave the URL pending for the next BrowserScreen mount.
                }
            })
        }
    }

    private fun onPrivateTabsCloseCompleted() {
        privateTabsCloseInFlight = false
        tryDismissPrivateCloseMask()
    }

    private fun updatePrivateWindowSecurity() {
        val protect = privateSessionActive || privateCloseMask != null
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            setRecentsScreenshotEnabled(!protect)
        } else {
            if (protect) {
                window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
            } else {
                window.clearFlags(WindowManager.LayoutParams.FLAG_SECURE)
            }
        }
    }

    private fun cancelPendingMaskDismiss() {
        pendingMaskDismissRunnable?.let { maskHandler.removeCallbacks(it) }
        pendingMaskDismissRunnable = null
    }

    private fun tryDismissPrivateCloseMask() {
        if (privateCloseMask == null) return
        if (!isActivityResumed || privateTabsCloseInFlight || !flutterUiDisplayed || !dartUiFrameReady) {
            return
        }
        dismissPrivateCloseMask(delayMs = 50L)
    }

    /**
     * Covers the stopped activity's last buffer while its Flutter state is
     * updated in the background. Removed once Dart confirms the first frame
     * without private tabs has been built.
     */
    private fun showPrivateCloseMask() {
        cancelPendingMaskDismiss()
        dartUiFrameReady = false
        if (privateCloseMask != null) return
        val root = window.decorView as? ViewGroup ?: return
        val night = (resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK) ==
            Configuration.UI_MODE_NIGHT_YES
        // Private mode always uses the dark browsing canvas, regardless of the
        // user's normal theme; otherwise match the light/dark canvas.
        val shieldColor = if (privateSessionActive || night) "#0C0E14" else "#F8FAFC"
        val mask = View(this).apply {
            setBackgroundColor(Color.parseColor(shieldColor))
            isClickable = true
            isFocusable = false
        }
        root.addView(
            mask,
            ViewGroup.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT
            )
        )
        privateCloseMask = mask
        updatePrivateWindowSecurity()
    }

    private fun dismissPrivateCloseMask(delayMs: Long = 0L) {
        val mask = privateCloseMask ?: return
        cancelPendingMaskDismiss()
        val remove = Runnable {
            pendingMaskDismissRunnable = null
            if (delayMs > 0L && (!isActivityResumed || privateTabsCloseInFlight)) {
                return@Runnable
            }
            if (privateCloseMask === mask) {
                privateCloseMask = null
                maskHandler.removeCallbacks(maskSafetyDismissRunnable)
                (mask.parent as? ViewGroup)?.removeView(mask)
                updatePrivateWindowSecurity()
            }
        }
        if (delayMs > 0L) {
            pendingMaskDismissRunnable = remove
            maskHandler.postDelayed(remove, delayMs)
        } else {
            remove.run()
        }
    }

    /**
     * Flutter's SystemUiMode.edgeToEdge does not always clear a previous
     * immersiveSticky state on newer Android versions. Use the platform insets
     * controller as the authoritative show/hide, and keep the window laid out
     * edge-to-edge so Flutter's SafeArea stays correct.
     */
    private fun applyImmersiveSystemUi(enabled: Boolean) {
        window.decorView.post {
            WindowCompat.setDecorFitsSystemWindows(window, false)
            val controller = WindowCompat.getInsetsController(window, window.decorView)
            if (enabled) {
                controller.hide(WindowInsetsCompat.Type.systemBars())
                controller.systemBarsBehavior =
                    WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
            } else {
                controller.show(WindowInsetsCompat.Type.systemBars())
                controller.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_DEFAULT
            }
        }
    }

    private fun updatePrivateNotification(count: Int) {
        val nm = getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager ?: return
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) nm.createNotificationChannel(NotificationChannel("dab_private", "Private Browsing", NotificationManager.IMPORTANCE_LOW))
        if (count > 0) {
            val closeIntent = Intent(this, PrivateTabsActionReceiver::class.java).apply {
                action = ACTION_CLOSE_PRIVATE_TABS
            }
            val pi = PendingIntent.getBroadcast(
                this,
                PRIVATE_NOTIFICATION_ID,
                closeIntent,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
            )
            val notif = NotificationCompat.Builder(this, "dab_private")
                .setSmallIcon(android.R.drawable.ic_menu_close_clear_cancel).setContentTitle("Close all private tabs")
                .setContentText("$count open • Touch to close and erase data").setOngoing(true).setContentIntent(pi).build()
            nm.notify(PRIVATE_NOTIFICATION_ID, notif)
            try {
                startService(Intent(this, PrivateSessionService::class.java))
            } catch (_: Throwable) {}
        } else {
            nm.cancel(PRIVATE_NOTIFICATION_ID)
            try {
                stopService(Intent(this, PrivateSessionService::class.java))
            } catch (_: Throwable) {}
        }
    }

    @Suppress("DEPRECATION")
    private fun getAppVersionInfo(): Map<String, Any> {
        return try {
            val info = packageManager.getPackageInfo(packageName, 0)
            val code = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
                info.longVersionCode
            } else {
                info.versionCode.toLong()
            }
            mapOf(
                "versionName" to (info.versionName ?: ""),
                "versionCode" to code,
                "packageName" to packageName,
                "supportedAbis" to Build.SUPPORTED_ABIS.toList()
            )
        } catch (_: Exception) {
            mapOf(
                "versionName" to "",
                "versionCode" to 0L,
                "packageName" to packageName,
                "supportedAbis" to Build.SUPPORTED_ABIS.toList()
            )
        }
    }

    private fun getAutofillStatus(): Map<String, Any> {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) {
            return mapOf("supported" to false, "enabled" to false, "serviceName" to "")
        }
        val am = getSystemService(AutofillManager::class.java)
            ?: return mapOf("supported" to false, "enabled" to false, "serviceName" to "")
        val supported = am.isAutofillSupported
        val enabled = am.hasEnabledAutofillServices()
        var serviceName = ""
        if (enabled && Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            try {
                val comp = am.autofillServiceComponentName
                if (comp != null) {
                    val info = packageManager.getServiceInfo(comp, 0)
                    serviceName = info.loadLabel(packageManager).toString().trim()
                    if (serviceName.isEmpty()) {
                        val appInfo = packageManager.getApplicationInfo(comp.packageName, 0)
                        serviceName = packageManager.getApplicationLabel(appInfo).toString().trim()
                    }
                }
            } catch (_: Exception) {}
        }
        return mapOf("supported" to supported, "enabled" to enabled, "serviceName" to serviceName)
    }

    private fun openAutofillSettings(): Boolean {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            try {
                val intent = Intent(Settings.ACTION_REQUEST_SET_AUTOFILL_SERVICE).apply {
                    data = Uri.parse("package:$packageName")
                }
                if (intent.resolveActivity(packageManager) != null) {
                    startActivity(intent)
                    return true
                }
            } catch (_: Exception) {}
        }
        return try {
            startActivity(Intent(Settings.ACTION_SETTINGS))
            true
        } catch (_: Exception) {
            false
        }
    }

    private fun getFolderSize(d: File?): Long = if (d == null || !d.exists()) 0L else (d.listFiles()?.sumOf { if (it.isDirectory) getFolderSize(it) else it.length() } ?: 0L)
}
