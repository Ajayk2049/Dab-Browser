package com.dab.browser

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.OpenableColumns
import android.util.Base64
import androidx.core.content.FileProvider
import java.io.ByteArrayOutputStream
import java.io.File
import java.security.MessageDigest
import java.security.SecureRandom
import javax.crypto.AEADBadTagException
import javax.crypto.Cipher
import javax.crypto.SecretKeyFactory
import javax.crypto.spec.GCMParameterSpec
import javax.crypto.spec.PBEKeySpec
import javax.crypto.spec.SecretKeySpec

/**
 * Handles Storage Access Framework I/O, AES-256-GCM password encryption,
 * SHA-256 checksums, download metadata backup, and extension preference backup
 * for `.dabbackup` files.
 */
object BackupFileHelper {
    const val MAX_BACKUP_BYTES = 25 * 1024 * 1024 // 25 MB safety cap
    private const val KDF_ALG = "PBKDF2WithHmacSHA256"
    private const val DEFAULT_ITERATIONS = 120_000
    private const val KEY_BITS = 256
    private const val SALT_BYTES = 16
    private const val IV_BYTES = 12
    private const val GCM_TAG_BITS = 128

    private val allowedDownloadSchemes = setOf("http", "https", "magnet", "ftp")

    fun createBackupDocument(
        activity: Activity,
        suggestedFileName: String,
        bytes: ByteArray,
        onResult: (Map<String, Any?>) -> Unit,
    ) {
        val intent = Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "application/octet-stream"
            putExtra(Intent.EXTRA_TITLE, suggestedFileName)
        }
        val launched = MainActivity.launchActivityForResult(activity, intent) { resultCode, data ->
            val uri: Uri? = data?.data
            if (resultCode != Activity.RESULT_OK || uri == null) {
                onResult(mapOf("status" to "cancelled"))
                return@launchActivityForResult
            }
            try {
                activity.contentResolver.openOutputStream(uri, "wt")?.use { out ->
                    out.write(bytes)
                    out.flush()
                } ?: throw IllegalStateException("Could not open output stream")
                val resolvedName = queryDisplayName(activity, uri) ?: suggestedFileName
                onResult(
                    mapOf(
                        "status" to "saved",
                        "fileName" to resolvedName,
                        "sizeBytes" to bytes.size,
                    )
                )
            } catch (e: Exception) {
                onResult(mapOf("status" to "error", "error" to (e.message ?: "Write failed")))
            }
        }
        if (!launched) {
            onResult(mapOf("status" to "error", "error" to "File picker unavailable"))
        }
    }

    fun openBackupDocument(
        activity: Activity,
        onResult: (Map<String, Any?>) -> Unit,
    ) {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
        }
        val launched = MainActivity.launchActivityForResult(activity, intent) { resultCode, data ->
            val uri: Uri? = data?.data
            if (resultCode != Activity.RESULT_OK || uri == null) {
                onResult(mapOf("status" to "cancelled"))
                return@launchActivityForResult
            }
            try {
                val displayName = queryDisplayName(activity, uri) ?: "backup.dabbackup"
                val bytes = activity.contentResolver.openInputStream(uri)?.use { input ->
                    val buffer = ByteArrayOutputStream()
                    val chunk = ByteArray(16 * 1024)
                    var total = 0
                    while (true) {
                        val read = input.read(chunk)
                        if (read < 0) break
                        total += read
                        if (total > MAX_BACKUP_BYTES) {
                            throw IllegalArgumentException("FILE_TOO_LARGE")
                        }
                        buffer.write(chunk, 0, read)
                    }
                    buffer.toByteArray()
                } ?: throw IllegalStateException("Could not open selected file")
                onResult(
                    mapOf(
                        "status" to "ok",
                        "fileName" to displayName,
                        "bytes" to bytes,
                    )
                )
            } catch (e: IllegalArgumentException) {
                val code = if (e.message == "FILE_TOO_LARGE") "FILE_TOO_LARGE" else "READ_ERROR"
                onResult(mapOf("status" to "error", "error" to code))
            } catch (e: Exception) {
                onResult(mapOf("status" to "error", "error" to (e.message ?: "Read failed")))
            }
        }
        if (!launched) {
            onResult(mapOf("status" to "error", "error" to "File picker unavailable"))
        }
    }

    fun shareBackupBytes(activity: Activity, fileName: String, bytes: ByteArray): Boolean {
        return try {
            val safeName = fileName.replace(Regex("[^A-Za-z0-9._-]"), "_").ifBlank { "backup.dabbackup" }
            val dir = File(activity.cacheDir, "backup_share").apply { mkdirs() }
            // Keep only the latest shared copy so cache does not accumulate backups.
            dir.listFiles()?.forEach { runCatching { it.delete() } }
            val target = File(dir, safeName)
            target.writeBytes(bytes)
            val uri = FileProvider.getUriForFile(
                activity,
                "${activity.packageName}.fileprovider",
                target,
            )
            val send = Intent(Intent.ACTION_SEND).apply {
                type = "application/octet-stream"
                putExtra(Intent.EXTRA_STREAM, uri)
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
            activity.startActivity(
                Intent.createChooser(send, "Share backup").addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            )
            true
        } catch (_: Exception) {
            false
        }
    }

    fun sha256Hex(bytes: ByteArray): String {
        val digest = MessageDigest.getInstance("SHA-256").digest(bytes)
        val sb = StringBuilder(digest.size * 2)
        for (b in digest) {
            sb.append("%02x".format(b))
        }
        return sb.toString()
    }

    fun encryptAesGcm(
        plaintext: ByteArray,
        password: String,
        iterations: Int = DEFAULT_ITERATIONS,
    ): Map<String, Any> {
        val safeIterations = iterations.coerceIn(50_000, 600_000)
        val rng = SecureRandom()
        val salt = ByteArray(SALT_BYTES).also { rng.nextBytes(it) }
        val iv = ByteArray(IV_BYTES).also { rng.nextBytes(it) }
        val key = deriveKey(password, salt, safeIterations)
        val cipher = Cipher.getInstance("AES/GCM/NoPadding").apply {
            init(Cipher.ENCRYPT_MODE, key, GCMParameterSpec(GCM_TAG_BITS, iv))
        }
        val ciphertext = cipher.doFinal(plaintext)
        return mapOf(
            "alg" to KDF_ALG,
            "iterations" to safeIterations,
            "salt" to Base64.encodeToString(salt, Base64.NO_WRAP),
            "iv" to Base64.encodeToString(iv, Base64.NO_WRAP),
            "ciphertext" to ciphertext,
        )
    }

    fun decryptAesGcm(
        ciphertext: ByteArray,
        password: String,
        saltB64: String,
        ivB64: String,
        iterations: Int,
    ): Map<String, Any?> {
        return try {
            val safeIterations = iterations.coerceIn(10_000, 1_000_000)
            val salt = Base64.decode(saltB64, Base64.NO_WRAP)
            val iv = Base64.decode(ivB64, Base64.NO_WRAP)
            val key = deriveKey(password, salt, safeIterations)
            val cipher = Cipher.getInstance("AES/GCM/NoPadding").apply {
                init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(GCM_TAG_BITS, iv))
            }
            val plaintext = cipher.doFinal(ciphertext)
            mapOf("status" to "ok", "plaintext" to plaintext)
        } catch (_: AEADBadTagException) {
            mapOf("status" to "error", "error" to "WRONG_PASSWORD")
        } catch (e: Exception) {
            mapOf("status" to "error", "error" to (e.message ?: "DECRYPT_FAILED"))
        }
    }

    private fun deriveKey(password: String, salt: ByteArray, iterations: Int): SecretKeySpec {
        val spec = PBEKeySpec(password.toCharArray(), salt, iterations, KEY_BITS)
        return try {
            val factory = SecretKeyFactory.getInstance(KDF_ALG)
            SecretKeySpec(factory.generateSecret(spec).encoded, "AES")
        } finally {
            spec.clearPassword()
        }
    }

    private fun queryDisplayName(context: Context, uri: Uri): String? {
        return runCatching {
            context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
                ?.use { c ->
                    if (c.moveToFirst()) c.getString(0)?.takeIf { it.isNotBlank() } else null
                }
        }.getOrNull()
    }

    /**
     * Exports download metadata records without actual files or sensitive
     * `request_headers` (cookies / bearer tokens).
     */
    fun exportDownloadHistory(context: Context): List<Map<String, Any?>> {
        val db = DownloadDatabase(context)
        return try {
            db.loadAllTasks().map { task ->
                val fileName = runCatching { File(task.destinationPath).name }.getOrDefault("")
                mapOf(
                    "id" to task.id,
                    "url" to task.url,
                    "fileName" to fileName,
                    "destinationPath" to task.destinationPath,
                    "segmentsCount" to task.segmentsCount,
                    "totalBytes" to task.totalBytes,
                    "downloadedBytes" to task.downloadedBytes,
                    "speedLimit" to task.speedLimitBytesPerSec,
                    "uploadLimit" to task.uploadLimitBytesPerSec,
                    "elapsedMs" to task.elapsedMs,
                    "status" to task.status.name,
                    "errorMessage" to task.errorMessage,
                    "finalUrl" to task.finalUrl,
                    "contentType" to task.resolvedContentType,
                    "referer" to task.referer,
                    "audioUrl" to task.audioUrl,
                    "audioBytes" to task.audioBytes,
                    "selectedFiles" to task.selectedFileIndicesJson,
                    "createdAtMs" to task.createdAtMs,
                    "isTorrent" to task.isTorrent,
                )
            }
        } finally {
            db.close()
        }
    }

    /**
     * Restores download metadata records into `downloads.db` and updates
     * `DownloadService.allTasks`. In-progress statuses are normalized to
     * `PAUSED` because the underlying partial files are not included in backups.
     */
    fun importDownloadHistory(
        context: Context,
        rows: List<Map<*, *>>,
        replace: Boolean,
    ): Int {
        val db = DownloadDatabase(context)
        var restored = 0
        try {
            if (replace) {
                val activeStatuses = setOf(
                    DownloadStatus.DOWNLOADING,
                    DownloadStatus.CONNECTING,
                    DownloadStatus.FINALIZING,
                    DownloadStatus.QUEUED,
                    DownloadStatus.PENDING,
                )
                val existing = db.loadAllTasks()
                for (task in existing) {
                    if (task.status !in activeStatuses) {
                        db.deleteTask(task.id)
                        DownloadService.allTasks.remove(task.id)
                    }
                }
            }

            val existingIds = if (replace) {
                db.loadAllTasks().map { it.id }.toMutableSet()
            } else {
                db.loadAllTasks().map { it.id }.toMutableSet()
            }

            for (row in rows) {
                val id = (row["id"] as? String)?.trim().orEmpty()
                val url = (row["url"] as? String)?.trim().orEmpty()
                if (id.isEmpty() || url.isEmpty()) continue
                val scheme = Uri.parse(url).scheme?.lowercase().orEmpty()
                if (scheme !in allowedDownloadSchemes) continue
                if (!replace && existingIds.contains(id)) continue

                val rawStatus = (row["status"] as? String)?.uppercase().orEmpty()
                val parsedStatus = runCatching { DownloadStatus.valueOf(rawStatus) }
                    .getOrDefault(DownloadStatus.PAUSED)
                val safeStatus = when (parsedStatus) {
                    DownloadStatus.COMPLETED,
                    DownloadStatus.FAILED,
                    DownloadStatus.CANCELED,
                    DownloadStatus.LINK_EXPIRED,
                    DownloadStatus.PAUSED -> parsedStatus
                    else -> DownloadStatus.PAUSED
                }

                val destPath = (row["destinationPath"] as? String)?.trim().orEmpty()
                val isTorrent = (row["isTorrent"] as? Boolean) ?: TorrentEngine.isMagnetOrTorrent(url)
                val task = DownloadTask(
                    id = id,
                    url = url,
                    destinationPath = destPath,
                    segmentsCount = ((row["segmentsCount"] as? Number)?.toInt() ?: 4).coerceIn(1, 16),
                    totalBytes = ((row["totalBytes"] as? Number)?.toLong() ?: -1L),
                    downloadedBytes = ((row["downloadedBytes"] as? Number)?.toLong() ?: 0L).coerceAtLeast(0L),
                    speedLimitBytesPerSec = ((row["speedLimit"] as? Number)?.toLong() ?: 0L).coerceAtLeast(0L),
                    uploadLimitBytesPerSec = ((row["uploadLimit"] as? Number)?.toLong() ?: 0L).coerceAtLeast(0L),
                    elapsedMs = ((row["elapsedMs"] as? Number)?.toLong() ?: 0L).coerceAtLeast(0L),
                    status = safeStatus,
                    errorMessage = row["errorMessage"] as? String,
                    isTorrent = isTorrent,
                    finalUrl = row["finalUrl"] as? String,
                    resolvedContentType = row["contentType"] as? String,
                    referer = row["referer"] as? String,
                    audioUrl = row["audioUrl"] as? String,
                    audioBytes = ((row["audioBytes"] as? Number)?.toLong() ?: 0L).coerceAtLeast(0L),
                    requestHeaders = null, // Never restore auth/cookie headers from backup
                    supportsRanges = null,
                    selectedFileIndicesJson = row["selectedFiles"] as? String,
                    createdAtMs = ((row["createdAtMs"] as? Number)?.toLong() ?: 0L).coerceAtLeast(0L),
                )
                db.upsertTask(task)
                DownloadService.allTasks[task.id] = task
                existingIds.add(task.id)
                restored++
            }
        } finally {
            db.close()
        }
        return restored
    }

    fun exportExtensionPrefs(context: Context): Map<String, Any?> {
        val prefs = context.getSharedPreferences("ext_prefs", Context.MODE_PRIVATE)
        val all = prefs.all
        val uninstalled = mutableListOf<String>()
        for ((key, value) in all) {
            if (key.startsWith("uninstalled_") && value == true) {
                uninstalled.add(key.removePrefix("uninstalled_"))
            }
        }
        return mapOf(
            "forceDarkEnabled" to prefs.getBoolean("force_dark_enabled", false),
            "preferredColorScheme" to (prefs.getString("preferred_color_scheme", "system") ?: "system"),
            "ublockAmoInstallAttempted" to prefs.getBoolean("ublock_amo_install_attempted", false),
            "uninstalledIds" to uninstalled,
        )
    }

    fun importExtensionPrefs(context: Context, map: Map<*, *>, replace: Boolean) {
        val prefs = context.getSharedPreferences("ext_prefs", Context.MODE_PRIVATE)
        val editor = prefs.edit()
        if (replace) {
            for (key in prefs.all.keys) {
                if (key.startsWith("uninstalled_")) editor.remove(key)
            }
        }
        (map["forceDarkEnabled"] as? Boolean)?.let { editor.putBoolean("force_dark_enabled", it) }
        (map["preferredColorScheme"] as? String)?.let {
            if (it == "system" || it == "light" || it == "dark") {
                editor.putString("preferred_color_scheme", it)
            }
        }
        (map["ublockAmoInstallAttempted"] as? Boolean)?.let {
            editor.putBoolean("ublock_amo_install_attempted", it)
        }
        val uninstalledIds = map["uninstalledIds"] as? List<*>
        uninstalledIds?.filterIsInstance<String>()?.forEach { id ->
            if (id.isNotBlank()) editor.putBoolean("uninstalled_$id", true)
        }
        editor.apply()
    }
}
