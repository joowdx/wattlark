package app.wattlark.attendant.ui.shift

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.AttendantApi
import app.wattlark.attendant.api.CloseShiftRequest
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.OpenShiftRequest
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.api.ShiftClosing
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.api.VoidRequestBody
import app.wattlark.attendant.ui.components.parseMoney
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import retrofit2.Response

/** What the counter shows after sign-in: the attendant's own shift, or the offer to open one. */
sealed interface ShiftView {
    data object Loading : ShiftView
    data object Unreachable : ShiftView
    data object NoShift : ShiftView
    data class Open(val shift: Shift) : ShiftView
    data class Closed(val closing: ShiftClosing) : ShiftView
}

sealed interface ShiftProblem {
    data object BadAmount : ShiftProblem
    data object Unreachable : ShiftProblem

    /** `shift_open` (it names the attendant), `void_live`, ...: the server's own words. */
    data class Refused(val message: String?) : ShiftProblem
}

/** Which confirmation sheet is open; destructive actions are never one tap. */
sealed interface ShiftSheet {
    data object Close : ShiftSheet
    data object SignOut : ShiftSheet
    data class Void(val sale: Sale) : ShiftSheet
}

data class ShiftScreenState(
    val shop: Shop? = null,
    val view: ShiftView = ShiftView.Loading,
    val floatText: String = "",
    val sheet: ShiftSheet? = null,
    val busy: Boolean = false,
    val problem: ShiftProblem? = null,
    val refreshing: Boolean = false,
)

class ShiftViewModel(private val container: AppContainer) : ViewModel() {
    private val _state = MutableStateFlow(ShiftScreenState())
    val state: StateFlow<ShiftScreenState> = _state.asStateFlow()

    init {
        load()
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
                if (_state.value.shop == null) {
                    when (val me = container.call { me() }) {
                        is ApiResult.Ok -> _state.update { it.copy(shop = me.value.shop) }
                        is ApiResult.Unreachable -> return@launch showUnreachable()
                        else -> return@launch
                    }
                }
                when (val result = container.call { currentShift() }) {
                    is ApiResult.Ok -> _state.update { it.copy(view = ShiftView.Open(result.value)) }
                    is ApiResult.Refused -> if (result.status == 404) _state.update { it.copy(view = ShiftView.NoShift) }
                    is ApiResult.Unreachable -> showUnreachable()
                    else -> Unit
                }
            } finally {
                _state.update { it.copy(refreshing = false) }
            }
        }
    }

    fun floatChanged(text: String) = _state.update { it.copy(floatText = text, problem = null) }

    fun openShift() {
        val now = _state.value
        val currency = now.shop?.currency ?: return
        if (now.busy) return
        val float = parseMoney(now.floatText, currency) ?: return _state.update { it.copy(problem = ShiftProblem.BadAmount) }
        run({ openShift(OpenShiftRequest(float)) }) { shift -> copy(view = ShiftView.Open(shift), floatText = "") }
    }

    fun show(sheet: ShiftSheet) = _state.update { it.copy(sheet = sheet, problem = null) }

    fun dismissSheet() = _state.update { if (it.busy) it else it.copy(sheet = null, problem = null) }

    /** Closes the shift with the counted cash; the server ends the session (AS1-7). */
    fun closeShift(countedText: String) {
        val currency = _state.value.shop?.currency ?: return
        val counted = parseMoney(countedText, currency) ?: return _state.update { it.copy(problem = ShiftProblem.BadAmount) }
        run({ closeShift(CloseShiftRequest(counted)) }) { closing -> copy(view = ShiftView.Closed(closing), sheet = null) }
    }

    /** After the closing summary: back to sign-in, as the server already ended the session. */
    fun finishClosed() = container.session.end(ErrorCode.ShiftClosed)

    fun requestVoid(sale: Sale, reason: String) {
        run({ requestVoid(sale.id, VoidRequestBody(reason)) }) { copy(sheet = null) }.invokeOnCompletion { load() }
    }

    fun signOut() {
        _state.update { it.copy(busy = true) }
        viewModelScope.launch {
            container.callNoContent { signOut() }
            container.session.end(ErrorCode.SignedOut)
        }
    }

    private fun <T : Any> run(
        request: suspend AttendantApi.() -> Response<T>,
        onOk: ShiftScreenState.(T) -> ShiftScreenState,
    ) = viewModelScope.launch {
        _state.update { it.copy(busy = true, problem = null) }
        val result = container.call(request)
        _state.update { state ->
            val done = state.copy(busy = false)
            when (result) {
                is ApiResult.Ok -> done.onOk(result.value)
                is ApiResult.Unreachable -> done.copy(problem = ShiftProblem.Unreachable)
                is ApiResult.Refused -> done.copy(problem = ShiftProblem.Refused(result.errors.values.flatten().firstOrNull() ?: result.message))
                else -> done.copy(problem = ShiftProblem.Refused(null))
            }
        }
    }

    private fun showUnreachable() = _state.update { it.copy(view = ShiftView.Unreachable) }
}
