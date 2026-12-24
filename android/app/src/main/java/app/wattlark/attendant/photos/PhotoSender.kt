package app.wattlark.attendant.photos

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.records.NotSaved
import app.wattlark.attendant.records.RecordStore
import app.wattlark.attendant.records.RetryPause
import app.wattlark.attendant.records.TabletEnrolment
import java.io.IOException
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlin.time.Duration.Companion.minutes

/**
 * Sends the photos of receipts, one at a time and only while no record of their enrolment is left, so
 * that a picture never holds back a sale (015 research R12).
 */
class PhotoSender(
    private val records: RecordStore,
    private val photos: PhotoStore,
    private val send: suspend (TabletEnrolment, String, ByteArray) -> ApiResult<Unit>,
) {
    /** One at a time: the app on screen and the background job may both want to send. */
    private val turn = Mutex()
    private val pause = RetryPause(LONGEST_PAUSE)

    private val ready = combine(records.records, photos.kept) { records, photos ->
        val busy = records.map { it.enrolmentId }.toSet()
        photos.filter { it.enrolmentId !in busy }
    }

    /** Sends each photo as soon as its sale is gone, while this runs. */
    suspend fun keepSending(): Nothing {
        while (true) {
            val before = ready.first { it.isNotEmpty() }
            sendWaiting()
            val left = ready.first()
            if (left.isEmpty()) continue
            if (!left.containsAll(before)) pause.startAgain()
            pause.pass()
        }
    }

    fun tryNow() = pause.end()

    /** Tries each photo once, after erasing those that are too old. */
    suspend fun sendWaiting() = turn.withLock {
        photos.eraseOld()
        val enrolments = records.enrolments()
        enrolments.forEach { sendAllOf(it) }
        enrolments.dropLast(1).forEach { forget(it) }
    }

    /** An old enrolment is kept only for what it still has to send. */
    private suspend fun forget(old: TabletEnrolment) = try {
        records.forget(old)
    } catch (_: NotSaved) {
        false
    }

    private suspend fun sendAllOf(enrolment: TabletEnrolment) {
        val tried = mutableSetOf<String>()
        while (true) {
            val next = ready.first().find { it.enrolmentId == enrolment.id && it.key !in tried } ?: return
            tried += next.key
            when (fateOf(next, enrolment)) {
                Fate.Erased -> photos.erase(next.key)
                Fate.Later -> Unit
                Fate.NoAnswer -> return
            }
        }
    }

    private suspend fun fateOf(photo: KeptPhoto, enrolment: TabletEnrolment): Fate {
        val jpeg = try {
            photos.read(photo.key) ?: return Fate.Erased
        } catch (_: IOException) {
            return Fate.Later
        }
        return when (val answer = send(enrolment, photo.key, jpeg)) {
            is ApiResult.Ok -> Fate.Erased
            is ApiResult.Refused -> when (answer.code) {
                ErrorCode.PhotoDiffers, ErrorCode.NotNeeded -> Fate.Erased
                ErrorCode.SaleUnknown -> Fate.Later
                else -> Fate.NoAnswer
            }
            else -> Fate.NoAnswer
        }
    }

    private enum class Fate {
        /** The server has it or never wants it. */
        Erased,

        /** Its sale is not stored yet, for example held for the owner; or the picture cannot be read now. */
        Later,

        /** The next photo would do no better. */
        NoAnswer,
    }

    private companion object {
        val LONGEST_PAUSE = 5.minutes
    }
}
