package com.dab.browser

import android.os.Handler
import android.os.Looper
import org.libtorrent4j.SessionManager
import org.libtorrent4j.SessionParams
import org.libtorrent4j.SettingsPack

/**
 * Shared singleton manager for libtorrent4j session.
 * Manages DHT, peer connections, and tracker alerts.
 */
object TorrentSessionManager {
    private const val IDLE_STOP_DELAY_MS = 5_000L

    val session = SessionManager()
    private val sessionLock = Any()
    private val mainHandler = Handler(Looper.getMainLooper())
    private val pendingStop = Runnable { stopIfIdle() }

    @Volatile private var isStarted = false
    @Volatile private var activeUsers = 0

    val isRunning: Boolean
        get() = isStarted

    /**
     * Uses libtorrent4j's POSIX disk I/O backend instead of the default mmap
     * backend, which can trigger SIGSEGV / heap corruption under Android's
     * scoped-storage FUSE layer on large torrents.
     */
    private fun startSessionLocked() {
        val settings = SettingsPack()
            .connectionsLimit(60)
            .maxQueuedDiskBytes(4 * 1024 * 1024)
        val params = SessionParams(settings).apply {
            setPosixDiskIO()
        }
        session.start(params)
        isStarted = true
    }

    fun ensureStarted() {
        synchronized(sessionLock) {
            mainHandler.removeCallbacks(pendingStop)
            if (!isStarted) {
                startSessionLocked()
            }
        }
    }

    /** Called once per running TorrentEngine or metadata fetch. Starts the session if needed. */
    fun acquire() {
        synchronized(sessionLock) {
            mainHandler.removeCallbacks(pendingStop)
            activeUsers++
            if (!isStarted) {
                startSessionLocked()
            }
        }
    }

    /**
     * Called exactly once when a TorrentEngine job or metadata fetch ends.
     * Delays teardown briefly so back-to-back fetchMagnet -> download handoffs
     * do not thrash libtorrent4j's native session stop/start path.
     */
    fun release() {
        synchronized(sessionLock) {
            activeUsers = (activeUsers - 1).coerceAtLeast(0)
            if (activeUsers == 0 && isStarted) {
                mainHandler.removeCallbacks(pendingStop)
                mainHandler.postDelayed(pendingStop, IDLE_STOP_DELAY_MS)
            }
        }
    }

    /**
     * Executes a short, non-blocking session or TorrentHandle JNI call while
     * holding [sessionLock], preventing concurrent [session.stop] teardown races.
     * Do NOT call long-blocking operations like [SessionManager.fetchMagnet] inside.
     */
    fun <T> withActiveSession(block: (SessionManager) -> T): T? {
        synchronized(sessionLock) {
            if (!isStarted) return null
            return try {
                block(session)
            } catch (_: Exception) {
                null
            }
        }
    }

    private fun stopIfIdle() {
        synchronized(sessionLock) {
            if (activeUsers == 0 && isStarted) {
                try { session.stop() } catch (_: Exception) {}
                isStarted = false
            }
        }
    }

    fun stop() {
        synchronized(sessionLock) {
            mainHandler.removeCallbacks(pendingStop)
            if (isStarted) {
                try { session.stop() } catch (_: Exception) {}
                isStarted = false
            }
        }
    }
}
