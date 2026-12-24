package app.wattlark.attendant.records

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.RecordOutcome
import app.wattlark.attendant.api.RecordsAnswer
import app.wattlark.attendant.api.RecordsRequest
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withTimeoutOrNull
import kotlin.time.Duration.Companion.seconds

/**
 * Sends what waits on the tablet, in the order made (research R1, R2). A record leaves only after the
 * server said that it is stored or held; sent twice, the server knows it by its key.
 */
class Sender(
    private val store: RecordStore,
    private val clock: MadeClock,
    private val cache: ShopCache,
    private val send: suspend (TabletEnrolment, RecordsRequest) -> ApiResult<RecordsAnswer>,
) {
    /** One at a time: the app on screen and the background job may both want to send. */
    private val turn = Mutex()
    private val sooner = Channel<Unit>(Channel.CONFLATED)

    /** Sends each record as soon as it waits, while this runs. */
    suspend fun keepSending(): Nothing {
        var pause = SHORTEST
        while (true) {
            val before = store.records.first { all -> all.any(::isWaiting) }.filter(::isWaiting)
            sendWaiting()
            val left = store.records.first().filter(::isWaiting)
            if (left.isEmpty()) continue
            if (!left.containsAll(before)) pause = SHORTEST
            val found = withTimeoutOrNull(pause) { sooner.receive() } != null
            pause = if (found) SHORTEST else minOf(pause * 2, LONGEST)
        }
    }

    /** The server was found again, so there is no reason to wait longer. */
    fun tryNow() {
        sooner.trySend(Unit)
    }

    /** Tries once, and goes on while the server takes records; true when none waits any more. */
    suspend fun sendWaiting(): Boolean = turn.withLock {
        // The server of an old enrolment may be gone for good; that must not stop the others.
        val enrolments = store.enrolments()
        enrolments.map { enrolment ->
            sendAllOf(enrolment).also { empty -> if (empty && enrolment != enrolments.last()) enrolment.leaves() }
        }.all { it }
    }

    /** An old enrolment is kept only for its records. */
    private suspend fun TabletEnrolment.leaves() = saved { store.forget(this) }

    private suspend fun sendAllOf(enrolment: TabletEnrolment): Boolean {
        while (true) {
            val next = store.records.first().filter { it.enrolmentId == enrolment.id && isWaiting(it) }.take(AT_ONCE)
            if (next.isEmpty()) return true
            if (!sendSome(enrolment, next)) return false
        }
    }

    /** False when none of [records] left the tablet. */
    private suspend fun sendSome(enrolment: TabletEnrolment, records: List<KeptRecord>): Boolean {
        val requests = records.zip(clock.timesOf(records)) { record, time -> record.request(time) }
        val answer = send(enrolment, RecordsRequest(attended = false, requests))
        if (answer !is ApiResult.Ok) return false
        val current = store.enrolments().last().id == enrolment.id
        val results = answer.value.results.associateBy { it.key }
        return records.count { record ->
            val result = results[record.made.key]
            // The cache is of the current enrolment, whose numbers are its own.
            if (result?.result == RecordOutcome.Stored && current) cache.include(record, result.body)
            result != null && result.result != RecordOutcome.Refused && record.leaves()
        } > 0
    }

    private suspend fun KeptRecord.leaves() = saved { store.sent(this) }

    /** False when the tablet is too full even for this; it is tried again with the next sending. */
    private suspend fun saved(write: suspend () -> Unit): Boolean = try {
        write()
        true
    } catch (_: NotSaved) {
        false
    }

    private companion object {
        const val AT_ONCE = 50
        val SHORTEST = 1.seconds
        val LONGEST = 30.seconds

        fun isWaiting(record: KeptRecord) = record.state == RecordState.Waiting
    }
}
