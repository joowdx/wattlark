package app.wattlark.attendant.ui.shift

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.AttendantApi
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.LaterPayment
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.ShiftClosing
import app.wattlark.attendant.api.ShiftSummary
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.api.UnpaidOrder
import app.wattlark.attendant.photos.ShownPhotos
import app.wattlark.attendant.queue.ShownOrders
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Holder
import app.wattlark.attendant.records.Recorded
import app.wattlark.attendant.records.ShownShift
import app.wattlark.attendant.ui.components.parseMoney
import app.wattlark.attendant.ui.theme.PriceListPictures
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.serialization.json.decodeFromJsonElement
import okhttp3.ResponseBody
import retrofit2.Response

/** What the counter shows after sign-in: the attendant's own shift, or the offer to open one. */
sealed interface ShiftView {
    data object Loading : ShiftView

    /** This tablet has never had an answer from the shop server. */
    data object Unreachable : ShiftView
    data object NoShift : ShiftView
    data class Open(val shown: ShownShift) : ShiftView

    /** [kept] when the figures are the tablet's own and the closing still has to be sent. */
    data class Closed(val closing: ShiftClosing, val kept: Boolean) : ShiftView
}

sealed interface ShiftProblem {
    data object BadAmount : ShiftProblem

    /** Nothing was kept; what was typed stays. */
    data object TabletFull : ShiftProblem

    /** Known to be open in the shop, by [name]. */
    data class OthersShift(val name: String) : ShiftProblem

    /** `shift_open` (it names the attendant), `void_live`, ...: the server's own words. */
    data class Refused(val message: String?) : ShiftProblem
}

/** Which confirmation sheet is open; destructive actions are never one tap. */
sealed interface ShiftSheet {
    data object Close : ShiftSheet
    data object SignOut : ShiftSheet
    data class Void(val sale: Sale) : ShiftSheet
    data class Photo(val of: PhotoOf, val picture: ReceiptPicture = ReceiptPicture.Loading) : ShiftSheet

    /** Asks why the money of an order paid later goes back (014 AS8-11). */
    data class UndoPayment(val payment: LaterPayment) : ShiftSheet

    /** What was sold, only to read (018 US4). */
    data class Sold(val sold: SoldSale, val nowMs: Long) : ShiftSheet
}

/** What the photographed receipt is of. */
sealed interface PhotoOf {
    data class ASale(val sale: Sale) : PhotoOf
    data class APayment(val payment: LaterPayment) : PhotoOf
}

/** The photo of a receipt, from this tablet or from the server. */
sealed interface ReceiptPicture {
    data object Loading : ReceiptPicture
    class Here(val jpeg: ByteArray) : ReceiptPicture

    /** Only the server has it. */
    data object Offline : ReceiptPicture

    /** Another tablet has it still, or nobody has it any more. */
    data object NotHere : ReceiptPicture
}

data class ShiftScreenState(
    val shop: Shop? = null,
    val view: ShiftView = ShiftView.Loading,
    val floatText: String = "",
    val sheet: ShiftSheet? = null,
    val busy: Boolean = false,
    val problem: ShiftProblem? = null,
    val refreshing: Boolean = false,
    /** Photos of receipts and of services that are still on this tablet. */
    val photosToSend: Int = 0,
    val pictures: PriceListPictures = PriceListPictures(),
    /** The customers' names that this tablet has, by the order's id (018 FR-031). */
    val names: Map<String, String> = emptyMap(),
)

/** The attendant's own shift from the last answers and this tablet's records, with or without the server (013 US1). */
class ShiftViewModel(private val container: AppContainer) : ViewModel() {
    private val _state = MutableStateFlow(ShiftScreenState())
    val state: StateFlow<ShiftScreenState> = _state.asStateFlow()
    val photos: ShownPhotos = container.shownPhotos

    private val attendantId = container.session.active?.user?.id.orEmpty()

    /** The server was asked, so a shift that is not here does not exist as far as the tablet can tell. */
    private val asked = MutableStateFlow(false)
    private var knowsShop = false
    private var closing = false

