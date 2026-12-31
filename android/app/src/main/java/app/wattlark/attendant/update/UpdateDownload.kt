package app.wattlark.attendant.update

import app.wattlark.attendant.api.AttendantApi
import java.io.File
import java.io.IOException
import java.io.InputStream
import java.security.MessageDigest
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import okhttp3.ResponseBody
import retrofit2.Call

/** Why an update did not go on. */
sealed interface Fault {
    data object NoConnection : Fault

    data object Damaged : Fault

    data object NotWattlark : Fault

    data object OtherKey : Fault

    data object NotNewer : Fault

    data class TooLittleRoom(val needed: Long) : Fault
}

/** The one downloaded app, in [folder], which Android may read (031 R6). [room] is how much is free there. */
class UpdateDownload(private val folder: File, private val room: () -> Long = folder::getUsableSpace) {
    val file = File(folder, "wattlark.apk")

    /** Null when the whole file is there. Whatever else happens, also when it is cancelled, nothing is left. */
    suspend fun fetch(api: AttendantApi, offer: Offer, onBytes: (Long) -> Unit): Fault? = withContext(Dispatchers.IO) {
        folder.mkdirs()
        val needed = offer.size * COPIES
        if (room() < needed) return@withContext Fault.TooLittleRoom(needed)
        val call = api.appPackage(offer.version.name)
        var fault: Fault? = Fault.NoConnection
        try {
            fault = stoppable(call) { receive(call, offer, onBytes) }
        } catch (_: IOException) {
            ensureActive()
        } finally {
            if (fault != null) erase()
        }
        fault
    }

    suspend fun has(offer: Offer): Boolean = withContext(Dispatchers.IO) {
        file.length() == offer.size && file.inputStream().use { it.hashed(offer.size) } == offer.sha256
    }

    fun erase() {
        file.delete()
    }

    private fun receive(call: Call<ResponseBody>, offer: Offer, onBytes: (Long) -> Unit): Fault? {
        val body = call.execute().body() ?: return Fault.NoConnection
        val sha256 = body.byteStream().use { from ->
            file.outputStream().use { to -> from.hashed(offer.size) { bytes, count, sum -> to.write(bytes, 0, count).also { onBytes(sum) } } }
        }
        return if (sha256 == offer.sha256) null else Fault.Damaged
    }

    /** Null when there is more than [size]; less gives another hash. */
    private fun InputStream.hashed(size: Long, onRead: (ByteArray, Int, Long) -> Unit = { _, _, _ -> }): String? {
        val digest = MessageDigest.getInstance("SHA-256")
        val bytes = ByteArray(CHUNK)
        var sum = 0L
        while (true) {
            val count = read(bytes)
            if (count < 0) return digest.digest().joinToString("") { "%02x".format(it) }
            sum += count
            if (sum > size) return null
            digest.update(bytes, 0, count)
            onRead(bytes, count, sum)
        }
    }

    /** A read does not see that its coroutine was cancelled, so the call is ended for it. */
    private suspend fun <T> stoppable(call: Call<*>, work: () -> T): T = coroutineScope {
        val stopping = launch(Dispatchers.Default, CoroutineStart.UNDISPATCHED) {
            try {
                awaitCancellation()
            } finally {
                call.cancel()
            }
        }
        try {
            work()
        } finally {
            stopping.cancel()
        }
    }

    private companion object {
        /** The file, Android's copy of it, and the installed app. */
        const val COPIES = 3
        const val CHUNK = 64 * 1024
    }
}
