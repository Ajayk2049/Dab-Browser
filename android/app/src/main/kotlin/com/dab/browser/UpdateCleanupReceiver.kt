package com.dab.browser

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/**
 * Deletes downloaded update APKs immediately after Dab Browser finishes
 * updating, even before the user reopens the app or goes online.
 */
class UpdateCleanupReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent?) {
        if (intent?.action != Intent.ACTION_MY_PACKAGE_REPLACED) return
        val appContext = context.applicationContext
        val pending = goAsync()
        Thread {
            try {
                AppUpdateInstaller.clearAllUpdateArtifacts(appContext)
            } finally {
                pending.finish()
            }
        }.start()
    }
}