    init {
        viewModelScope.launch {
            combine(container.cache.watch(Answer.ThisShop), container.figures.openShift(attendantId), asked, ::Triple)
                .collect { (shop, shown, asked) -> _state.update { it.showing(shop?.value, shown, asked) } }
        }
        viewModelScope.launch { container.photosWaiting.collect(::showWaiting) }
        viewModelScope.launch { container.cache.watch(Answer.Prices).collect { prices -> _state.update { it.copy(pictures = PriceListPictures(prices?.value)) } } }
        viewModelScope.launch { container.queue.orders.collect { orders -> _state.update { it.copy(names = orders.names) } } }
        load()
        viewModelScope.launch { container.serverIsAway.drop(1).filter { !it }.collect { load() } }
    }

    /** A photo that was sent is on the server now, which the shift's last answer does not say yet. */
    private fun showWaiting(photos: Int) {
        val wereSent = photos < _state.value.photosToSend
        _state.update { it.copy(photosToSend = photos) }
        if (wereSent) load()
    }

    fun refresh() {
        _state.update { it.copy(refreshing = true) }
        load()
    }

    /** `GET /me` for the shop's currency and time zone, then the attendant's own open shift. */
    fun load() {
        _state.update { if (it.view == ShiftView.Unreachable) it.copy(view = ShiftView.Loading) else it }
        viewModelScope.launch {
            try {
                if (askShop() && askShift()) asked.value = true
            } finally {
                _state.update { it.copy(refreshing = false) }
            }
        }
    }

    /** False when nothing more can be asked now. */
    private suspend fun askShop(): Boolean {
        if (!knowsShop) knowsShop = askMe()
        if (!knowsShop) showLast()
        return knowsShop
    }

    private suspend fun askMe(): Boolean {
        val me = container.call { me() } as? ApiResult.Ok ?: return false
        container.cache.keep(Answer.ThisShop, ApiResult.Ok(me.value.shop, me.through))
        container.cache.keep(Answer.ShiftInShop, ApiResult.Ok(Holder(me.value.openShift?.openedBy), me.through))
        return true
    }

    private suspend fun askShift(): Boolean {
        val answer = Answer.OpenShift(attendantId)
        val seen = container.cache.last(answer)
        when (val result = container.call { currentShift() }) {
            is ApiResult.Ok -> container.cache.keep(answer, result)
            is ApiResult.Refused -> if (result.status == 404) container.cache.drop(answer, seen) else showLast()
            else -> showLast()
        }
        return true
    }

    /** Without an answer, selling goes on from what the tablet last knew. */
    private suspend fun showLast() {
        asked.value = true
        if (container.cache.last(Answer.ThisShop) == null) _state.update { it.copy(view = ShiftView.Unreachable) }
    }

    fun floatChanged(text: String) = _state.update { it.copy(floatText = text, problem = null) }

    fun openShift() {
        val now = _state.value
        val currency = now.shop?.currency ?: return
        if (now.busy) return
        val float = parseMoney(now.floatText, currency) ?: return _state.update { it.copy(problem = ShiftProblem.BadAmount) }
        _state.update { it.copy(busy = true, problem = null) }
        viewModelScope.launch {
            when (val other = otherHolder()) {
                null -> record(Entry.ShiftOpened(float)) { copy(floatText = "") }
                else -> _state.update { it.copy(busy = false, problem = ShiftProblem.OthersShift(other.name)) }
            }
        }
    }

    /** Another attendant whose shift is open; the server is asked first whether it still is. */
    private suspend fun otherHolder(): Ref? {
        suspend fun known() = container.figures.shiftHolder()?.takeIf { it.id != attendantId }
        return known()?.let {
            askMe()
            known()
        }
    }

    fun show(sheet: ShiftSheet) = _state.update { it.copy(sheet = sheet, problem = null) }

    fun showSold(sale: Sale) = showSold { sold(sale, it) }

    fun showSold(payment: LaterPayment) = showSold { sold(payment, it) }

    fun showSold(unpaid: UnpaidOrder) = showSold { sold(unpaid, it) }

    private fun showSold(sold: ShownShift.(ShownOrders) -> SoldSale) {
        val shown = (_state.value.view as? ShiftView.Open)?.shown ?: return
        viewModelScope.launch { show(ShiftSheet.Sold(shown.sold(container.queue.orders.first()), container.clock.now().ms)) }
    }

    /** The photo of a sale's receipt, while the shift is open (015 AS8-9). */
    fun showPhoto(sale: Sale) = showPhoto(PhotoOf.ASale(sale), sale.key) { receiptPhotoOf(sale.id) }

    fun showPhoto(payment: LaterPayment) = showPhoto(PhotoOf.APayment(payment), payment.key) { receiptPhotoOfPayment(payment.id) }

