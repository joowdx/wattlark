package app.wattlark.attendant.ui.sale

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.machine
import app.wattlark.attendant.pay.ReadReceipt
import app.wattlark.attendant.photos.ReceiptPhoto
import app.wattlark.attendant.queue.soldItems
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.Recorded
import app.wattlark.attendant.records.Shown
import app.wattlark.attendant.sale.DraftLine
import app.wattlark.attendant.sale.PhotoPlace
import app.wattlark.attendant.sale.asksName
import app.wattlark.attendant.sale.pricedBy
import app.wattlark.attendant.sale.sold
import app.wattlark.attendant.ui.components.Status
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

/** On a bag, in letters. */
const val LONGEST_NAME = 40

/** The sale being built, from the last prices the tablet has, with or without the server (013 US1). */
class SaleViewModel(private val container: AppContainer) : ViewModel() {
    private val _state = MutableStateFlow(SaleScreenState())
    val state: StateFlow<SaleScreenState> = _state.asStateFlow()

    /** Read only while Sell shows it (research R18). */
    val machineStates: Flow<MachineStates> = container.machineStates()

    /** The photos of what is sold. */
    val photos = SalePhotos(_state, container.tablet::elapsedMs)

    /** What is taken on top. */
    val addOns = SaleAddOns(_state)

    private val pricesAreOld = MutableStateFlow(false)

    init {
        viewModelScope.launch {
            combine(container.figures.prices, container.serverIsAway, pricesAreOld) { prices, away, old ->
                { state: SaleScreenState -> state.showing(prices, away, old) }
            }.collect { _state.update(it) }
        }
        viewModelScope.launch {
            container.paymentMethods.methods.filterNotNull().collect { methods ->
                _state.update { it.copy(payment = it.payment.offering(methods)) }
            }
        }
        viewModelScope.launch {
            container.orderNumbers.next.collect { next ->
                _state.update { it.copy(nextNumber = next, banner = it.banner.takeUnless { banner -> banner == Status.NoNumbers && next != null }) }
            }
        }
        viewModelScope.launch {
            container.queue.orders.map { orders -> orders.queue.mapNotNull { it.order.name }.distinct() }
                .collect { names -> _state.update { it.copy(namesInQueue = names) } }
        }
        viewModelScope.launch { state.collect { container.unfinishedSale.value = it.lines.isNotEmpty() } }
        load()
        viewModelScope.launch { container.serverIsAway.drop(1).filter { !it }.collect { load() } }
    }

    override fun onCleared() {
        container.unfinishedSale.value = false
    }

    /** The server's time as the tablet reckons it. */
    suspend fun nowMs(): Long = container.clock.now().ms

    fun refresh() {
        _state.update { it.copy(refreshing = true) }
        load()
    }

    private fun load() {
        loadCatalogue()
        viewModelScope.launch { container.paymentMethods.refresh() }
    }

    fun loadCatalogue(): Job {
        _state.update { it.copy(loading = it.catalogue == null) }
        return viewModelScope.launch {
            try {
                when (val result = container.call { catalogue() }) {
                    is ApiResult.Ok -> {
                        container.cache.keep(Answer.Prices, result)
                        pricesAreOld.value = false
                        viewModelScope.launch { container.shopIcons.follow(result.value.shopIcon) }
                    }
                    is ApiResult.Unreachable -> {
                        pricesAreOld.value = true
                        val hasPrices = container.cache.last(Answer.Prices) != null
                        _state.update { if (hasPrices) it else it.copy(loading = false, banner = Status.Unreachable) }
                    }
                    else -> _state.update { it.copy(loading = false) }
                }
            } finally {
                _state.update { it.copy(refreshing = false) }
            }
        }
    }

    fun filter(filter: KindFilter) = _state.update { it.copy(filter = filter) }

    /** One tap adds one, and opens the camera for an item that asks for a photo. */
    fun tap(item: CatalogueItem) = _state.update {
        val one = it.oneOf(item)
        when {
            it.photographing != null || one == null -> it
            it.canAdd(item) -> it.with(one)
            else -> it.copy(banner = Status.NoNumbers)
        }
    }

    /** One more of a line: the same as a tap on its item. */
    fun oneMore(line: DraftLine) = _state.update { if (it.busy || it.photographing != null || !it.hasOneMoreOf(line)) it else it.withOneMore(line) }

    /** One less, or the line itself. */
    fun oneLess(line: DraftLine) = _state.update { it.withOneLess(line) }

    /** This one of several in a line. */
    fun takeOff(place: PhotoPlace) = _state.update { it.without(place) }

    /** Another item of a choice, for every package of the line. */
    fun pick(line: DraftLine, place: Int, itemId: String) = _state.update { state ->
        val now = state.lines.firstOrNull { it.key == line.key }
        if (now == null || state.busy || !state.canPick(now, place, itemId)) state else state.changing(now) { picking(place, itemId) }
    }

    /** Go on: what [Erasing] waits with is done, and the photos are gone. */
    fun erasePhotos() = _state.update { it.withErased() }

    fun keepPhotos() = _state.update { it.copy(erasing = null) }

    fun remove(line: DraftLine) = _state.update { it.without(line) }

    fun undoRemove() = _state.update { it.withRemoved() }

    fun forgetRemoved() = _state.update { it.copy(removed = null) }

    fun nameChanged(name: String) = _state.update { if (it.busy) it else it.copy(name = name.take(LONGEST_NAME)) }

    fun openSheet() = _state.update { it.copy(sheetOpen = it.lines.isNotEmpty()) }

    fun closeSheet() = _state.update { it.copy(sheetOpen = false, payment = it.payment.withoutReceipt()) }

    fun payCash() = pay { cash() }

