package app.wattlark.attendant.photos

import app.wattlark.attendant.records.MadeClock
import app.wattlark.attendant.records.NotSaved
import java.io.IOException
import java.security.MessageDigest
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.first
import kotlin.time.Duration.Companion.days

/** A picture as it is kept and sent, with all the [text] that was read from it; the sale names it by its hash. */
class ReceiptPhoto(val jpeg: ByteArray, val text: String? = null) {
    val sha256: String by lazy { sha256Of(jpeg) }
}

internal fun sha256Of(jpeg: ByteArray) = MessageDigest.getInstance("SHA-256").digest(jpeg).joinToString("") { "%02x".format(it) }

/** The tablet's copies of receipts, each until the server has it and for 90 days at most (015 research R12). */
class PhotoStore(
    files: PhotoFiles,
    private val list: PhotoList,
    private val clock: MadeClock,
    disk: CoroutineDispatcher = Dispatchers.IO,
) : UnsentPhotos {
    private val files = ListedFiles(files, disk) { list.photos.first().flatMap { listOf(it.key, textFile(it.key)) } }

    override val kept: Flow<List<KeptPhoto>> = list.photos

    /** Written before the sale of record [key], which then lists it. False when there is no room; without room for its text it goes alone. */
    suspend fun keep(key: String, photo: ReceiptPhoto): Boolean = files.use {
        write(key, photo.jpeg).also { isKept -> if (isKept && photo.text != null) write(textFile(key), photo.text.upTo(LONGEST_TEXT)) }
    }

    /** Null when it is gone for good; an [IOException] when it cannot be read now. */
    suspend fun read(key: String): ByteArray? = files.use { read(key) }

    override suspend fun read(photo: KeptPhoto) = read(photo.key)

    /** What was read from the picture, for the server to keep beside it; null when there is none or it cannot be read. */
    suspend fun text(key: String): ByteArray? = try {
        files.use { read(textFile(key)) }
    } catch (_: IOException) {
        null
    }

    suspend fun erase(key: String) {
        files.use {
            erase(key)
            erase(textFile(key))
        }
        try {
            list.drop(key)
        } catch (_: NotSaved) {
            // The picture is gone; its line goes with the next try.
        }
    }

    override suspend fun erase(photo: KeptPhoto) = erase(photo.key)

    override suspend fun eraseOld() = kept.first().filter { it.isOlderThan(LONGEST_KEPT, clock) }.forEach { erase(it) }

    private companion object {
        val LONGEST_KEPT = 90.days

        /** In bytes, as the server takes it. */
        const val LONGEST_TEXT = 20 * 1024

        /** Beside the picture. */
        fun textFile(key: String) = "$key.txt"

        /** The start of the text in UTF-8, without half a letter at the end. */
        fun String.upTo(bytes: Int): ByteArray {
            val all = encodeToByteArray()
            if (all.size <= bytes) return all
            var end = bytes
            while (all[end].toInt() and 0xC0 == 0x80) end--
            return all.copyOf(end)
        }
    }
}
