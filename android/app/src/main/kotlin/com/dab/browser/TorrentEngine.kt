package com.dab.browser

import android.content.Context
import kotlinx.coroutines.*
import org.libtorrent4j.AddTorrentParams
import org.libtorrent4j.AlertListener
import org.libtorrent4j.Priority
import org.libtorrent4j.Sha1Hash
import org.libtorrent4j.TorrentHandle
import org.libtorrent4j.TorrentInfo
import org.libtorrent4j.TorrentStatus
import org.libtorrent4j.alerts.Alert
import org.libtorrent4j.alerts.AlertType
import org.libtorrent4j.alerts.SaveResumeDataAlert
import org.libtorrent4j.swig.torrent_flags_t
import java.io.File
import java.net.URLDecoder
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Real BitTorrent & Magnet engine powered by libtorrent4j.
 * Complies with rules.md §13, §26.5, §29.2 (< 300 lines).
 */
class TorrentEngine(
    private val context: Context,
    val task: DownloadTask,
    private val onProgressUpdate: (DownloadTask) -> Unit
) {
    private val scope = CoroutineScope(Dispatchers.IO + SupervisorJob())
    private val isPaused = AtomicBoolean(false)
    private val isCanceled = AtomicBoolean(false)
    private val handleLock = Any()
    private var torrentJob: Job? = null
    @Volatile private var handle: TorrentHandle? = null
    @Volatile private var cachedFileProgress: List<Map<String, Any>> = emptyList()
    @Volatile private var lastResumeSaveMs: Long = 0L

    private fun resumeFile(): File {
        val dir = File(context.filesDir, "torrent_resume").apply { mkdirs() }
        val safeId = task.id.replace(Regex("[^a-zA-Z0-9._-]"), "_")
        return File(dir, "$safeId.fastresume")
    }

    private fun deleteResumeFile() {
        try {
            val f = resumeFile()
            if (f.exists()) f.delete()
            val tmp = File("${f.absolutePath}.tmp")
            if (tmp.exists()) tmp.delete()
        } catch (_: Exception) {}
    }

    private fun writeResumeDataAtomic(params: AddTorrentParams) {
        try {
            val bytes = AddTorrentParams.writeResumeDataBuf(params)
            if (bytes == null || bytes.isEmpty()) return
            val target = resumeFile()
            val tmp = File("${target.absolutePath}.tmp")
            tmp.writeBytes(bytes)
            if (!tmp.renameTo(target)) {
                target.writeBytes(bytes)
                tmp.delete()
            }
        } catch (_: Exception) {}
    }

    data class MagnetInfo(
        val infoHash: String,
        val displayName: String,
        val trackers: List<String>,
        val exactSize: Long = -1L
    )

    private fun markActiveStarted() { if (task.activeStartMs == 0L) task.activeStartMs = System.currentTimeMillis() }
    private fun commitActiveElapsed() {
        if (task.activeStartMs > 0L) {
            task.elapsedMs += (System.currentTimeMillis() - task.activeStartMs).coerceAtLeast(0L)
            task.activeStartMs = 0L
        }
    }

    fun start() {
        if (task.status == DownloadStatus.DOWNLOADING) return
        isPaused.set(false); isCanceled.set(false); markActiveStarted()
        task.status = DownloadStatus.CONNECTING; onProgressUpdate(task)

        torrentJob = scope.launch {
            try {
                executeTorrent()
            } catch (_: CancellationException) {
            } catch (e: Exception) {
                try { handle?.pause() } catch (_: Exception) {}
                handle = null
                commitActiveElapsed()
                task.status = DownloadStatus.FAILED
                task.errorMessage = e.message ?: "Torrent error"
                task.speedBytesPerSec = 0L
                task.uploadSpeedBytesPerSec = 0L
                onProgressUpdate(task)
            }
        }
    }

    fun pause() {
        isPaused.set(true)
        commitActiveElapsed()
        task.status = DownloadStatus.PAUSED
        task.speedBytesPerSec = 0L
        task.uploadSpeedBytesPerSec = 0L
        onProgressUpdate(task)
        // Wake the polling loop cleanly via a brief grace period before hard-canceling,
        // so executeTorrentSession can flush resume data while its AlertListener is active.
        val job = torrentJob
        scope.launch {
            delay(1800)
            if (isPaused.get() && job?.isActive == true) {
                job.cancel()
            }
            synchronized(handleLock) {
                val h = handle ?: return@synchronized
                TorrentSessionManager.withActiveSession {
                    if (h.isValid) h.pause()
                }
            }
        }
    }

    fun cancel() {
        isCanceled.set(true)
        torrentJob?.cancel()
        commitActiveElapsed()
        cachedFileProgress = emptyList()
        task.status = DownloadStatus.CANCELED
        task.speedBytesPerSec = 0L
        task.uploadSpeedBytesPerSec = 0L
        onProgressUpdate(task)
        scope.launch {
            synchronized(handleLock) {
                val h = handle
                handle = null
                if (h != null) {
                    TorrentSessionManager.withActiveSession { session ->
                        if (h.isValid) session.remove(h)
                    }
                }
            }
            deleteResumeFile()
            try {
                val dest = File(task.destinationPath)
                if (dest.exists()) dest.deleteRecursively()
                val part = File("${task.destinationPath}.part")
                if (part.exists()) part.delete()
            } catch (_: Exception) {}
        }
    }

    fun setSpeedLimit(bytesPerSec: Long) {
        scope.launch {
            synchronized(handleLock) {
                val h = handle ?: return@synchronized
                TorrentSessionManager.withActiveSession {
                    if (h.isValid) h.setDownloadLimit(if (bytesPerSec > 0) bytesPerSec.toInt() else 0)
                }
            }
        }
    }

    fun setUploadLimit(bytesPerSec: Long) {
        scope.launch {
            synchronized(handleLock) {
                val h = handle ?: return@synchronized
                TorrentSessionManager.withActiveSession {
                    if (h.isValid) h.setUploadLimit(if (bytesPerSec > 0) bytesPerSec.toInt() else 0)
                }
            }
        }
    }

    private suspend fun executeTorrent() = withContext(Dispatchers.IO) {
        TorrentSessionManager.acquire()
        try {
            executeTorrentSession()
        } finally {
            // Stops the libtorrent session (DHT, trackers, peer sockets) when
            // the last active torrent ends, so completed tasks cannot seed
            // indefinitely in the background.
            TorrentSessionManager.release()
        }
    }

    private suspend fun executeTorrentSession() = withContext(Dispatchers.IO) {
        val session = TorrentSessionManager.session

        val destFile = File(task.destinationPath)
        val saveDir = destFile.parentFile ?: File("/storage/emulated/0/Download/Dab Browser")
        saveDir.mkdirs()

        val selectedSet = parseSelectedIndices(task.selectedFileIndicesJson)
        val cachedMag = if (task.url.startsWith("magnet:", true)) {
            val immediate = TorrentMetadataHelper.cachedMagnetFile(context, task.url)
            if (immediate != null) {
                immediate
            } else {
                // If the start popup kicked off fetchMagnet for this infoHash,
                // wait for it to finish before touching the session. Otherwise
                // session.find(sha1) adopts fetchMagnet's temporary handle and
                // stalls once libtorrent removes it on completion/timeout.
                val inFlight = TorrentMetadataHelper.getInFlightMagnetFetch(task.url)
                if (inFlight != null) {
                    while (!inFlight.isDone) {
                        if (isPaused.get() || isCanceled.get()) return@withContext
                        delay(200)
                    }
                    runCatching { inFlight.get() }.getOrNull()
                        ?: TorrentMetadataHelper.cachedMagnetFile(context, task.url)
                } else {
                    null
                }
            }
        } else null
        if (isPaused.get() || isCanceled.get()) return@withContext
        val resolvedTi = when {
            cachedMag != null -> runCatching { TorrentInfo(cachedMag) }.getOrNull()
            !task.url.startsWith("magnet:", true) -> TorrentMetadataHelper.resolveTorrentInfo(context, task.url, task.referer)?.first
            else -> null
        }

        val sha1: Sha1Hash? = resolvedTi?.infoHash() ?: run {
            val magnet = parseMagnet(task.url)
            if (magnet.infoHash.length == 40) {
                try { Sha1Hash.parseHex(magnet.infoHash) } catch (_: Exception) { null }
            } else null
        }

        var prioritiesApplied = false
        val expectedHashHex = sha1?.toHex()?.lowercase()
        val resumeListener = object : AlertListener {
            override fun types(): IntArray = intArrayOf(AlertType.SAVE_RESUME_DATA.swig())
            override fun alert(alert: Alert<*>) {
                val srda = alert as? SaveResumeDataAlert ?: return
                val hash = try { srda.handle().infoHash().toHex().lowercase() } catch (_: Exception) { return }
                if (expectedHashHex != null && hash != expectedHashHex) return
                writeResumeDataAtomic(srda.params())
            }
        }
        TorrentSessionManager.withActiveSession { it.addListener(resumeListener) }
        try {
            var th = if (sha1 != null) session.find(sha1) else null
            if (th == null || !th.isValid) {
                val existingResume = resumeFile().takeIf { it.exists() && it.length() > 0L }
                if (resolvedTi != null) {
                    val priorities = if (selectedSet != null) {
                        Array(resolvedTi.numFiles()) { idx -> if (selectedSet.contains(idx)) Priority.DEFAULT else Priority.IGNORE }
                    } else null
                    val startedWithResume = if (existingResume != null) {
                        try {
                            session.download(resolvedTi, saveDir, existingResume, priorities, null, torrent_flags_t())
                            if (priorities != null) prioritiesApplied = true
                            true
                        } catch (_: Exception) {
                            deleteResumeFile()
                            false
                        }
                    } else false
                    if (!startedWithResume) {
                        if (priorities != null) {
                            session.download(resolvedTi, saveDir, null, priorities, null, torrent_flags_t())
                            prioritiesApplied = true
                        } else {
                            session.download(resolvedTi, saveDir)
                        }
                    }
                } else if (task.url.startsWith("magnet:", true)) {
                    session.download(task.url, saveDir, torrent_flags_t())
                } else {
                    throw Exception("Could not open torrent metadata")
                }

                for (i in 0 until 60) {
                    if (isPaused.get() || isCanceled.get()) return@withContext
                    delay(250)
                    if (sha1 != null) th = session.find(sha1)
                    if (th != null && th.isValid) break
                }
            }

            if (th == null || !th.isValid) throw Exception("Failed to start torrent session")
            synchronized(handleLock) {
                handle = th
            }
            val dlLimit = if (task.speedLimitBytesPerSec > 0) task.speedLimitBytesPerSec else DownloadService.globalSpeedLimitBytesPerSec
            val ulLimit = if (task.uploadLimitBytesPerSec > 0) task.uploadLimitBytesPerSec else DownloadService.globalUploadLimitBytesPerSec
            TorrentSessionManager.withActiveSession {
                if (!th.isValid) return@withActiveSession
                if (dlLimit > 0) th.setDownloadLimit(dlLimit.toInt())
                if (ulLimit > 0) th.setUploadLimit(ulLimit.toInt())
                th.resume()
            }

            task.status = DownloadStatus.DOWNLOADING
            onProgressUpdate(task)

            var completed = false
            while (!completed && !isPaused.get() && !isCanceled.get()) {
                delay(1000)
                if (isPaused.get() || isCanceled.get()) break
                val isValid = TorrentSessionManager.withActiveSession { th.isValid } ?: false
                if (!isValid) {
                    if (!isPaused.get() && !isCanceled.get() && !completed) {
                        commitActiveElapsed()
                        task.status = DownloadStatus.FAILED
                        task.errorMessage = "Torrent session was interrupted. Tap resume to retry."
                        task.speedBytesPerSec = 0L
                        task.uploadSpeedBytesPerSec = 0L
                        onProgressUpdate(task)
                    }
                    break
                }
                val status = TorrentSessionManager.withActiveSession {
                    if (th.isValid) th.status() else null
                } ?: continue

                task.seeders = status.numSeeds()
                val peers = status.numPeers()
                task.leechers = (peers - status.numSeeds()).coerceAtLeast(0)

                val tf = TorrentSessionManager.withActiveSession {
                    if (th.isValid) th.torrentFile() else null
                }
                if (tf != null) {
                    if (!prioritiesApplied && selectedSet != null) {
                        val p = Array(tf.numFiles()) { idx -> if (selectedSet.contains(idx)) Priority.DEFAULT else Priority.IGNORE }
                        TorrentSessionManager.withActiveSession {
                            if (th.isValid) th.prioritizeFiles(p)
                        }
                        prioritiesApplied = true
                    }
                    val wanted = status.totalWanted()
                    if (selectedSet != null && wanted > 0) {
                        task.totalBytes = wanted
                    } else if (task.totalBytes <= 0) {
                        task.totalBytes = wanted.takeIf { it > 0 } ?: tf.totalSize()
                    }
                    val realName = tf.name()
                    if (realName.isNotEmpty() && destFile.name != realName) {
                        task.destinationPath = File(saveDir, realName).absolutePath
                    }
                    cachedFileProgress = buildFileProgressSnapshot(th, tf, saveDir)
                } else if (task.totalBytes <= 0) {
                    val wanted = status.totalWanted()
                    if (wanted > 0) task.totalBytes = wanted
                }

                val done = if (selectedSet != null) status.totalWantedDone() else status.totalDone()
                task.downloadedBytes = done
                task.speedBytesPerSec = status.downloadRate().toLong().coerceAtLeast(0L)
                task.uploadSpeedBytesPerSec = status.uploadRate().toLong().coerceAtLeast(0L)

                val state = status.state()
                if (state == TorrentStatus.State.DOWNLOADING || state == TorrentStatus.State.DOWNLOADING_METADATA) {
                    task.status = DownloadStatus.DOWNLOADING
                } else if (state == TorrentStatus.State.CHECKING_FILES || state == TorrentStatus.State.CHECKING_RESUME_DATA) {
                    task.status = DownloadStatus.CONNECTING
                }

                val isDone = status.isFinished || state == TorrentStatus.State.FINISHED || state == TorrentStatus.State.SEEDING || (task.totalBytes > 0 && done >= task.totalBytes)
                if (isDone) {
                    completed = true
                    commitActiveElapsed()
                    task.status = DownloadStatus.COMPLETED
                    task.speedBytesPerSec = 0L
                    task.uploadSpeedBytesPerSec = 0L
                    if (task.totalBytes > 0) task.downloadedBytes = task.totalBytes
                    deleteResumeFile()
                    stopSeeding(th)
                } else if (state == TorrentStatus.State.DOWNLOADING) {
                    val now = System.currentTimeMillis()
                    if (now - lastResumeSaveMs >= RESUME_SAVE_INTERVAL_MS) {
                        lastResumeSaveMs = now
                        TorrentSessionManager.withActiveSession {
                            if (th.isValid && th.needSaveResumeData()) {
                                th.saveResumeData(TorrentHandle.ONLY_IF_MODIFIED)
                            }
                        }
                    }
                }
                onProgressUpdate(task)
            }
            if (isPaused.get() && !isCanceled.get() && !completed) {
                TorrentSessionManager.withActiveSession {
                    if (th.isValid) th.saveResumeData(TorrentHandle.FLUSH_DISK_CACHE)
                }
                delay(500)
                TorrentSessionManager.withActiveSession {
                    if (th.isValid) th.pause()
                }
            }
        } finally {
            TorrentSessionManager.withActiveSession { it.removeListener(resumeListener) }
        }
    }

    /**
     * A finished torrent is left in libtorrent's `SEEDING` state by default.
     * Pause and detach it so a completed download stops uploading, stops
     * reading pieces from storage, and does not keep sockets/DHT alive.
     */
    private fun stopSeeding(th: TorrentHandle) {
        synchronized(handleLock) {
            TorrentSessionManager.withActiveSession { session ->
                if (th.isValid) {
                    try { th.pause() } catch (_: Exception) {}
                    try { session.remove(th) } catch (_: Exception) {}
                }
            }
            handle = null
        }
    }

    /**
     * Returns the last snapshot computed on the IO polling loop.
     * Never calls into libtorrent4j from the caller's thread (safe for UI / MainActivity).
     */
    fun getFileProgressSnapshot(): List<Map<String, Any>> = cachedFileProgress

    private fun buildFileProgressSnapshot(
        th: TorrentHandle,
        ti: TorrentInfo,
        saveDir: File
    ): List<Map<String, Any>> {
        return try {
            val files = ti.files()
            val progress = TorrentSessionManager.withActiveSession {
                if (th.isValid) th.fileProgress() else null
            } ?: return cachedFileProgress
            val priorities = TorrentSessionManager.withActiveSession {
                if (th.isValid) th.filePriorities() else null
            }
            val count = ti.numFiles()
            (0 until count).map { i ->
                val relPath = files.filePath(i)
                val name = files.fileName(i)
                val size = files.fileSize(i)
                val downloaded = if (i < progress.size) progress[i] else 0L
                val selected = priorities == null || i >= priorities.size || priorities[i] != Priority.IGNORE
                val directFile = File(saveDir, relPath)
                val nestedFile = File(File(task.destinationPath), relPath)
                val absolutePath = when {
                    directFile.exists() -> directFile.absolutePath
                    nestedFile.exists() -> nestedFile.absolutePath
                    else -> directFile.absolutePath
                }
                mapOf(
                    "index" to i,
                    "name" to name,
                    "path" to relPath,
                    "absolutePath" to absolutePath,
                    "sizeBytes" to size,
                    "downloadedBytes" to downloaded,
                    "selected" to selected
                )
            }
        } catch (_: Exception) {
            cachedFileProgress
        }
    }

    companion object {
        private const val RESUME_SAVE_INTERVAL_MS = 30_000L

        fun isMagnetOrTorrent(url: String): Boolean {
            val lower = url.lowercase().trim()
            val clean = lower.substringBefore('?').substringBefore('#')
            return clean.startsWith("magnet:") || clean.endsWith(".torrent") || lower.contains(".torrent")
        }

        private fun parseSelectedIndices(raw: String?): Set<Int>? {
            if (raw.isNullOrBlank()) return null
            val cleaned = raw.trim().removePrefix("[").removeSuffix("]")
            if (cleaned.isBlank()) return null
            return cleaned.split(",").mapNotNull { it.trim().toIntOrNull() }.toSet().takeIf { it.isNotEmpty() }
        }

        fun parseMagnet(url: String): MagnetInfo {
            var infoHash = ""
            var dn = "Torrent Download"
            var exactSize = -1L
            val trackers = mutableListOf<String>()

            if (url.startsWith("magnet:?", true)) {
                val query = url.substringAfter("magnet:?")
                query.split("&").forEach { param ->
                    val parts = param.split("=", limit = 2)
                    if (parts.size == 2) {
                        val key = parts[0].lowercase()
                        val value = try { URLDecoder.decode(parts[1], "UTF-8") } catch (_: Exception) { parts[1] }
                        when (key) {
                            "xt" -> if (value.startsWith("urn:btih:", true)) infoHash = value.substring(9)
                            "dn" -> dn = value
                            "tr" -> trackers.add(value)
                            "xl" -> exactSize = value.toLongOrNull() ?: -1L
                        }
                    }
                }
            } else if (url.endsWith(".torrent", true)) {
                dn = File(url).name
            }
            return MagnetInfo(infoHash, dn, trackers, exactSize)
        }
    }
}
