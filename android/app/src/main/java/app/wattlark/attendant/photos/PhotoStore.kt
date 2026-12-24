package app.wattlark.attendant.photos

import app.wattlark.attendant.records.MadeClock
import app.wattlark.attendant.records.NotSaved
import java.io.IOException
import java.security.MessageDigest
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlin.time.Duration.Companion.days

/** A picture as it is kept and sent; the sale names it by its hash. */
class ReceiptPhoto(val jpeg: ByteArray) {
    val sha256: String by lazy { MessageDigest.getInstance("SHA-256").digest(jpeg).joinToString("") { "%02x".format(it) } }
}

/** The tablet's copies of receipts, each until the server has it and for 90 days at most (015 research R12). */
class PhotoStore(
    private val files: PhotoFiles,
    private val list: PhotoList,
    private val clock: MadeClock,
    private val disk: CoroutineDispatcher = Dispatchers.IO,
) {
    private val turn = Mutex()
    private var opened = false

    val kept: Flow<List<KeptPhoto>> = list.photos

    /** Written before the sale of record [key], which then lists it. False when there is no room. */
    suspend fun keep(key: String, photo: ReceiptPhoto): Boolean = onDisk { files.write(key, photo.jpeg) }

    /** Null when it is gone for good; an [IOException] when it cannot be read now. */
    suspend fun read(key: String): ByteArray? = onDisk { files.read(key) }

    suspend fun erase(key: String) {
        onDisk { files.erase(key) }
        try {
            list.drop(key)
        } catch (_: NotSaved) {
            // The picture is gone; its line goes with the next try.
        }
    }

    suspend fun eraseOld() {
        val oldest = clock.now().ms - LONGEST_KEPT.inWholeMilliseconds
        kept.first().filter { clock.at(it.elapsedMs, it.boot).ms < oldest }.forEach { erase(it.key) }
    }

    /** At the first use, a picture without a sale is left from an app that was closed before the sale was kept. */
    private suspend fun <T> onDisk(use: () -> T): T = withContext(disk) {
        turn.withLock {
            if (!opened) {
                (files.keys - list.photos.first().map { it.key }.toSet()).forEach(files::erase)
                opened = true
            }
            use()
        }
    }

    private companion object {
        val LONGEST_KEPT = 90.days
    }
}
