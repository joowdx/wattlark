package app.wattlark.attendant.ui.sale

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Machine
import app.wattlark.attendant.api.machine
import app.wattlark.attendant.pay.ReadReceipt
import app.wattlark.attendant.pay.ShownCode
import app.wattlark.attendant.photos.ReceiptPhoto
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.Recorded
import app.wattlark.attendant.records.Shown
import app.wattlark.attendant.sale.Asking
import app.wattlark.attendant.sale.DraftLine
import app.wattlark.attendant.sale.Lack
import app.wattlark.attendant.sale.asking
import app.wattlark.attendant.sale.asksName
import app.wattlark.attendant.sale.lacking
import app.wattlark.attendant.sale.lineOf
import app.wattlark.attendant.sale.merged
import app.wattlark.attendant.sale.missingPick
import app.wattlark.attendant.sale.packagesChanged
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

/** The kind chips: All · Packages · Wash · Dry · Services · Products. */
enum class KindFilter(val kind: ItemKind?) {
    All(null),
    Packages(ItemKind.Package),
    Wash(ItemKind.Washer),
    Dry(ItemKind.Dryer),
    Services(ItemKind.Service),
    Products(ItemKind.Product),
}

sealed interface SaleProblem {
    data object NoOpenShift : SaleProblem

    /** Nothing was kept; the sale stays on screen. */
    data object TabletFull : SaleProblem

    /** Not one object: each try leads to the name again. */
    class NameNeeded : SaleProblem

    data class ReferenceUsed(val used: UsedReference) : SaleProblem

    /** Any other refusal (`invalid`, `reference_used`, ...): the server's own words. */
    data class Refused(val message: String?) : SaleProblem
}

/** [kept] when the sale is on the tablet and still has to be sent; [order] when it had a wash or a dry. */
data class RecordedSale(val totalMinor: Long, val kept: Boolean, val photoLost: Boolean = false, val order: NewOrder? = null)

/** What the attendant writes on the bag; [owedMinor] when the order is to be paid later. */
data class NewOrder(val number: Long, val name: String?, val owedMinor: Long?)

data class SaleScreenState(
    val catalogue: Catalogue? = null,
    /** Without the server: when the prices on screen were received. */
    val pricesFromMs: Long? = null,
    val offline: Boolean = false,
    /** The units on hand are this tablet's, not the shop's. */
    val unitsAreOwn: Boolean = false,
    val loading: Boolean = true,
    val refreshing: Boolean = false,
    val filter: KindFilter = KindFilter.All,
    val lines: List<DraftLine> = emptyList(),
    val payment: SalePayment = SalePayment(),
    /** As typed, for the bag. */
    val name: String = "",
    private val namesInQueue: List<String> = emptyList(),
    private val nextNumber: Long? = null,
    val sheetOpen: Boolean = false,
    val busy: Boolean = false,
    val banner: Status? = null,
    val problem: SaleProblem? = null,
    val removed: DraftLine? = null,
    val recorded: RecordedSale? = null,
) {
    /** Packages only in a shop that has them. */
    val filters: List<KindFilter>
        get() = KindFilter.entries.filter { it != KindFilter.Packages || catalogue?.items.orEmpty().any { item -> item.kind == ItemKind.Package } }
    val items: List<CatalogueItem> get() = catalogue?.items.orEmpty().filter { filter.kind == null || it.kind == filter.kind }
    val count: Long get() = lines.sumOf { it.quantity }
    val totalMinor: Long get() = lines.sumOf { it.totalMinor }

    /** The code on the payment screen, for the total as it is now. */
    val code: ShownCode? get() = payment.code(totalMinor)
    val canConfirm: Boolean get() = !busy && lines.isNotEmpty() && missingPick == null && payment.isComplete

    /** A choice whose product is gone: another must be picked before the sale is recorded. */
    val missingPick: String? get() = lines.missingPick

    /** Only washes and dries make an order (014 FR-001), also those in a package. */
    val makesOrder: Boolean get() = lines.any { it.makesOrder }

    /** Whether the bag needs a name, by the strictest of what is sold (021 FR-011). */
    val asksName: Asks get() = asking.asksName
    val lacksName: Boolean get() = Lack.Name in asking.lacking(name)
    private val asking: List<Asking> get() = lines.flatMap { it.asking }

    /** Names in the queue that hold what is typed: a customer who buys one more dry is there already. */
    val offeredNames: List<String>
        get() = if (name.isBlank()) emptyList() else namesInQueue.filter { it.contains(name.trim(), ignoreCase = true) && it != name.trim() }.take(NAMES_OFFERED)

    /** An order needs its number before the sale is recorded. */
    fun canAdd(item: CatalogueItem): Boolean = nextNumber != null || catalogue?.lineOf(item)?.makesOrder != true

    fun machinesFor(item: CatalogueItem): List<Machine> = catalogue?.machines.orEmpty().filter { it.kind == item.kind.machine }
}

private const val NAMES_OFFERED = 3

/** On a bag, in letters. */
const val LONGEST_NAME = 40

/** The sale being built, from the last prices the tablet has, with or without the server (013 US1). */
class SaleViewModel(private val container: AppContainer) : ViewModel() {
    private val _state = MutableStateFlow(SaleScreenState())
    val state: StateFlow<SaleScreenState> = _state.asStateFlow()

    /** Read only while Sell shows it (research R18). */
    val machineStates: Flow<MachineStates> = container.machineStates()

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

