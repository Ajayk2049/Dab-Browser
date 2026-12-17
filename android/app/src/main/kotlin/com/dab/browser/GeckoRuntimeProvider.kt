package com.dab.browser

import android.app.ActivityManager
import android.content.Context
import org.mozilla.geckoview.ContentBlocking
import org.mozilla.geckoview.GeckoRuntime
import org.mozilla.geckoview.GeckoRuntimeSettings

object GeckoRuntimeProvider {
    @Volatile
    private var instance: GeckoRuntime? = null
    @Volatile
    private var pendingDnsProvider: String = "system"
    @Volatile
    private var pendingDohUrl: String = ""

    /** Gecko default (or overridden) user agent, for download requests that must
     *  impersonate the browser session (e.g. page-sniffed googlevideo URLs). */
    @Volatile
    var defaultUserAgent: String? = null
        private set

    fun updateDnsConfig(provider: String, dohUrl: String) {
        pendingDnsProvider = provider.trim().lowercase()
        pendingDohUrl = dohUrl.trim()
        val rt = instance ?: return
        applyDnsToSettings(rt.settings)
    }

    private fun applyDnsToSettings(settings: GeckoRuntimeSettings) {
        if (pendingDnsProvider != "system" && pendingDohUrl.startsWith("https://")) {
            settings.setTrustedRecursiveResolverMode(GeckoRuntimeSettings.TRR_MODE_FIRST)
            settings.trustedRecursiveResolverUri = pendingDohUrl
        } else {
            settings.setTrustedRecursiveResolverMode(GeckoRuntimeSettings.TRR_MODE_OFF)
        }
    }

    fun isInitialized(): Boolean = instance != null

    fun get(context: Context): GeckoRuntime {
        return instance ?: synchronized(this) {
            instance ?: createRuntime(context.applicationContext).also { instance = it }
        }
    }

    private fun isLowRamDeviceOrUnder4Gb(context: Context): Boolean {
        val am = context.getSystemService(Context.ACTIVITY_SERVICE) as? ActivityManager ?: return false
        if (am.isLowRamDevice) return true
        val info = ActivityManager.MemoryInfo()
        am.getMemoryInfo(info)
        return info.totalMem < 4L * 1024L * 1024L * 1024L
    }

    private fun createRuntime(context: Context): GeckoRuntime {
        val lowRam = isLowRamDeviceOrUnder4Gb(context)
        // Fix 7 & What-Not-To-Do: Use DEFAULT anti-tracking to prevent duplicate rule evaluation with uBlock Origin
        val cbSettings = ContentBlocking.Settings.Builder()
            .antiTracking(ContentBlocking.AntiTracking.DEFAULT)
            .enhancedTrackingProtectionLevel(ContentBlocking.EtpLevel.DEFAULT)
            .safeBrowsing(ContentBlocking.SafeBrowsing.DEFAULT)
            .cookieBehavior(ContentBlocking.CookieBehavior.ACCEPT_NON_TRACKERS)
            .build()

        val settings = GeckoRuntimeSettings.Builder()
            .contentBlocking(cbSettings)
            .fissionEnabled(!lowRam)
            .extensionsProcessEnabled(!lowRam)
            .loginAutofillEnabled(true)
            .consoleOutput(false)
            // Match Firefox default scaling: respect system font scale when Dab's
            // Text size is at 100%, and allow pinch-to-zoom on all pages.
            .automaticFontSizeAdjustment(true)
            .forceUserScalableEnabled(true)
            .build()

        android.util.Log.i("GeckoPerf", "GeckoRuntime initialized at startup (lowRam=$lowRam)")

        val runtime = GeckoRuntime.create(context, settings)
        applyDnsToSettings(runtime.settings)
        // Gecko's default mobile UA (no override is configured in this app).
        defaultUserAgent = "Mozilla/5.0 (Android ${android.os.Build.VERSION.RELEASE}; Mobile; rv:144.0) Gecko/144.0 Firefox/144.0"
        DownloadHttpHelper.browserUserAgent = defaultUserAgent
        return runtime
    }
}
