package app.wattlark.attendant.photos

import app.wattlark.attendant.api.NoPhoto
import app.wattlark.attendant.api.SoldPhoto
import kotlin.time.Duration.Companion.days

/** A picture of what is sold, at most 300 KB (021 FR-006); [takenMs] on the tablet's running clock. */
class ServicePhoto(val jpeg: ByteArray, val takenMs: Long) {
    val sha256: String by lazy { sha256Of(jpeg) }
}

/** The photos of one item of the sale on screen, in memory only until the sale is recorded; [noPhoto] says why a required one is missing. */
data class DraftPhotos(val taken: List<ServicePhoto> = emptyList(), val noPhoto: NoPhoto? = null) {
    val areAll: Boolean get() = taken.size >= MOST

    /** The same picture counts once, and no more than all are taken. */
    fun with(photo: ServicePhoto, inPlaceOf: ServicePhoto? = null): DraftPhotos = when {
        taken.any { it.sha256 == photo.sha256 } -> this
        inPlaceOf in taken -> DraftPhotos(taken.map { if (it == inPlaceOf) photo else it })
        areAll -> this
        else -> DraftPhotos(taken + photo)
    }

    fun without(photo: ServicePhoto): DraftPhotos = copy(taken = taken - photo)

    fun withoutCamera(): DraftPhotos = DraftPhotos(noPhoto = NoPhoto.Camera)

    fun sold(nowMs: Long): List<SoldPhoto> = taken.map { SoldPhoto(it.sha256, beforeMs = (nowMs - it.takenMs).coerceIn(0, LONGEST_BEFORE_MS)) }

    private companion object {
        /** Of one item of a sale (021 FR-005). */
        const val MOST = 5
        val LONGEST_BEFORE_MS = 1.days.inWholeMilliseconds
    }
}
