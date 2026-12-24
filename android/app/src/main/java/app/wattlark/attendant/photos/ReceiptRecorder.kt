package app.wattlark.attendant.photos

import app.wattlark.attendant.api.ReferenceSource
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.Recorded
import app.wattlark.attendant.records.Seller
import app.wattlark.attendant.records.newRecordKey
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.async

/** What came of a sale with a photo; without [photoKept] there was no room for the picture and the sale has none. */
data class RecordedWithPhoto(val sale: Recorded, val photoKept: Boolean)

/** Records a sale with its receipt's photo. The picture is written first, so a listed photo always has its file. */
class ReceiptRecorder(
    private val photos: PhotoStore,
    private val scope: CoroutineScope,
    private val record: suspend (Seller, Entry, String) -> Recorded,
) {
    /** Goes on to its end when the caller, a screen, is closed. */
    suspend fun record(seller: Seller, sale: Entry.SaleMade, photo: ReceiptPhoto): RecordedWithPhoto = scope.async {
        val key = newRecordKey()
        val kept = photos.keep(key, photo)
        val result = record(seller, if (kept) sale else sale.withoutPhoto(), key)
        if (kept && !result.isOnRecord) photos.erase(key)
        RecordedWithPhoto(result, kept)
    }.await()

    private val Recorded.isOnRecord get() = this is Recorded.Stored || this == Recorded.Kept

    /** A number counts as read only beside its photo. */
    private fun Entry.SaleMade.withoutPhoto(): Entry.SaleMade = when (val by = paid) {
        Paid.Cash, Paid.Later -> this
        is Paid.By -> copy(paid = by.copy(reference = by.reference?.copy(source = ReferenceSource.Typed, read = null), photo = null))
    }
}
