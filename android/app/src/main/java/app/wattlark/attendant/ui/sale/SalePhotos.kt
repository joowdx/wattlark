package app.wattlark.attendant.ui.sale

import app.wattlark.attendant.R
import app.wattlark.attendant.photos.NumberedPhotos
import app.wattlark.attendant.photos.ServicePhoto
import app.wattlark.attendant.sale.PhotoPlace
import app.wattlark.attendant.sale.photographing
import app.wattlark.attendant.ui.camera.InCamera
import app.wattlark.attendant.ui.camera.PhotoTaking
import app.wattlark.attendant.ui.camera.WithoutPhoto
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update

/** The single item that the camera is open for, and those that came in the same package and are photographed after it. */
data class Photographing(val place: PhotoPlace, val next: List<PhotoPlace> = emptyList(), val replacing: ServicePhoto? = null)

/** What the camera over the sale shows. */
val SaleScreenState.inCamera: InCamera?
    get() = photographed?.let {
        InCamera(
            it.label,
            it.photos.taken,
            canTakePhoto,
            R.string.service_photo_back,
            another = photographing?.next.orEmpty().isNotEmpty(),
            without = if (it.waitsForPhoto) WithoutPhoto.CameraDoesNotWork else WithoutPhoto.Skip,
        )
    }

/** The photos of what is sold, in the sale on screen (021 US2). */
class SalePhotos(private val sale: MutableStateFlow<SaleScreenState>, private val elapsedMs: () -> Long) : PhotoTaking {
    /** One more photo there. */
    fun open(place: PhotoPlace) = camera(Photographing(place))

    /** [photo] stays until the new one is taken. */
    fun again(place: PhotoPlace, photo: ServicePhoto) = camera(Photographing(place, replacing = photo))

    override fun taken(jpeg: ByteArray) {
        val photo = ServicePhoto(jpeg, elapsedMs())
        unlessBusy {
            val turn = photographing?.takeIf { canTakePhoto } ?: return@unlessBusy this
            changing(turn.place) { with(turn.place.piece, photo, inPlaceOf = turn.replacing) }.copy(photographing = turn.copy(replacing = null))
        }
    }

    fun remove(place: PhotoPlace, photo: ServicePhoto) = unlessBusy { changing(place) { without(place.piece, photo) } }

    /** Done, or Skip where a photo is not required: to the next item of the package, or back to the sale. */
    override fun goOn() = unlessBusy { if (photographed?.waitsForPhoto == true) this else afterThis() }

    /** The owner sees that required photos are missing for this reason, which stands for all of the same item: none of them is asked for next. */
    override fun cameraDoesNotWork() = unlessBusy {
        val item = photographed?.takeIf { it.waitsForPhoto } ?: return@unlessBusy this
        val next = photographing?.next.orEmpty().filterNot { it.part == item.place.part }
        changing(item.place) { withoutCamera() }.copy(photographing = Photographing(item.place, next)).afterThis()
    }

    /** The line stays, and says what it still needs. */
    override fun back() = unlessBusy { if (photographing == null) this else withoutCamera() }

    /** A photo that is taken now would go with Undo, so that is over. */
    private fun camera(turn: Photographing) = unlessBusy { copy(photographing = turn, removed = null) }

    private fun unlessBusy(change: SaleScreenState.() -> SaleScreenState) = sale.update { if (it.busy) it else it.change() }
}

private fun SaleScreenState.changing(place: PhotoPlace, change: NumberedPhotos.() -> NumberedPhotos): SaleScreenState {
    val changed = withLines(lines.map { if (it.id == place.lineId) it.photographing(place, change) else it })
    return if (problem is SaleProblem.PhotoNeeded) changed.copy(problem = null) else changed
}

private fun SaleScreenState.afterThis(): SaleScreenState {
    val turn = photographing ?: return this
    return if (turn.next.isEmpty()) withoutCamera() else copy(photographing = Photographing(turn.next.first(), turn.next.drop(1)))
}

/** The prices, which stood still under the camera, are those of now again. */
private fun SaleScreenState.withoutCamera() = copy(photographing = null).withPricesOfNow()
