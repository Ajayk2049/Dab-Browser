package com.dab.browser

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/**
 * Handles the "Close all private tabs" notification action in the background.
 * It intentionally does not start MainActivity, so tapping the notification
 * while Dab Browser is minimized closes the private tabs without opening the app.
 */
class PrivateTabsActionReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent?) {
        if (intent?.action != MainActivity.ACTION_CLOSE_PRIVATE_TABS) return
        MainActivity.closePrivateTabsFromNotification(context.applicationContext)
    }
}
