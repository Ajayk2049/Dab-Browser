package com.dab.browser

import android.app.UiModeManager
import android.content.Context
import android.content.res.Configuration
import android.os.Build
import android.util.Log

/**
 * Keeps the Android launch splash aligned with the Light / Dark / System choice
 * made inside Flutter while leaving the launcher icon untouched.
 *
 * Android 12+ supports a persisted per-app night mode via
 * [UiModeManager.setApplicationNightMode]. The system then resolves the normal
 * values/values-night launch resources before the process even starts, so the
 * splash background and icon follow the in-app choice instead of the device
 * setting. On older releases [wrapBaseContext] applies the saved override to
 * the Activity so its launch/normal window resources match as well.
 */
object AppThemeSurfaces {
    private const val PREFS_NAME = "app_theme_prefs"
    private const val KEY_MODE = "theme_mode"
    private const val MODE_SYSTEM = "system"
    private const val MODE_LIGHT = "light"
    private const val MODE_DARK = "dark"

    fun savedMode(context: Context): String {
        val value = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .getString(KEY_MODE, MODE_SYSTEM) ?: MODE_SYSTEM
        return if (value == MODE_LIGHT || value == MODE_DARK) value else MODE_SYSTEM
    }

    fun applyMode(context: Context, mode: String) {
        val normalized = when (mode) {
            MODE_LIGHT -> MODE_LIGHT
            MODE_DARK -> MODE_DARK
            else -> MODE_SYSTEM
        }
        val appContext = context.applicationContext
        val changed = savedMode(appContext) != normalized
        if (changed) {
            appContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
                .edit()
                .putString(KEY_MODE, normalized)
                .apply()
        }
        // Only touch UiModeManager when the choice actually changes: the OS
        // persists the per-app night mode across launches, and re-applying it
        // on every cold start would trigger an unnecessary configuration change.
        if (changed && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            val uiModeManager =
                appContext.getSystemService(Context.UI_MODE_SERVICE) as? UiModeManager
            val nightMode = when (normalized) {
                MODE_LIGHT -> UiModeManager.MODE_NIGHT_NO
                MODE_DARK -> UiModeManager.MODE_NIGHT_YES
                else -> UiModeManager.MODE_NIGHT_AUTO
            }
            try {
                uiModeManager?.setApplicationNightMode(nightMode)
            } catch (e: Exception) {
                Log.w("AppThemeSurfaces", "Unable to set application night mode", e)
            }
        }
    }

    /**
     * Android 11 and below have no persisted app-level night mode, so wrap the
     * Activity base context to resolve day/night resources from the saved
     * in-app choice (System still follows the device configuration).
     */
    fun wrapBaseContext(base: Context): Context {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) return base
        val mode = savedMode(base)
        if (mode == MODE_SYSTEM) return base
        return try {
            val override = Configuration(base.resources.configuration)
            val night = if (mode == MODE_DARK) {
                Configuration.UI_MODE_NIGHT_YES
            } else {
                Configuration.UI_MODE_NIGHT_NO
            }
            override.uiMode = (override.uiMode and Configuration.UI_MODE_NIGHT_MASK.inv()) or night
            base.createConfigurationContext(override)
        } catch (e: Exception) {
            Log.w("AppThemeSurfaces", "Unable to apply launch theme override", e)
            base
        }
    }
}
