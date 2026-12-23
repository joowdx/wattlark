package app.wattlark.attendant.ui.sale

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Machine
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Payment
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.SaleLineRequest
import app.wattlark.attendant.api.SaleRequest
import app.wattlark.attendant.ui.components.Status
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import java.util.UUID

/** The kind chips: All · Wash · Dry · Products · Services. */
enum class KindFilter(val kind: ItemKind?) {
    All(null),
    Wash(ItemKind.Washer),
    Dry(ItemKind.Dryer),
    Products(ItemKind.Product),
    Services(ItemKind.Service),
}

/** One line of the sale on screen, at the price shown when it was added. */
data class DraftLine(val item: CatalogueItem, val machine: Machine?, val quantity: Long) {
    val key: String get() = "${item.id}/${machine?.id.orEmpty()}"
    val totalMinor: Long get() = item.priceMinor * quantity
}

sealed interface SaleProblem {
    data object NoOpenShift : SaleProblem

    /** Any other refusal (`invalid`, `gcash_ref_used`, ...): the server's own words. */
    data class Refused(val message: String?) : SaleProblem
}

data class SaleScreenState(
    val catalogue: Catalogue? = null,
    val loading: Boolean = true,
    val refreshing: Boolean = false,
    val filter: KindFilter = KindFilter.All,
    val lines: List<DraftLine> = emptyList(),
    val payment: Payment = Payment.Cash,
    val gcashRef: String = "",
    /** The washer or dryer item whose machine is being chosen. */
    val choosingMachineFor: CatalogueItem? = null,
    val sheetOpen: Boolean = false,
    val busy: Boolean = false,
    val banner: Status? = null,
    val problem: SaleProblem? = null,
    val removed: DraftLine? = null,
    val recorded: Sale? = null,
) {
    val items: List<CatalogueItem> get() = catalogue?.items.orEmpty().filter { filter.kind == null || it.kind == filter.kind }
    val count: Long get() = lines.sumOf { it.quantity }
    val totalMinor: Long get() = lines.sumOf { it.totalMinor }
    val canConfirm: Boolean get() = !busy && lines.isNotEmpty() && (payment == Payment.Cash || gcashRef.isNotBlank())

    fun machinesFor(item: CatalogueItem): List<Machine> {
        val kind = when (item.kind) {
            ItemKind.Washer -> MachineKind.Washer
            ItemKind.Dryer -> MachineKind.Dryer
            else -> return emptyList()
        }
        return catalogue?.machines.orEmpty().filter { it.kind == kind }
    }
}

/**
 * The sale being built. It keeps one `submit_key` per draft until the server confirms the sale,
 * so a retry after a dropped connection never records it twice (AS1-5).
 */
class SaleViewModel(private val container: AppContainer) : ViewModel() {
    private val _state = MutableStateFlow(SaleScreenState())
    val state: StateFlow<SaleScreenState> = _state.asStateFlow()

    /** Read only while Sell shows it (research R18). */
    val machineStates: Flow<MachineStates> = container.machineStates()

    /** The draft's idempotency key; a new one only after the server has recorded the sale. */
    var submitKey: String = newKey()
        private set

    init {
        loadCatalogue()
    }

    fun refresh() {
        _state.update { it.copy(refreshing = true) }
        loadCatalogue()
    }

    fun loadCatalogue() {
        _state.update { it.copy(loading = it.catalogue == null) }
        viewModelScope.launch {
            try {
                when (val result = container.call { catalogue() }) {
                    is ApiResult.Ok -> _state.update { state ->
                        state.copy(
                            catalogue = result.value,
                            loading = false,
                            banner = state.banner.takeIf { it == Status.PricesChanged },
                            lines = state.lines.repriced(result.value),
                        )
                    }
                    is ApiResult.Unreachable -> _state.update { it.copy(loading = false, banner = Status.Unreachable) }
                    else -> _state.update { it.copy(loading = false) }
                }
            } finally {
                _state.update { it.copy(refreshing = false) }
            }
        }
    }

    fun filter(filter: KindFilter) = _state.update { it.copy(filter = filter) }

    /** One tap adds one; washers and dryers ask for the machine first (AS1-3). */
    fun tap(item: CatalogueItem) {
        if (item.kind == ItemKind.Washer || item.kind == ItemKind.Dryer) {
            _state.update { it.copy(choosingMachineFor = item) }
        } else {
            add(item, machine = null)
        }
    }

