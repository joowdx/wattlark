package app.wattlark.attendant.photos

import kotlinx.coroutines.flow.Flow

/** A receipt's photo that the server does not have yet, named by the [key] of its sale's record. */
data class KeptPhoto(val key: String, val enrolmentId: Long, val sha256: String, val boot: Int, val elapsedMs: Long)

/** Which photos are kept. One comes with its sale's record, in one write, and stays after the record left. */
interface PhotoList {
    /** In the order made, and again after each change. */
    val photos: Flow<List<KeptPhoto>>

    suspend fun drop(key: String)
}
