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
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlin.time.Duration.Companion.minutes

/** One kind of photo, and how the server is given one. */
class SentPhotos(val photos: UnsentPhotos, val send: suspend (TabletEnrolment, String, ByteArray) -> ApiResult<Unit>)

/**
 * Sends the photos of receipts and services, one at a time and only while no record of their enrolment is left, so
 * that a picture never holds back a sale (015 research R12).
 */
class PhotoSender(
    private val records: RecordStore,
    private val kinds: List<SentPhotos>,
) {
    /** One at a time: the app on screen and the background job may both want to send. */
    private val turn = Mutex()
    private val pause = RetryPause(LONGEST_PAUSE)

    private data class Waiting(val kind: SentPhotos, val photo: KeptPhoto)

    /** In the order of their kinds. */
    private val waiting = combine(kinds.map { kind -> kind.photos.kept.map { all -> all.map { Waiting(kind, it) } } }) { it.toList().flatten() }

    private val ready = combine(records.records, waiting) { records, waiting ->
        val busy = records.map { it.enrolmentId }.toSet()
        waiting.filter { it.photo.enrolmentId !in busy }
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
        kinds.forEach { it.photos.eraseOld() }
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
        val tried = mutableSetOf<Waiting>()
        while (true) {
            val next = ready.first().find { it.photo.enrolmentId == enrolment.id && it !in tried } ?: return
            tried += next
            when (fateOf(next, enrolment)) {
                Fate.Erased -> next.kind.photos.erase(next.photo)
                Fate.Later -> Unit
                Fate.NoAnswer -> return
            }
        }
    }

    private suspend fun fateOf(waiting: Waiting, enrolment: TabletEnrolment): Fate {
        val (kind, photo) = waiting
        val jpeg = try {
            kind.photos.read(photo) ?: return Fate.Erased
        } catch (_: IOException) {
            return Fate.Later
        }
        return when (val answer = kind.send(enrolment, photo.key, jpeg)) {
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
