package app.wattlark.attendant.photos

import app.wattlark.attendant.records.MadeClock
import java.io.IOException
import kotlinx.coroutines.flow.Flow
import kotlin.time.Duration

/** A photo that the server does not have yet, named by the [key] of its record; a sale can have several of its services. */
data class KeptPhoto(val key: String, val enrolmentId: Long, val sha256: String, val boot: Int, val elapsedMs: Long)

/** Which photos of receipts are kept. One comes with its sale's record, in one write, and stays after the record left. */
interface PhotoList {
    /** In the order made, and again after each change. */
    val photos: Flow<List<KeptPhoto>>

    suspend fun drop(key: String)
}

/** One of a service; [ofOrder] when its sale made an order. */
data class KeptServicePhoto(val photo: KeptPhoto, val ofOrder: Boolean)

/** As [PhotoList], for the photos of services (021). */
interface ServicePhotoList {
    val servicePhotos: Flow<List<KeptServicePhoto>>

    suspend fun dropServicePhoto(photo: KeptPhoto)
}

/** The tablet's copies of one kind of photo, each until the server has it. */
interface UnsentPhotos {
    val kept: Flow<List<KeptPhoto>>

    /** Null when it is gone for good; an [IOException] when it cannot be read now. */
    suspend fun read(photo: KeptPhoto): ByteArray?

    suspend fun erase(photo: KeptPhoto)

    suspend fun eraseOld()
}

internal suspend fun KeptPhoto.isOlderThan(age: Duration, clock: MadeClock) =
    clock.at(elapsedMs, boot).ms < clock.now().ms - age.inWholeMilliseconds
