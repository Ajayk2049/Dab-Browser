package com.dab.browser

import android.content.Context
import android.util.Log
import org.mozilla.geckoview.GeckoSession
import java.io.File
import java.util.concurrent.Executors

/**
 * Persists per-tab GeckoView [GeckoSession.SessionState] JSON files in internal
 * app storage so normal tabs keep their back/forward history across cold starts.
 *
 * Private tabs are never persisted. Individual files larger than [MAX_STATE_BYTES]
 * are skipped so runaway history cannot bloat storage.
 */
object SessionStateStore {
    private const val DIR_NAME = "tab_states"
    private const val MAX_STATE_BYTES = 256 * 1024 // 256 KB per tab
    private val ioExecutor = Executors.newSingleThreadExecutor()

    private fun dir(context: Context): File = File(context.filesDir, DIR_NAME)

    private fun safeName(key: String): String =
        key.replace(Regex("[^a-zA-Z0-9._-]"), "_").take(120)

    private fun stateFile(context: Context, key: String): File =
        File(dir(context), "${safeName(key)}.json")

    fun saveAsync(context: Context, persistKey: String, state: GeckoSession.SessionState) {
        if (persistKey.isBlank()) return
        val appCtx = context.applicationContext
        val serialized = try {
            state.toString()
        } catch (t: Throwable) {
            Log.w("SessionStateStore", "toString failed for $persistKey", t)
            return
        }
        ioExecutor.execute {
            try {
                val bytes = serialized.toByteArray(Charsets.UTF_8)
                val target = stateFile(appCtx, persistKey)
                if (bytes.size > MAX_STATE_BYTES) {
                    if (target.exists()) target.delete()
                    Log.w("SessionStateStore", "Skipped oversized state (${bytes.size}B) for $persistKey")
                    return@execute
                }
                val parent = target.parentFile ?: return@execute
                if (!parent.exists() && !parent.mkdirs()) return@execute
                val tmp = File(parent, "${target.name}.tmp")
                tmp.writeBytes(bytes)
                if (!tmp.renameTo(target)) {
                    target.writeBytes(bytes)
                    tmp.delete()
                }
            } catch (t: Throwable) {
                Log.w("SessionStateStore", "save failed for $persistKey", t)
            }
        }
    }

    fun load(context: Context, persistKey: String): GeckoSession.SessionState? {
        if (persistKey.isBlank()) return null
        return try {
            val file = stateFile(context.applicationContext, persistKey)
            if (!file.exists() || file.length() <= 0L || file.length() > MAX_STATE_BYTES) {
                return null
            }
            val raw = file.readText(Charsets.UTF_8)
            GeckoSession.SessionState.fromString(raw)
        } catch (t: Throwable) {
            Log.w("SessionStateStore", "load failed for $persistKey", t)
            null
        }
    }

    fun deleteAsync(context: Context, persistKey: String) {
        if (persistKey.isBlank()) return
        val appCtx = context.applicationContext
        ioExecutor.execute {
            try {
                val target = stateFile(appCtx, persistKey)
                val tmp = File(target.parentFile, "${target.name}.tmp")
                if (tmp.exists()) tmp.delete()
                if (target.exists()) target.delete()
            } catch (_: Throwable) {}
        }
    }

    fun pruneExceptAsync(context: Context, keepKeys: Set<String>) {
        val appCtx = context.applicationContext
        val keepFiles = keepKeys.filter { it.isNotBlank() }.map { "${safeName(it)}.json" }.toSet()
        ioExecutor.execute {
            try {
                val folder = dir(appCtx)
                if (!folder.exists()) return@execute
                folder.listFiles()?.forEach { file ->
                    if (!file.isFile) return@forEach
                    val name = file.name
                    if (name.endsWith(".tmp") || (name.endsWith(".json") && name !in keepFiles)) {
                        try {
                            file.delete()
                        } catch (_: Throwable) {}
                    }
                }
            } catch (_: Throwable) {}
        }
    }
}
