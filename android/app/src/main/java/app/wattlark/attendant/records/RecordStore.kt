package app.wattlark.attendant.records

import app.wattlark.attendant.api.RecordKind
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.device.ServerAddress
import kotlinx.coroutines.flow.Flow
import java.io.IOException

enum class RecordState {
    /** The attendant waits for the server's answer; a refusal takes the record back. */
    Asking,

    /** It is sent by itself, and the server cannot refuse it any more. */
    Waiting,
}

/** What was recorded, by whom and when; [content] is JSON that only the recorder and the lists read. */
data class NewRecord(
    val key: String,
    val kind: RecordKind,
    val signInId: String,
    val attendant: Ref,
    val boot: Int,
    val elapsedMs: Long,
    val content: String,
)

data class KeptRecord(val enrolmentId: Long, val seq: Long, val state: RecordState, val made: NewRecord)

/** The photos of a sale's services by their hashes (021): the same picture on two lines is one; [ofOrder] when the sale made an order. */
data class SoldPhotos(val sha256s: Set<String>, val ofOrder: Boolean)

/** One enrolment of this tablet. An old one stays until its records are sent. */
data class TabletEnrolment(
    val id: Long,
    val phoneId: String,
    val token: String,
    val shop: Ref,
    val server: ServerAddress,
)

/** The server's time at one moment of the tablet's running clock, for one start of the tablet. */
data class BootClock(val boot: Int, val serverMs: Long, val elapsedMs: Long)

/** An answer of the server; [through] is the last record of this tablet that it includes. */
data class Cached(val json: String, val through: Long, val receivedMs: Long)

/** The tablet could not write, normally because it is full. Nothing of the record is kept. */
class NotSaved(cause: Throwable?) : IOException("Not saved on this tablet", cause)

/**
 * What this tablet keeps until the server has it (013 data-model.md "shop.db"). A write that returned
 * is on the disk; one that could not be made throws [NotSaved].
 */
interface RecordStore {
    /** Every record that is still here, in the order made, and again after each change. */
    val records: Flow<List<KeptRecord>>

    suspend fun enrol(phoneId: String, token: String, shop: Ref, server: ServerAddress): TabletEnrolment

    suspend fun enrolments(): List<TabletEnrolment>

    /** False, and nothing is removed, while the enrolment has records or photos. */
    suspend fun forget(enrolment: TabletEnrolment): Boolean

    /** Keeps [record] under the enrolment's next number, and lists the [photo] of its receipt by the hash (015) and those of its services. */
    suspend fun add(
        enrolment: TabletEnrolment,
        record: NewRecord,
        state: RecordState,
        photo: String? = null,
        servicePhotos: SoldPhotos? = null,
    ): KeptRecord

    suspend fun letWait(record: KeptRecord)

    /** Removes a refused record and its photos, and frees its number; false unless it is the last one and was asked for. */
    suspend fun takeBack(record: KeptRecord): Boolean

    /** The server has [record], stored or held. */
    suspend fun sent(record: KeptRecord)

    suspend fun clocks(): List<BootClock>

    suspend fun keepClock(clock: BootClock)

    suspend fun cached(name: String): Cached?

    suspend fun keep(name: String, answer: Cached)

    suspend fun dropCached(name: String)

    suspend fun clearCache()
}
