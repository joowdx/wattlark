package app.wattlark.attendant.ui.stock

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.StockEntriesRequest
import app.wattlark.attendant.api.StockEntryLine
import app.wattlark.attendant.api.StockEntryType
import app.wattlark.attendant.api.StockItem
import app.wattlark.attendant.ui.components.Status
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import java.util.UUID

/** The server's write-off reasons; `other` needs a note. */
enum class WriteOffReason(val wire: String) { Damaged("damaged"), Expired("expired"), UsedInShop("used_in_shop"), Other("other") }

/** What a stock sheet is for. A count covers every product; [focus] is the row it was opened from. */
sealed interface StockSheet {
    val type: StockEntryType

    data class StockIn(val item: StockItem) : StockSheet {
        override val type get() = StockEntryType.StockIn
    }

    data class WriteOff(val item: StockItem) : StockSheet {
        override val type get() = StockEntryType.WriteOff
    }

    data class Count(val focus: String?) : StockSheet {
        override val type get() = StockEntryType.Count
    }
}

/** What has been typed into the open sheet; kept on failure so nothing is typed twice. */
data class StockDraft(
    val sheet: StockSheet,
    val quantity: String = "",
    val note: String = "",
    val reason: WriteOffReason? = null,
    val counts: Map<String, String> = emptyMap(),
) {
    val units: Long? get() = quantity.trim().toLongOrNull()

    val ready: Boolean
        get() = when (sheet) {
            is StockSheet.StockIn -> quantity.isNotBlank()
            is StockSheet.WriteOff -> quantity.isNotBlank() && reason != null && (reason != WriteOffReason.Other || note.isNotBlank())
            is StockSheet.Count -> counts.values.any { it.isNotBlank() }
        }
}

sealed interface StockProblem {
    data object NotWhole : StockProblem
    data object Unreachable : StockProblem
    data class Refused(val message: String?) : StockProblem
}

data class StockScreenState(
    val items: List<StockItem>? = null,
    val loading: Boolean = true,
    val refreshing: Boolean = false,
    val banner: Status? = null,
    val draft: StockDraft? = null,
    val open: Boolean = false,
    val busy: Boolean = false,
    val problem: StockProblem? = null,
    val saved: StockEntryType? = null,
) {
    /** The count is a screen of its own, over the tabs. */
    val counting: Boolean get() = open && draft?.sheet is StockSheet.Count
}

class StockViewModel(private val container: AppContainer) : ViewModel() {
    private val _state = MutableStateFlow(StockScreenState())
    val state: StateFlow<StockScreenState> = _state.asStateFlow()

    /** One key per draft, renewed only after the server has stored it (like a sale's). */
    var submitKey: String = newKey()
        private set

    init {
        load()
    }

    fun refresh() {
        _state.update { it.copy(refreshing = true) }
        load()
    }

    fun load() {
        _state.update { it.copy(loading = it.items == null) }
        viewModelScope.launch {
            try {
                when (val result = container.call { stock() }) {
                    is ApiResult.Ok -> _state.update { it.copy(items = result.value.items, loading = false, banner = null) }
                    is ApiResult.Unreachable -> _state.update { it.copy(loading = false, banner = Status.Unreachable) }
                    is ApiResult.Refused -> _state.update { it.copy(loading = false, problem = StockProblem.Refused(result.message)) }
                    else -> _state.update { it.copy(loading = false) }
                }
            } finally {
                _state.update { it.copy(refreshing = false) }
            }
        }
    }

    /** Reopening the same sheet brings back what was typed and keeps its key. */
    fun open(sheet: StockSheet) {
        val kept = _state.value.draft?.takeIf { it.sheet.type == sheet.type && it.sheet.target == sheet.target }
        if (kept == null) submitKey = newKey()
        _state.update { it.copy(draft = kept ?: StockDraft(sheet, quantity = if (sheet is StockSheet.Count) "" else "1"), open = true, problem = null, saved = null) }
    }

    fun close() = _state.update { it.copy(open = false, problem = null) }

    fun quantityChanged(text: String) = edit { copy(quantity = text) }

    /** One unit more or less than what is typed, never under 1. */
    fun step(by: Long) = edit { copy(quantity = ((units ?: 0) + by).coerceAtLeast(1).toString()) }

    fun noteChanged(text: String) = edit { copy(note = text) }

    fun reasonChosen(reason: WriteOffReason) = edit { copy(reason = reason) }

    fun countChanged(itemId: String, text: String) = edit { copy(counts = counts + (itemId to text)) }

    fun dismissSaved() = _state.update { it.copy(saved = null) }

    fun submit() {
        val state = _state.value
        val draft = state.draft ?: return
        if (state.busy || !draft.ready) return
        val entries = draft.entries() ?: return _state.update { it.copy(problem = StockProblem.NotWhole) }
        val request = StockEntriesRequest(submitKey, draft.sheet.type, entries)
        _state.update { it.copy(busy = true, problem = null) }
        viewModelScope.launch {
            val result = container.call { recordStock(request) }
            _state.update { it.copy(busy = false) }
            when (result) {
                is ApiResult.Ok -> {
                    submitKey = newKey()
                    _state.update { s ->
                        s.copy(
                            draft = null,
                            open = false,
                            banner = null,
                            saved = draft.sheet.type,
                            items = s.items?.map { item -> result.value.onHand[item.id]?.let { item.copy(onHand = it) } ?: item },
                        )
                    }
                    load()
                }
                is ApiResult.Unreachable -> _state.update { it.copy(banner = Status.Unreachable, problem = StockProblem.Unreachable) }
                is ApiResult.Refused -> _state.update {
                    it.copy(problem = StockProblem.Refused(result.errors.values.flatten().firstOrNull() ?: result.message))
                }
                else -> _state.update { it.copy(problem = StockProblem.Refused(null)) }
            }
        }
    }

    private fun StockDraft.entries(): List<StockEntryLine>? = when (sheet) {
        is StockSheet.StockIn -> units?.let { listOf(StockEntryLine(sheet.item.id, quantity = it, note = note.trim().ifBlank { null })) }
        is StockSheet.WriteOff -> units?.let {
            listOf(StockEntryLine(sheet.item.id, quantity = it, reason = reason?.wire, note = note.trim().ifBlank { null }))
        }
        is StockSheet.Count -> counts.filterValues { it.isNotBlank() }.map { (id, text) ->
            StockEntryLine(id, counted = whole(text) ?: return null)
        }
    }

    private fun edit(change: StockDraft.() -> StockDraft) = _state.update { state ->
        state.copy(draft = state.draft?.change(), problem = null)
    }

    private fun whole(text: String): Long? = text.trim().toLongOrNull()

    private fun newKey() = UUID.randomUUID().toString()

    private val StockSheet.target: String?
        get() = when (this) {
            is StockSheet.StockIn -> item.id
            is StockSheet.WriteOff -> item.id
            is StockSheet.Count -> null
        }
}
