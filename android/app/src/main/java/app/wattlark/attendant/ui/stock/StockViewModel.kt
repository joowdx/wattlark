package app.wattlark.attendant.ui.stock

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.StockEntryLine
import app.wattlark.attendant.api.StockEntryType
import app.wattlark.attendant.api.StockItem
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Pack
import app.wattlark.attendant.records.Recorded
import app.wattlark.attendant.ui.components.Status
import app.wattlark.attendant.ui.theme.PriceListPictures
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

/** The server's write-off reasons; `other` needs a note. */
enum class WriteOffReason(val wire: String) { Damaged("damaged"), Expired("expired"), UsedInShop("used_in_shop"), Other("other") }

/** What a stock sheet is for. A count covers every product; [focus] is the row it was opened from. */
sealed interface StockSheet {
    val type: StockEntryType

    /** Null for a count. */
    val item: StockItem? get() = null

    data class StockIn(override val item: StockItem) : StockSheet {
        override val type get() = StockEntryType.StockIn
    }

    data class WriteOff(override val item: StockItem) : StockSheet {
        override val type get() = StockEntryType.WriteOff
    }

    data class Count(val focus: String?) : StockSheet {
        override val type get() = StockEntryType.Count
    }
}

/** Units as typed, with [packs] for a product that comes in them. */
data class TypedAmount(val units: String = "", val packs: String = "") {
    val isBlank: Boolean get() = units.isBlank() && packs.isBlank()

    /** Null when it is no whole number. */
    fun of(pack: Pack?): Long? = if (pack == null) units.trim().toLongOrNull() else pack.together(packs, units)
}

/** What has been typed into the open sheet; kept on failure so nothing is typed twice. */
data class StockDraft(
    val sheet: StockSheet,
    val amount: TypedAmount = TypedAmount(),
    val note: String = "",
    val reason: WriteOffReason? = null,
    val counts: Map<String, TypedAmount> = emptyMap(),
) {
    val units: Long? get() = amount.of(sheet.item?.pack)

    val ready: Boolean
        get() = when (sheet) {
            is StockSheet.StockIn -> !amount.isBlank
            is StockSheet.WriteOff -> !amount.isBlank && reason != null && (reason != WriteOffReason.Other || note.isNotBlank())
            is StockSheet.Count -> counts.values.any { !it.isBlank }
        }
}

sealed interface StockProblem {
    data object NotWhole : StockProblem

    /** Nothing was kept; what was typed stays. */
    data object TabletFull : StockProblem

    data class Refused(val message: String?) : StockProblem
}

/** [kept] when it is on the tablet and still has to be sent. */
data class SavedStock(val type: StockEntryType, val kept: Boolean)

data class StockScreenState(
    val items: List<StockItem>? = null,
    /** The units on hand are this tablet's, not the shop's. */
    val unitsAreOwn: Boolean = false,
    val loading: Boolean = true,
    val refreshing: Boolean = false,
    val banner: Status? = null,
    val draft: StockDraft? = null,
    val open: Boolean = false,
    val busy: Boolean = false,
    val problem: StockProblem? = null,
    val saved: SavedStock? = null,
    val pictures: PriceListPictures = PriceListPictures(),
    /** What the variants of an item differ in, by its id: "Colour, Length". */
    val options: Map<String, String> = emptyMap(),
) {
    /** The count is a screen of its own, over the tabs. */
    val counting: Boolean get() = open && draft?.sheet is StockSheet.Count
}

class StockViewModel(private val container: AppContainer) : ViewModel() {
    private val _state = MutableStateFlow(StockScreenState())
    val state: StateFlow<StockScreenState> = _state.asStateFlow()

    init {
        viewModelScope.launch {
            combine(container.figures.units, container.serverIsAway, ::Pair).collect { (units, away) ->
                units ?: return@collect
                _state.update { it.copy(items = units.value.items, unitsAreOwn = away || units.own, loading = false, banner = null) }
            }
        }
        viewModelScope.launch { container.cache.watch(Answer.Prices).collect { prices -> _state.update { it.with(prices?.value) } } }
        load()
        viewModelScope.launch { container.serverIsAway.drop(1).filter { !it }.collect { load() } }
    }

    private fun StockScreenState.with(prices: Catalogue?) = copy(
        pictures = PriceListPictures(prices),
        options = prices?.families.orEmpty().associate { family -> family.id to family.options.joinToString(", ") { it.name } },
    )