    fun chooseMachine(machine: Machine) {
        val item = _state.value.choosingMachineFor ?: return
        _state.update { it.copy(choosingMachineFor = null) }
        add(item, machine)
    }

    fun dismissMachines() = _state.update { it.copy(choosingMachineFor = null) }

    fun setQuantity(line: DraftLine, quantity: Long) {
        if (quantity < 1) return remove(line)
        _state.update { state -> state.copy(lines = state.lines.map { if (it.key == line.key) it.copy(quantity = quantity) else it }) }
    }

    fun remove(line: DraftLine) = _state.update { state ->
        val lines = state.lines.filterNot { it.key == line.key }
        state.copy(lines = lines, removed = line, sheetOpen = state.sheetOpen && lines.isNotEmpty())
    }

    fun undoRemove() = _state.update { state ->
        val line = state.removed ?: return@update state
        state.copy(lines = state.lines + line, removed = null)
    }

    fun forgetRemoved() = _state.update { it.copy(removed = null) }

    fun openSheet() = _state.update { it.copy(sheetOpen = it.lines.isNotEmpty()) }

    fun closeSheet() = _state.update { it.copy(sheetOpen = false) }

    fun pay(payment: Payment) = _state.update { it.copy(payment = payment, problem = null) }

    fun gcashRefChanged(text: String) = _state.update { it.copy(gcashRef = text, problem = null) }

    fun dismissRecorded() = _state.update { it.copy(recorded = null) }

    /** Records the draft. A second tap while one is in flight does nothing. */
    fun confirm() {
        val draft = _state.value
        if (!draft.canConfirm) return
        _state.update { it.copy(busy = true, problem = null, banner = null) }
        val request = SaleRequest(
            submitKey = submitKey,
            payment = draft.payment,
            gcashRef = draft.gcashRef.trim().takeIf { draft.payment == Payment.Gcash },
            lines = draft.lines.map { SaleLineRequest(it.item.id, it.quantity, it.machine?.id, it.item.priceMinor) },
        )
        viewModelScope.launch {
            val result = container.call { recordSale(request) }
            if (result is ApiResult.Ok) {
                submitKey = newKey()
                _state.update { it.recorded(result.value) }
                return@launch
            }
            _state.update { it.copy(busy = false) }
            when {
                result is ApiResult.Unreachable -> _state.update { it.copy(banner = Status.Unreachable) }
                result is ApiResult.Refused && result.code == ErrorCode.PriceChanged -> {
                    _state.update { it.copy(banner = Status.PricesChanged) }
                    loadCatalogue()
                }
                result is ApiResult.Refused && result.code == ErrorCode.NoOpenShift ->
                    _state.update { it.copy(problem = SaleProblem.NoOpenShift) }
                result is ApiResult.Refused ->
                    _state.update { it.copy(problem = SaleProblem.Refused(result.errors.values.flatten().firstOrNull() ?: result.message)) }
                else -> _state.update { it.copy(problem = SaleProblem.Refused(null)) }
            }
        }
    }

    private fun add(item: CatalogueItem, machine: Machine?) = _state.update { state ->
        val line = DraftLine(item, machine, 1)
        val existing = state.lines.find { it.key == line.key }
        val lines = if (existing == null) {
            state.lines + line
        } else {
            state.lines.map { if (it.key == line.key) it.copy(quantity = it.quantity + 1) else it }
        }
        state.copy(lines = lines, removed = null, recorded = null)
    }

    private fun SaleScreenState.recorded(sale: Sale) = copy(
        lines = emptyList(),
        payment = Payment.Cash,
        gcashRef = "",
        sheetOpen = false,
        busy = false,
        banner = null,
        removed = null,
        recorded = sale,
        catalogue = catalogue?.copy(items = catalogue.items.map { item -> sale.onHand[item.id]?.let { item.copy(onHand = it) } ?: item }),
    )

    /** After `price_changed` the draft keeps its lines at the prices the server now has. */
    private fun List<DraftLine>.repriced(catalogue: Catalogue): List<DraftLine> {
        val current = catalogue.items.associateBy { it.id }
        return map { line -> current[line.item.id]?.let { line.copy(item = it) } ?: line }
    }

    private fun newKey() = UUID.randomUUID().toString()
}
