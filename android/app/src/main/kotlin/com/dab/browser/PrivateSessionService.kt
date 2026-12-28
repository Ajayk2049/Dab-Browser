package com.dab.browser

import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.os.Handler
import android.os.IBinder
import android.os.Looper

/**
 * Lightweight task-watcher service active only while private tabs are open.
 * Ensures the incognito notification and live private GeckoSessions are wiped
 * immediately if the user swipes Dab Browser away from Recents (where
 * `MainActivity.onDestroy()` is not guaranteed to run).
 */
class PrivateSessionService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        return START_NOT_STICKY
    }

    override fun onTaskRemoved(rootIntent: Intent?) {
        val nm = getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager
        nm?.cancel(MainActivity.PRIVATE_NOTIFICATION_ID_PUBLIC)
        Handler(Looper.getMainLooper()).post {
            try {
                GeckoSessionManager.hideAllPrivateSessions()
            } catch (_: Throwable) {}
        }
        stopSelf()
        super.onTaskRemoved(rootIntent)
    }
}