    fun refresh() {
        _state.update { it.copy(refreshing = true) }
        load()
    }

    fun load() {
        _state.update { it.copy(loading = it.items == null) }
        viewModelScope.launch {
            try {
                when (val result = container.call { stock() }) {
                    is ApiResult.Ok -> container.cache.keep(Answer.Units, result)
                    is ApiResult.Unreachable -> {
                        val hasUnits = container.cache.last(Answer.Units) != null
                        _state.update { if (hasUnits) it else it.copy(loading = false, banner = Status.Unreachable) }
                    }
                    is ApiResult.Refused -> _state.update { it.copy(loading = false, problem = StockProblem.Refused(result.message)) }
                    else -> _state.update { it.copy(loading = false) }
                }
            } finally {
                _state.update { it.copy(refreshing = false) }
            }
        }
    }

    /** Reopening the same sheet brings back what was typed. */
    fun open(sheet: StockSheet) {
        val kept = _state.value.draft?.takeIf { it.sheet.type == sheet.type && it.sheet.item?.id == sheet.item?.id }
        _state.update { it.copy(draft = kept ?: StockDraft(sheet, sheet.firstAmount), open = true, problem = null, saved = null) }
    }

    fun close() = _state.update { it.copy(open = false, problem = null) }

    fun quantityChanged(text: String) = edit { copy(amount = amount.copy(units = text)) }

    fun packsChanged(text: String) = edit { copy(amount = amount.copy(packs = text)) }

    /** One unit more or less than what is typed, never under 1. */
    fun step(by: Long) = edit { copy(amount = TypedAmount(((units ?: 0) + by).coerceAtLeast(1).toString())) }

    fun noteChanged(text: String) = edit { copy(note = text) }

    fun reasonChosen(reason: WriteOffReason) = edit { copy(reason = reason) }

    fun countChanged(itemId: String, text: String) = editCount(itemId) { copy(units = text) }

    fun packsCounted(itemId: String, text: String) = editCount(itemId) { copy(packs = text) }

    fun dismissSaved() = _state.update { it.copy(saved = null) }

    fun submit() {
        val state = _state.value
        val draft = state.draft ?: return
        if (state.busy || !draft.ready) return
        val entries = draft.entries(state.items.orEmpty()) ?: return _state.update { it.copy(problem = StockProblem.NotWhole) }
        _state.update { it.copy(busy = true, problem = null) }
        viewModelScope.launch {
            when (val result = container.record(Entry.StockMoved(draft.sheet.type, entries))) {
                is Recorded.Stored -> {
                    _state.update { it.after(SavedStock(draft.sheet.type, kept = false)) }
                    load()
                }
                Recorded.Kept -> _state.update { it.after(SavedStock(draft.sheet.type, kept = true)) }
                Recorded.Full -> problem(StockProblem.TabletFull)
                is Recorded.Refused -> problem(StockProblem.Refused(result.why.errors.values.flatten().firstOrNull() ?: result.why.message))
            }
        }
    }

    private fun problem(problem: StockProblem) = _state.update { it.copy(busy = false, problem = problem) }

    private fun StockScreenState.after(saved: SavedStock) = copy(draft = null, open = false, busy = false, saved = saved)

    private fun StockDraft.entries(items: List<StockItem>): List<StockEntryLine>? = when (sheet) {
        is StockSheet.StockIn -> units?.let { listOf(StockEntryLine(sheet.item.id, quantity = it, note = note.trim().ifBlank { null })) }
        is StockSheet.WriteOff -> units?.let {
            listOf(StockEntryLine(sheet.item.id, quantity = it, reason = reason?.wire, note = note.trim().ifBlank { null }))
        }
        is StockSheet.Count -> counts.filterValues { !it.isBlank }.map { (id, counted) ->
            StockEntryLine(id, counted = counted.of(items.find { it.id == id }?.pack) ?: return null)
        }
    }

    private fun edit(change: StockDraft.() -> StockDraft) = _state.update { state ->
        state.copy(draft = state.draft?.change(), problem = null)
    }

    private fun editCount(itemId: String, change: TypedAmount.() -> TypedAmount) =
        edit { copy(counts = counts + (itemId to (counts[itemId] ?: TypedAmount()).change())) }

    /** One of what is counted by the piece; packs and units are always typed. */
    private val StockSheet.firstAmount: TypedAmount get() = if (item == null || item?.pack != null) TypedAmount() else TypedAmount("1")
}
