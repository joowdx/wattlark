package app.wattlark.attendant.photos

import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Recorded
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.isOnRecord
import app.wattlark.attendant.records.newRecordKey
import app.wattlark.attendant.sale.SoldPlace
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.async

/** Changes the photos of a recorded order one at a time, each as a record of its own (021 AS4-13). The new picture is written first. */
class PhotoChanges(
    private val photos: ServicePhotoStore,
    private val scope: CoroutineScope,
    private val elapsedMs: () -> Long,
    private val record: suspend (Entry.PhotoChanged, key: String) -> Recorded,
) {
    /** [removes] is the fingerprint of the photo that goes. Goes on to its end when the caller, a screen, is closed. */
    suspend fun change(order: Which, place: SoldPlace, removes: String? = null, adds: ServicePhoto? = null): Recorded = scope.async {
        val key = newRecordKey()
        val taken = listOfNotNull(adds)
        if (!photos.keep(key, taken)) return@async Recorded.Full
        val added = adds?.let { Entry.PhotoChanged.AddedPhoto(it.sha256, it.beforeMs(elapsedMs())) }
        record(Entry.PhotoChanged(order, place, removes, added), key).also { if (!it.isOnRecord) photos.forget(key, taken) }
    }.await()
}
