package app.wattlark.attendant.ui.enrol

import android.util.Log
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.EnrolmentRequest
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.PinnedTls
import app.wattlark.attendant.api.apiCall
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.records.NotSaved
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

enum class EnrolMode { Scan, Type, Confirm }

sealed interface EnrolProblem {
    data object NotAnEnrolCode : EnrolProblem
    data object NoCamera : EnrolProblem
    data object BadAddress : EnrolProblem
    data object MissingCode : EnrolProblem
    data object FingerprintDiffers : EnrolProblem
    data object CodeUsed : EnrolProblem

    /** Expired and unknown codes read the same, as the server gives no oracle. */
    data object CodeNotValid : EnrolProblem
    data class Throttled(val retryAfterSeconds: Long?) : EnrolProblem
    data object Untrusted : EnrolProblem
    data object Unreachable : EnrolProblem
    data object Outdated : EnrolProblem
    data object TabletFull : EnrolProblem
    data class Refused(val message: String?) : EnrolProblem
}

data class EnrolState(
    val mode: EnrolMode = EnrolMode.Scan,
    val address: String = "",
    val code: String = "",
    /** The typed server's key pin in groups of four, to compare with the owner's screen. */
    val fingerprint: List<String> = emptyList(),
    val busy: Boolean = false,
    val problem: EnrolProblem? = null,
)

class EnrolViewModel(private val container: AppContainer) : ViewModel() {
    private val _state = MutableStateFlow(EnrolState())
    val state: StateFlow<EnrolState> = _state.asStateFlow()

    val stillKept: StateFlow<Int> =
        container.stillKept.stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), 0)

    private var lastScan: String? = null
    private var typedServer: ServerAddress? = null

    /** Who was last asked to enrol this device, and may say that the app is too old. */
    private var askedServer: ServerAddress? = null

    /** A QR code was read. The same code is tried once until [scanAgain]. */
    fun scanned(text: String) {
        val now = _state.value
        if (now.mode != EnrolMode.Scan || now.busy || text == lastScan) return
        lastScan = text
        val link = EnrolLink.parse(text) ?: return _state.update { it.copy(problem = EnrolProblem.NotAnEnrolCode) }
        redeem(link.server, link.code)
    }

    fun scanAgain() {
        lastScan = null
        _state.update { it.copy(problem = null) }
    }

    fun scanInstead() {
        lastScan = null
        _state.update { it.copy(mode = EnrolMode.Scan, problem = null) }
    }

    fun typeInstead(cameraUnavailable: Boolean = false) {
        _state.update {
            it.copy(mode = EnrolMode.Type, problem = EnrolProblem.NoCamera.takeIf { cameraUnavailable })
        }
    }

    fun addressChanged(text: String) = _state.update { it.copy(address = text, problem = null) }

    fun codeChanged(text: String) = _state.update { it.copy(code = text, problem = null) }

    /** Typed fallback: fetch the server's key pin and show it for the attendant to confirm. */
    fun checkServer() {
        val now = _state.value
        if (now.busy) return
        val (host, port) = parseHostPort(now.address)
            ?: return _state.update { it.copy(problem = EnrolProblem.BadAddress) }
        if (now.code.isBlank()) return _state.update { it.copy(problem = EnrolProblem.MissingCode) }
        _state.update { it.copy(busy = true, problem = null) }
        viewModelScope.launch {
            val pin = withContext(Dispatchers.IO) {
                runCatching { PinnedTls.fetchPin(host, port) }
                    .onFailure { Log.w("WattlarkEnrol", "No pin from $host:$port", it) }
                    .getOrNull()
            }
            typedServer = pin?.let { ServerAddress(host, port, it) }
            _state.update {
                if (pin == null) {
                    it.copy(busy = false, problem = EnrolProblem.Unreachable)
                } else {
                    it.copy(busy = false, mode = EnrolMode.Confirm, fingerprint = pin.chunked(4))
                }
            }
        }
    }

    fun fingerprintMatches() {
        val server = typedServer ?: return
        redeem(server, formatCode(_state.value.code))
    }

    fun fingerprintDiffers() {
        typedServer = null
        _state.update {
            it.copy(mode = EnrolMode.Type, fingerprint = emptyList(), problem = EnrolProblem.FingerprintDiffers)
        }
    }

    fun openUpdate() = container.update.open(askedServer)

    private fun redeem(server: ServerAddress, code: String) {
        askedServer = server
        _state.update { it.copy(busy = true, problem = null) }
        viewModelScope.launch {
            val result = apiCall { container.apiFor(server).enrol(EnrolmentRequest(code, container.appVersion)) }
            if (result is ApiResult.Ok) {
                try {
                    // The root screen moves on to sign-in once the enrolment is stored.
                    container.enrol(server, result.value)
                } catch (_: NotSaved) {
                    _state.update { it.copy(busy = false, problem = EnrolProblem.TabletFull) }
                }
            } else {
                _state.update { it.copy(busy = false, problem = problemOf(result)) }
            }
        }
    }

    private fun problemOf(result: ApiResult<*>): EnrolProblem = when (result) {
        is ApiResult.Ok -> error("Not a problem")
        is ApiResult.Refused -> when (result.code) {
            ErrorCode.CodeUsed -> EnrolProblem.CodeUsed
            ErrorCode.CodeExpired, ErrorCode.Invalid -> EnrolProblem.CodeNotValid
            ErrorCode.Throttled -> EnrolProblem.Throttled(result.retryAfterSeconds)
            ErrorCode.AppOutdated -> EnrolProblem.Outdated
            else -> EnrolProblem.Refused(result.message)
        }
        ApiResult.AppOutdated, is ApiResult.UnsupportedApi -> EnrolProblem.Outdated
        is ApiResult.Unreachable -> EnrolProblem.Unreachable
        is ApiResult.Untrusted -> EnrolProblem.Untrusted
    }
}