    private fun showPhoto(of: PhotoOf, key: String?, onServer: suspend AttendantApi.() -> Response<ResponseBody>) {
        if (_state.value.view !is ShiftView.Open) return
        val asked = ShiftSheet.Photo(of)
        show(asked)
        viewModelScope.launch {
            val picture = pictureOf(key, onServer)
            _state.update { if (it.sheet == asked) it.copy(sheet = asked.copy(picture = picture)) else it }
        }
    }

    private suspend fun pictureOf(key: String?, onServer: suspend AttendantApi.() -> Response<ResponseBody>): ReceiptPicture {
        key?.let { container.photos.read(it) }?.let { return ReceiptPicture.Here(it) }
        return when (val answer = container.call(onServer)) {
            is ApiResult.Ok -> ReceiptPicture.Here(answer.value.bytes())
            is ApiResult.Unreachable -> ReceiptPicture.Offline
            else -> ReceiptPicture.NotHere
        }
    }

    fun dismissSheet() = _state.update { if (it.busy) it else it.copy(sheet = null, problem = null) }

    /** Closes the shift with the counted cash; the attendant is then signed out (AS1-7). */
    fun closeShift(countedText: String) {
        val now = _state.value
        val currency = now.shop?.currency ?: return
        val shown = (now.view as? ShiftView.Open)?.shown ?: return
        if (now.busy) return
        val counted = parseMoney(countedText, currency) ?: return _state.update { it.copy(problem = ShiftProblem.BadAmount) }
        closing = true
        record(Entry.ShiftClosed(shown.which, counted)) { result ->
            val answer = (result as? Recorded.Stored)?.let { ApiJson.decodeFromJsonElement<ShiftClosing>(it.body) }
            copy(view = ShiftView.Closed(answer ?: shown.closed(counted), kept = answer == null), sheet = null)
        }.invokeOnCompletion { closing = false }
    }

    /** After the closing summary: back to sign-in, as the closed shift ended the session. */
    fun finishClosed() = container.session.end(ErrorCode.ShiftClosed)

    fun requestVoid(sale: Sale, reason: String) {
        val now = _state.value
        val shown = (now.view as? ShiftView.Open)?.shown ?: return
        if (now.busy) return
        ask(Entry.VoidAsked(shown.which(sale), reason, shown.whichOrder(sale)))
    }

    /** The money counts until the request is approved (014 AS8-11). */
    fun undoPayment(payment: LaterPayment, reason: String) {
        val now = _state.value
        val shown = (now.view as? ShiftView.Open)?.shown ?: return
        if (now.busy) return
        ask(Entry.UndoAsked(shown.which(payment), reason))
    }

    private fun ask(request: Entry) = record(request) { copy(sheet = null) }.invokeOnCompletion { load() }

    fun signOut() {
        _state.update { it.copy(busy = true) }
        viewModelScope.launch { container.signOut() }
    }

    private fun record(entry: Entry, onDone: ShiftScreenState.(Recorded) -> ShiftScreenState) = viewModelScope.launch {
        _state.update { it.copy(busy = true, problem = null) }
        val result = container.record(entry)
        _state.update { state ->
            val done = state.copy(busy = false)
            when (result) {
                is Recorded.Stored, Recorded.Kept -> done.onDone(result)
                Recorded.Full -> done.copy(problem = ShiftProblem.TabletFull)
                is Recorded.Refused -> done.copy(
                    problem = ShiftProblem.Refused(result.why.errors.values.flatten().firstOrNull() ?: result.why.message),
                )
            }
        }
    }

    /** While a closing is under way, and after it, the shift that is no longer there does not change the screen. */
    private fun ShiftScreenState.showing(shop: Shop?, shown: ShownShift?, asked: Boolean): ShiftScreenState = copy(
        shop = shop ?: this.shop,
        view = when {
            shop == null || closing || view is ShiftView.Closed -> view
            shown != null -> ShiftView.Open(shown)
            asked -> ShiftView.NoShift
            else -> view
        },
    )

    private fun ShownShift.closed(countedMinor: Long) = ShiftClosing(
        shift.copy(countedMinor = countedMinor, expectedMinor = expectedMinor, methods = methods),
        ShiftSummary(expectedMinor, countedMinor - expectedMinor, methods, pendingVoids, shift.notPaid, shift.earlier),
    )
}
