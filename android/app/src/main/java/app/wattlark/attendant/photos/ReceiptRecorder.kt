package app.wattlark.attendant.photos

import app.wattlark.attendant.api.ReferenceSource
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.Recorded
import app.wattlark.attendant.records.Seller
import app.wattlark.attendant.records.isOnRecord
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.async

/**
 * What came of money that has photos; with [photoLost] there was no room for the picture of its receipt and it is
 * recorded without, with [servicePhotosLost] the same of the photos of what was sold.
 */
data class RecordedWithPhoto(val result: Recorded, val photoLost: Boolean, val servicePhotosLost: Boolean = false)

/** Records money with its receipt's photo. The picture is written first, so a listed photo always has its file. */
class ReceiptRecorder(
    private val photos: PhotoStore,
    private val scope: CoroutineScope,
    private val record: suspend (Seller, Entry, String) -> Recorded,
) {
    /** Goes on to its end when the caller, a screen, is closed. */
    suspend fun record(seller: Seller, money: Entry, photo: ReceiptPhoto, key: String): RecordedWithPhoto = scope.async {
        val kept = photos.keep(key, photo)
        val result = record(seller, if (kept) money else money.withoutPhoto(), key)
        if (kept && !result.isOnRecord) photos.erase(key)
        RecordedWithPhoto(result, photoLost = !kept)
    }.await()

    /** A number counts as read only beside its photo. */
    private fun Entry.withoutPhoto(): Entry = when (this) {
        is Entry.SaleMade -> copy(paid = paid.withoutPhoto())
        is Entry.AddedToOrder -> copy(paid = paid.withoutPhoto())
        is Entry.OrderPaid -> copy(paid = paid.withoutPhoto())
        else -> this
    }

    private fun Paid.withoutPhoto(): Paid = when (this) {
        Paid.Cash, Paid.Later -> this
        is Paid.By -> copy(reference = reference?.copy(source = ReferenceSource.Typed, read = null), photo = null)
    }
}
