package app.wattlark.attendant.ui.queue

import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.R
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.ItemPhoto
import app.wattlark.attendant.photos.DraftPhotos
import app.wattlark.attendant.photos.MOST_PHOTOS
import app.wattlark.attendant.photos.ServicePhoto
import app.wattlark.attendant.photos.ShownPhotos
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.records.Recorded
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.isOnRecord
import app.wattlark.attendant.sale.SoldOne
import app.wattlark.attendant.sale.SoldPlace
import app.wattlark.attendant.ui.camera.InCamera
import app.wattlark.attendant.ui.camera.PhotoTaking
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

/** One single item of an order, whose photos the camera takes; the first takes the place of [replacing]. */
data class OrderCamera(val order: Which, val place: SoldPlace, val label: String, val standing: Int, val replacing: ItemPhoto?, val taken: DraftPhotos = DraftPhotos()) {
    val canTake: Boolean get() = standing - (if (replacing == null) 0 else 1) + taken.taken.size < MOST_PHOTOS
}

/** Why the photos at [place] did not change. */
data class OrderPhotoProblem(val place: SoldPlace, val why: Why) {
    sealed interface Why {
        /** The work has started. */
        data object Closed : Why

        data object ChangedElsewhere : Why

        data object AreAll : Why

        data object Needed : Why

        data object TabletFull : Why

        data class Refused(val message: String?) : Why
    }
}

data class OrderPhotosState(val camera: OrderCamera? = null, val problem: OrderPhotoProblem? = null, val busy: Boolean = false) {
    val inCamera: InCamera? get() = camera?.let { InCamera(it.label, it.taken.taken, it.canTake, R.string.order_photo_back) }
}

/** The photos of the opened order: they can change until its work starts (021 AS4-13 to AS4-16). */
class OrderPhotos(private val container: AppContainer, private val scope: CoroutineScope) : PhotoTaking {
    private val _state = MutableStateFlow(OrderPhotosState())
    val state: StateFlow<OrderPhotosState> = _state.asStateFlow()
    val shown: ShownPhotos = container.shownPhotos

    /** One more of [one], or one in the place of [replacing]. */
    fun take(order: ShownOrder, one: SoldOne, replacing: ItemPhoto? = null) {
        val place = one.place ?: return
        _state.update { if (it.busy) it else it.copy(camera = OrderCamera(order.which, place, one.label, one.photos.size, replacing), problem = null) }
    }

    fun remove(order: ShownOrder, one: SoldOne, photo: ItemPhoto) {
        val place = one.place ?: return
        changing(place) { container.photoChanges.change(order.which, place, removes = photo.sha256) }
    }

    override fun taken(jpeg: ByteArray) {
        val photo = ServicePhoto(jpeg, container.tablet.elapsedMs())
        _state.update { state -> state.copy(camera = state.camera?.run { if (canTake) copy(taken = taken.with(photo)) else this }) }
    }

    /** Each photo is a change of its own; after one that is refused the others are not tried. */
    override fun goOn() {
        val camera = _state.value.camera ?: return
        changing(camera.place) {
            var result: Recorded = Recorded.Kept
            for ((at, photo) in camera.taken.taken.withIndex()) {
                result = container.photoChanges.change(camera.order, camera.place, camera.replacing?.sha256.takeIf { at == 0 }, photo)
                if (!result.isOnRecord) break
            }
            result
        }
    }

    override fun cameraDoesNotWork() = back()

    override fun back() = _state.update { it.copy(camera = null) }

    fun forgetProblem() = _state.update { it.copy(problem = null) }

    private fun changing(place: SoldPlace, change: suspend () -> Recorded) {
        if (_state.value.busy) return
        _state.update { OrderPhotosState(busy = true) }
        scope.launch {
            val problem = change().problem?.let { OrderPhotoProblem(place, it) }
            _state.update { it.copy(problem = problem, busy = false) }
        }
    }
}

private val Recorded.problem: OrderPhotoProblem.Why?
    get() = when (this) {
        is Recorded.Stored, Recorded.Kept -> null
        Recorded.Full -> OrderPhotoProblem.Why.TabletFull
        is Recorded.Refused -> when (why.code) {
            ErrorCode.PhotosLocked -> OrderPhotoProblem.Why.Closed
            ErrorCode.PhotoChanged -> OrderPhotoProblem.Why.ChangedElsewhere
            ErrorCode.PhotosFull -> OrderPhotoProblem.Why.AreAll
            ErrorCode.PhotoNeeded -> OrderPhotoProblem.Why.Needed
            else -> OrderPhotoProblem.Why.Refused(why.errors.values.flatten().firstOrNull() ?: why.message)
        }
    }