    /** One tap adds one. */
    fun tap(item: CatalogueItem) = _state.update { if (it.canAdd(item)) it.with(item) else it.copy(banner = Status.NoNumbers) }

    fun setQuantity(line: DraftLine, quantity: Long) {
        if (quantity < 1) return remove(line)
        _state.update { state -> state.withLines(state.lines.map { if (it.key == line.key) it.copy(quantity = quantity) else it }) }
    }

    /** Another product of a choice, for every package of the line. */
    fun pick(line: DraftLine, place: Int, itemId: String) = _state.update { state ->
        if (state.busy) state else state.withLines(state.lines.map { if (it.key == line.key) it.picking(place, itemId) else it }.merged())
    }

    fun remove(line: DraftLine) = _state.update { state ->
        val lines = state.lines.filterNot { it.key == line.key }
        state.withLines(lines).copy(removed = line, sheetOpen = state.sheetOpen && lines.isNotEmpty())
    }

    fun undoRemove() = _state.update { state ->
        val line = state.removed ?: return@update state
        state.withLines((state.lines + line).merged()).copy(removed = null).withPricesOfNow()
    }

    fun forgetRemoved() = _state.update { it.copy(removed = null) }

    fun nameChanged(name: String) = _state.update { if (it.busy) it else it.copy(name = name.take(LONGEST_NAME)) }

    fun openSheet() = _state.update { it.copy(sheetOpen = it.lines.isNotEmpty()) }

    fun closeSheet() = _state.update { it.copy(sheetOpen = false, payment = it.payment.withoutReceipt()) }

    fun payCash() = pay { cash() }

    /** Only an order can be paid later: its clothes stay until then (014 AS8-2). */
    fun payLater() = pay { if (_state.value.makesOrder) later() else this }

    /** A line removed before stays out: the customer may already scan the total. The name is typed before that. */
    fun payBy(methodId: String) {
        if (_state.value.lacksName) return nameNeeded()
        forgetRemoved()
        pay { by(methodId) }
    }

    fun codeNotAccepted() = pay { codeRefused() }

    fun referenceChanged(text: String) = pay { copy(reference = text) }

    /** Replaces an earlier photo. */
    fun photographed(photo: ReceiptPhoto, read: ReadReceipt) = pay { with(TakenReceipt(photo, read)) }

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
        if (draft.lacksName) return nameNeeded()
        _state.update { it.copy(busy = true, problem = null, banner = null) }
        viewModelScope.launch {
            val number = if (draft.makesOrder) container.orderNumbers.next.first() ?: return@launch noNumbers() else null
            val sale = draft.sale(paid, number) ?: return@launch problem(SaleProblem.NoOpenShift)
            container.usedReference(draft.payment)?.let { return@launch problem(SaleProblem.ReferenceUsed(it)) }
            val (result, photoLost) = container.record(sale, draft.payment.receipt?.photo)
            when (result) {
                is Recorded.Stored -> _state.update { it.after(RecordedSale(draft.totalMinor, kept = false, photoLost, sale.newOrder())) }
                Recorded.Kept -> _state.update { it.after(RecordedSale(draft.totalMinor, kept = true, photoLost, sale.newOrder())) }
                Recorded.Full -> problem(SaleProblem.TabletFull)
                is Recorded.Refused -> when (result.why.code) {
                    ErrorCode.PriceChanged -> pricesRefused()
                    ErrorCode.NoOpenShift -> problem(SaleProblem.NoOpenShift)
                    else -> problem(SaleProblem.Refused(result.why.errors.values.flatten().firstOrNull() ?: result.why.message))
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

    private fun nameNeeded() = _state.update { if (it.busy) it else it.copy(problem = SaleProblem.NameNeeded()) }

    private fun noNumbers() = _state.update { it.copy(busy = false, banner = Status.NoNumbers) }

    /** Null without an open shift to sell in. */
    private suspend fun SaleScreenState.sale(paid: Paid, number: Long?): Entry.SaleMade? {
        val attendant = container.session.active?.user ?: return null
        val shift = container.figures.openShift(attendant.id).first() ?: return null
        return Entry.SaleMade(
            shift = shift.which,
            paid = paid,
            lines = lines.map { it.sold() },
            number = number,
            name = name.trim().takeIf { asksName != Asks.No && it.isNotEmpty() },
        )
    }

    private fun Entry.SaleMade.newOrder() = number?.let { NewOrder(it, name, totalMinor.takeIf { paid == Paid.Later }) }

    private fun SaleScreenState.with(item: CatalogueItem): SaleScreenState {
        val one = catalogue?.lineOf(item) ?: return this
        val sale = if (lines.isEmpty()) copy(payment = payment.forNextSale(), name = "") else this
        return sale.withLines((lines + one).merged()).copy(removed = null, recorded = null)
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

    /** Once a method is chosen the prices stay: the customer may already be paying the total on screen. */
    private fun SaleScreenState.withPricesOfNow() = if (payment.method == null) withLines(lines.pricedBy(catalogue)) else this

    /** A sale that no longer makes an order cannot be paid later. The banner stands while a package differs from what was shown. */
    private fun SaleScreenState.withLines(now: List<DraftLine>): SaleScreenState {
        val settled = now.isEmpty() || lines.packagesChanged
        val changed = copy(
            lines = now,
            banner = if (now.packagesChanged) Status.PricesChanged else banner.takeUnless { it == Status.PricesChanged && settled },
        )
        return if (payment.isLater && !changed.makesOrder) changed.copy(payment = payment.cash()) else changed
    }
}
