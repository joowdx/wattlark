package app.wattlark.attendant.photos

import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.NoPhoto
import app.wattlark.attendant.api.SoldPhoto
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Recorded
import app.wattlark.attendant.records.isOnRecord
import app.wattlark.attendant.records.newRecordKey
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.async

/** Records a sale with the photos of what is sold. They are written first, and never keep the sale itself from a full tablet (021 FR-016). */
class ServicePhotoRecorder(private val photos: ServicePhotoStore, private val scope: CoroutineScope) {
    /** Goes on to its end when the caller, a screen, is closed. */
    suspend fun record(
        sale: Entry.SaleMade,
        taken: List<ServicePhoto>,
        record: suspend (Entry.SaleMade, String) -> RecordedWithPhoto,
    ): RecordedWithPhoto = scope.async {
        val key = newRecordKey()
        val withPhotos = if (photos.keep(key, taken)) record(sale, key) else null
        if (withPhotos != null && withPhotos.result.isOnRecord) return@async withPhotos
        photos.forget(key, taken)
        if (withPhotos != null && withPhotos.result != Recorded.Full) return@async withPhotos
        record(sale.withoutPhotos(), key).copy(servicePhotosLost = true)
    }.await()

    private fun Entry.SaleMade.withoutPhotos() = copy(
        lines = lines.map { line ->
            line.copy(
                photos = emptyList(),
                noPhoto = line.noPhoto ?: spaceFor(line.asksPhoto, line.photos),
                parts = line.parts.map { it.copy(photos = emptyList(), noPhoto = it.noPhoto ?: spaceFor(it.asksPhoto, it.photos)) },
                addOns = if (line.asksPhoto == Asks.Required) line.addOns else line.addOns.map { it.withoutPhotoOf(line) },
            )
        },
    )

    private fun Entry.SaleMade.AddOn.withoutPhotoOf(line: Entry.SaleMade.Line) =
        copy(noPhoto = noPhoto ?: spaceFor(asksPhoto, line.photos.filter { it.piece == piece }))

    private fun spaceFor(asks: Asks, lost: List<SoldPhoto>) = NoPhoto.Space.takeIf { asks == Asks.Required && lost.isNotEmpty() }
}
