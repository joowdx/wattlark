package app.wattlark.attendant.photos

import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.NoPhoto
import app.wattlark.attendant.api.SoldPhoto
import kotlin.time.Duration.Companion.days

/** A picture of what is sold, at most 300 KB (021 FR-006); [takenMs] on the tablet's running clock. */
class ServicePhoto(val jpeg: ByteArray, val takenMs: Long) {
    val sha256: String by lazy { sha256Of(jpeg) }

    /** How long before [nowMs] it was taken. */
    fun beforeMs(nowMs: Long): Long = (nowMs - takenMs).coerceIn(0, LONGEST_BEFORE_MS)

    private companion object {
        val LONGEST_BEFORE_MS = 1.days.inWholeMilliseconds
    }
}

/** Of one single item (021 FR-005). */
const val MOST_PHOTOS = 5

/** The photos of one single item of the sale on screen, in memory only until the sale is recorded. */
data class DraftPhotos(val taken: List<ServicePhoto> = emptyList()) {
    val areAll: Boolean get() = taken.size >= MOST_PHOTOS

    /** The same picture counts once, and no more than all are taken. */
    fun with(photo: ServicePhoto, inPlaceOf: ServicePhoto? = null): DraftPhotos = when {
        taken.any { it.sha256 == photo.sha256 } -> this
        inPlaceOf in taken -> DraftPhotos(taken.map { if (it == inPlaceOf) photo else it })
        areAll -> this
        else -> DraftPhotos(taken + photo)
    }

    fun without(photo: ServicePhoto): DraftPhotos = DraftPhotos(taken - photo)
}

/**
 * The photos of a line of the sale, or of an item in its packages, by the number of the single item from 1.
 * [noPhoto] says why a required one is missing, for each that has none.
 */
data class NumberedPhotos(private val items: List<DraftPhotos> = emptyList(), val noPhoto: NoPhoto? = null) {
    operator fun get(piece: Int): DraftPhotos = items.getOrElse(piece - 1) { DraftPhotos() }

    /** A camera that works leaves no reason for the others. */
    fun with(piece: Int, photo: ServicePhoto, inPlaceOf: ServicePhoto? = null): NumberedPhotos =
        changing(piece) { with(photo, inPlaceOf) }.copy(noPhoto = null)

    fun without(piece: Int, photo: ServicePhoto): NumberedPhotos = changing(piece) { without(photo) }

    /** Those after [pieces] move up. */
    fun withoutItems(pieces: IntRange): NumberedPhotos = copy(items = items.filterIndexed { at, _ -> at + 1 !in pieces })

    /** Only of the single items that one is [asked] of, and a reason only while one of the [items] needs it. */
    fun asked(items: Int, asked: (piece: Int) -> Asks): NumberedPhotos = NumberedPhotos(
        this.items.mapIndexed { at, photos -> if (asked(at + 1) == Asks.No) DraftPhotos() else photos },
        noPhoto.takeIf { (1..items).any { asked(it) == Asks.Required } },
    )

    fun ofFirst(items: Int): NumberedPhotos = NumberedPhotos(this.items.take(items), reasonFor(items))

    /** The photos of [other] come [after] so many single items. */
    fun followedBy(other: NumberedPhotos, after: Int): NumberedPhotos =
        NumberedPhotos(first(after) + other.items, noPhoto ?: other.noPhoto)

    fun withoutCamera(): NumberedPhotos = copy(noPhoto = NoPhoto.Camera)

    /** None when each of so many [items] has a photo. */
    fun reasonFor(items: Int): NoPhoto? = noPhoto.takeIf { (1..items).any { this[it].taken.isEmpty() } }

    fun sold(nowMs: Long): List<SoldPhoto> = items.flatMapIndexed { at, photos ->
        photos.taken.map { SoldPhoto(at + 1, it.sha256, beforeMs = it.beforeMs(nowMs)) }
    }

    private fun changing(piece: Int, change: DraftPhotos.() -> DraftPhotos): NumberedPhotos =
        copy(items = first(maxOf(piece, items.size)).mapIndexed { at, photos -> if (at == piece - 1) photos.change() else photos })

    private fun first(count: Int) = List(count) { this[it + 1] }
}
