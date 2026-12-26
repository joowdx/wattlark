package app.wattlark.attendant.records

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.RecordOutcome
import app.wattlark.attendant.api.RecordRequest
import app.wattlark.attendant.api.RecordResult
import app.wattlark.attendant.api.RecordsAnswer
import app.wattlark.attendant.api.RecordsRequest
import app.wattlark.attendant.api.refusalOf
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.async
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.json.JsonObject

/** What came of recording something while the attendant looks on. */
sealed interface Recorded {
    /** The server has it; [body] is its answer for the kind. */
    data class Stored(val body: JsonObject) : Recorded

    /** On the tablet, and sent by itself later. */
    data object Kept : Recorded

    /** The server said no. Nothing is kept. */
    data class Refused(val why: ApiResult.Refused) : Recorded

    /** The tablet has no room. Nothing is kept. */
    data object Full : Recorded
}

val Recorded.isOnRecord: Boolean get() = this is Recorded.Stored || this == Recorded.Kept

/**
 * The one way to record anything (research R1): on the tablet first, then to the server. Only a clear
 * refusal gives a record back; without an answer it waits on the tablet.
 */
class Recorder(
    private val store: RecordStore,
    private val tablet: TabletClock,
    private val clock: MadeClock,
    private val cache: ShopCache,
    private val scope: CoroutineScope,
    private val serverIsAway: () -> Boolean,
    private val send: suspend (RecordsRequest) -> ApiResult<RecordsAnswer>,
) {
    /** One at a time: a refused record can only be given back while it is the newest. */
    private val turn = Mutex()

    /** Goes on to its end when the caller, a screen, is closed. */
    suspend fun record(seller: Seller, entry: Entry, key: String = newRecordKey()): Recorded = scope.async {
        turn.withLock {
            try {
                keepAndAsk(entry.madeBy(seller, tablet, key), entry.photo?.sha256, entry.servicePhotos)
            } catch (_: NotSaved) {
                Recorded.Full
            }
        }
    }.await()

    private suspend fun keepAndAsk(made: NewRecord, photo: String?, servicePhotos: SoldPhotos?): Recorded {
        val enrolment = store.enrolments().last()
        if (serverIsAway() || store.records.first().any { it.enrolmentId == enrolment.id }) {
            store.add(enrolment, made, RecordState.Waiting, photo, servicePhotos)
            return Recorded.Kept
        }
        val record = store.add(enrolment, made, RecordState.Asking, photo, servicePhotos)
        val result = answerFor(record)
        return when (result?.result) {
            RecordOutcome.Stored -> {
                cache.include(record, result.body)
                record.leaves()
                Recorded.Stored(result.body)
            }
            RecordOutcome.Held -> {
                cache.held(record)
                record.leaves()
                Recorded.Kept
            }
            RecordOutcome.Refused -> if (record.isTakenBack()) {
                cache.correct(result.body)
                Recorded.Refused(refusalOf(REFUSED, result.body))
            } else {
                record.waits()
            }
            null -> record.waits()
        }
    }

    /** Null when nothing says whether the server has the record. */
    private suspend fun answerFor(record: KeptRecord): RecordResult? {
        val time = clock.timesOf(listOf(record)).single()
        val request = RecordsRequest(attended = true, listOf(record.request(time)))
        return when (val answer = withTimeoutOrNull(LIMIT) { send(request) }) {
            is ApiResult.Ok -> answer.value.results.find { it.key == record.made.key }
            is ApiResult.Refused -> if (answer.status in 400..499) {
                RecordResult(record.seq, record.made.key, RecordOutcome.Refused, answer.body ?: JsonObject(emptyMap()))
            } else {
                null
            }
            else -> null
        }
    }

    private suspend fun KeptRecord.isTakenBack(): Boolean = try {
        store.takeBack(this)
    } catch (_: NotSaved) {
        false
    }

    private suspend fun KeptRecord.waits(): Recorded {
        ifThereIsRoom { store.letWait(this) }
        return Recorded.Kept
    }

    /** A record that cannot be removed is sent once more, and the server knows it by its key. */
    private suspend fun KeptRecord.leaves() = ifThereIsRoom { store.sent(this) }

    private companion object {
        val LIMIT = 3.seconds
        const val REFUSED = 422
    }
}

fun KeptRecord.request(time: MadeTime) = RecordRequest(
    seq = seq,
    key = made.key,
    kind = made.kind,
    signInId = made.signInId,
    attendant = made.attendant.id,
    madeMs = time.ms,
    timeCertain = time.certain,
    data = entry()?.data() ?: JsonObject(emptyMap()),
    name = entry()?.customer,
)