    /** Only an order can be paid later: what was brought stays until then (014 AS8-2, 021 AS4-7). */
    fun payLater() = pay { if (_state.value.makesOrder) later() else this }

    /** A line removed before stays out: the customer may already scan the total. The name is typed before that. */
    fun payBy(methodId: String) {
        if (_state.value.saidLacking()) return
        forgetRemoved()
        pay { by(methodId) }
    }

    fun codeNotAccepted() = pay { codeRefused() }

    fun referenceChanged(text: String) = pay { copy(reference = text) }

    /** Replaces an earlier photo. */
    fun photographed(photo: ReceiptPhoto, read: ReadReceipt) {
        val receipt = TakenReceipt(photo, read)
        pay { with(receipt) }
        viewModelScope.launch {
            val background = container.backgroundOf(receipt)
            _state.update { it.copy(payment = it.payment.knowing(photo, background)) }
        }
    }

    fun pickNumber(number: String) = pay { picking(number) }

    fun useNumber() = pay { compared() }

    fun dropReceipt() = pay { withoutReceipt() }

    /** Nothing changes any more once the sale is being recorded (015 FR-035). */
    private fun pay(change: SalePayment.() -> SalePayment) = _state.update {
        if (it.busy) it else it.copy(payment = it.payment.change(), problem = null).withPricesOfNow()
    }

    fun dismissRecorded() = _state.update { it.copy(recorded = null) }

    /** Records the draft. A second tap while one is in flight does nothing. */
    fun confirm() {
        val draft = _state.value
        val paid = draft.payment.paid
        if (!draft.canConfirm || paid == null) return
        if (draft.saidLacking()) return
        _state.update { it.copy(busy = true, problem = null, banner = null) }
        viewModelScope.launch {
            val number = if (draft.makesOrder) container.orderNumbers.next.first() ?: return@launch noNumbers() else null
            val sale = draft.sale(paid, number) ?: return@launch problem(SaleProblem.NoOpenShift)
            container.usedReference(draft.payment)?.let { return@launch problem(SaleProblem.ReferenceUsed(it)) }
            val (result, photoLost, servicePhotosLost) = container.record(sale, draft.payment.receipt?.photo, draft.servicePhotos)
            val recorded = RecordedSale(draft.totalMinor, kept = result == Recorded.Kept, photoLost, sale.newOrder(), servicePhotosLost)
            when (result) {
                is Recorded.Stored, Recorded.Kept -> _state.update { it.after(recorded) }
                Recorded.Full -> problem(SaleProblem.TabletFull)
                is Recorded.Refused -> when (result.why.code) {
                    ErrorCode.PriceChanged -> pricesRefused()
                    ErrorCode.NoOpenShift -> problem(SaleProblem.NoOpenShift)
                    ErrorCode.OutOfStock -> {
                        loadCatalogue().join()
                        problem(result.why.said())
                    }
                    else -> problem(result.why.said())
                }
            }
        }
    }

    /** The draft keeps its lines at the prices the server now has, also under a code. */
    private suspend fun pricesRefused() {
        loadCatalogue().join()
        val prices = container.figures.prices.first()?.value
        _state.update { it.withLines(it.lines.pricedBy(prices)).copy(busy = false, banner = Status.PricesChanged) }
    }

    private fun problem(problem: SaleProblem) = _state.update { it.copy(busy = false, problem = problem) }

    private fun ApiResult.Refused.said() = SaleProblem.Refused(errors.values.flatten().firstOrNull() ?: message)

    /** Whether this sale lacks something that its items ask for, which is then said and led to. */
    private fun SaleScreenState.saidLacking(): Boolean {
        val lack = lack ?: return false
        if (!busy) problem(lack)
        return true
    }

    private fun noNumbers() = _state.update { it.copy(busy = false, banner = Status.NoNumbers) }

    /** Null without an open shift to sell in. */
    private suspend fun SaleScreenState.sale(paid: Paid, number: Long?): Entry.SaleMade? {
        val attendant = container.session.active?.user ?: return null
        val shift = container.figures.openShift(attendant.id).first() ?: return null
        return Entry.SaleMade(
            shift = shift.which,
            paid = paid,
            lines = container.tablet.elapsedMs().let { now -> lines.map { it.sold(now) } },
            number = number,
            name = name.trim().takeIf { asksName != Asks.No && it.isNotEmpty() },
        )
    }

    private fun Entry.SaleMade.newOrder() = number?.let {
        NewOrder(it, name, totalMinor.takeIf { paid == Paid.Later }, laundry = soldItems.any { sold -> sold.kind.machine != null })
    }

    private fun SaleScreenState.with(line: DraftLine): SaleScreenState {
        val one = line.copy(id = lines.maxOfOrNull { it.id }?.inc() ?: 0)
        val sale = if (lines.isEmpty()) copy(payment = payment.forNextSale(), name = "") else this
        return sale.withOneMore(one).copy(recorded = null)
    }

    private fun SaleScreenState.after(sale: RecordedSale) = copy(
        lines = emptyList(),
        payment = payment.forNextSale(),
        name = "",
        sheetOpen = false,
        busy = false,
        banner = null,
        removed = null,
        recorded = sale,
    )

    private fun SaleScreenState.showing(prices: Shown<Catalogue>?, away: Boolean, old: Boolean): SaleScreenState {
        prices ?: return copy(offline = away)
        return copy(
            catalogue = prices.value,
            loading = false,
            pricesFromMs = prices.receivedMs.takeIf { away || old },
            offline = away,
            unitsAreOwn = away || prices.own,
            banner = banner.takeUnless { it == Status.Unreachable },
        ).run { if (filter in filters) this else copy(filter = KindFilter.All) }.withPricesOfNow()
    }
}
