package app.wattlark.attendant.ui.sale

import app.wattlark.attendant.photos.DraftPhotos
import app.wattlark.attendant.photos.ServicePhoto
import app.wattlark.attendant.sale.DraftLine
import app.wattlark.attendant.sale.PhotoPlace
import app.wattlark.attendant.sale.askingItems
import app.wattlark.attendant.sale.joined
import app.wattlark.attendant.sale.photographing
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update

/** What the camera is open for, and what else of the same package is photographed after it. */
data class Photographing(val place: PhotoPlace, val next: List<PhotoPlace> = emptyList(), val replacing: ServicePhoto? = null)

/** The photos of what is sold, in the sale on screen (021 US2). */
class SalePhotos(private val sale: MutableStateFlow<SaleScreenState>, private val elapsedMs: () -> Long) {
    /** One more photo there. */
    fun open(place: PhotoPlace) = unlessBusy { copy(photographing = Photographing(place)) }

    /** [photo] stays until the new one is taken. */
    fun again(place: PhotoPlace, photo: ServicePhoto) = unlessBusy { copy(photographing = Photographing(place, replacing = photo)) }

    fun taken(jpeg: ByteArray) {
        val photo = ServicePhoto(jpeg, elapsedMs())
        unlessBusy {
            val turn = photographing?.takeIf { canTakePhoto } ?: return@unlessBusy this
            changing(turn.place) { with(photo, inPlaceOf = turn.replacing) }.copy(photographing = turn.copy(replacing = null))
        }
    }

    fun remove(place: PhotoPlace, photo: ServicePhoto) = unlessBusy { changing(place) { without(photo) } }

    /** Done, or Skip where a photo is not required: to the next item of the package, or back to the sale. */
    fun goOn() = unlessBusy { if (photographed?.lacksPhoto == true) this else afterThis() }

    /** The owner sees that a required photo is missing for this reason. */
    fun cameraDoesNotWork() = unlessBusy {
        val item = photographed?.takeIf { it.lacksPhoto } ?: return@unlessBusy this
        changing(item.place) { withoutCamera() }.afterThis()
    }

    /** The line stays, and says what it still needs. */
    fun back() = unlessBusy { photographing?.let { withoutCamera(it.place.lineId) } ?: this }

    private fun unlessBusy(change: SaleScreenState.() -> SaleScreenState) = sale.update { if (it.busy) it else it.change() }
}

/** Opens the camera for each item of [line] that asks for a photo, one after the other. */
internal fun SaleScreenState.photographing(line: DraftLine): SaleScreenState {
    val places = line.askingItems.filter { it.asksPhoto }.map { it.place }
    return if (places.isEmpty()) this else copy(photographing = Photographing(places.first(), places.drop(1)))
}

private fun SaleScreenState.changing(place: PhotoPlace, change: DraftPhotos.() -> DraftPhotos): SaleScreenState {
    val changed = copy(lines = lines.map { if (it.id == place.lineId) it.photographing(place, change) else it })
    return if (problem is SaleProblem.PhotoNeeded) changed.copy(problem = null) else changed
}

private fun SaleScreenState.afterThis(): SaleScreenState {
    val turn = photographing ?: return this
    return if (turn.next.isEmpty()) withoutCamera(turn.place.lineId) else copy(photographing = Photographing(turn.next.first(), turn.next.drop(1)))
}

/** The prices, which stood still under the camera, are those of now again. */
private fun SaleScreenState.withoutCamera(lineId: Int) = copy(photographing = null).withLines(lines.joined(lineId)).withPricesOfNow()
