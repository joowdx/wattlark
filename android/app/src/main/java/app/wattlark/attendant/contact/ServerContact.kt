package app.wattlark.attendant.contact

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.Standing
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds

/** What the bar says about the server (contracts/app-ui.md "The bar"). */
sealed interface ServerState {
    /** Nothing to say. */
    data object Here : ServerState

    /** Not reached since [sinceMs] on the tablet's running clock. */
    data class Away(val sinceMs: Long) : ServerState

    /** Back, and what waited is on its way. */
    data object Sending : ServerState

    /** Back with nothing left to send; shown for a moment. */
    data object Done : ServerState

    data object NotRecording : ServerState

    data object TooOld : ServerState
}

/** Asks the server again and again whether it is there (research R15), from [start] to [stop]. */
class ServerContact(
    private val scope: CoroutineScope,
    private val waiting: Flow<Int>,
    private val now: () -> Long,
    private val ask: suspend () -> ApiResult<Standing>,
) {
    private sealed interface Link {
        data object Unknown : Link
        data object Good : Link
        data class Lost(val sinceMs: Long) : Link
        data object NotRecording : Link
        data object TooOld : Link
    }

    private val link = MutableStateFlow<Link>(Link.Unknown)
    private val _state = MutableStateFlow<ServerState>(ServerState.Here)
    val state: StateFlow<ServerState> = _state.asStateFlow()

    private val sooner = Channel<Unit>(Channel.CONFLATED)
    private var running: Job? = null

    @Synchronized
    fun start() {
        if (running?.isActive == true) return
        // A failure from before the pause says nothing about the time since.
        if (_state.value !is ServerState.Away) link.value = Link.Unknown
        running = scope.launch {
            launch { show() }
            keepAsking()
        }
    }

    @Synchronized
    fun stop() {
        running?.cancel()
        running = null
    }

    /** The network changed, so the answer may have too. */
    fun tryNow() {
        sooner.trySend(Unit)
    }

    private suspend fun keepAsking() {
        while (true) {
            val from = now()
            val found = linkOf(withTimeoutOrNull(LIMIT) { ask() })
            val lost = found == null
            link.value = found ?: (link.value as? Link.Lost ?: Link.Lost(from))
            withTimeoutOrNull(if (lost) RETRY else INTERVAL) { sooner.receive() }
        }
    }

    /** Null when the server did not answer, or answered that it fails. */
    private fun linkOf(answer: ApiResult<Standing>?): Link? = when (answer) {
        null, is ApiResult.Unreachable, is ApiResult.Untrusted -> null
        is ApiResult.Ok -> if (answer.value.recording) Link.Good else Link.NotRecording
        is ApiResult.Refused -> when {
            answer.code == ErrorCode.AuditBroken -> Link.NotRecording
            answer.status >= 500 -> null
            else -> Link.Good
        }
        ApiResult.AppOutdated, is ApiResult.UnsupportedApi -> Link.TooOld
    }

    private suspend fun show() {
        // Records that waited before the server was found again; one that waits while it is here says nothing.
        var behind = true
        combine(link, waiting) { link, count -> link to (count > 0) }.distinctUntilChanged().collectLatest { (link, waits) ->
            when (link) {
                Link.Unknown -> Unit
                is Link.Lost -> {
                    delay((link.sinceMs + SHOWN_AFTER_MS - now()).milliseconds)
                    behind = true
                    _state.value = ServerState.Away(link.sinceMs)
                }
                Link.NotRecording -> {
                    behind = true
                    _state.value = ServerState.NotRecording
                }
                Link.TooOld -> {
                    behind = true
                    _state.value = ServerState.TooOld
                }
                Link.Good -> {
                    behind = behind && waits
                    val wasBehind = _state.value is ServerState.Away || _state.value == ServerState.Sending
                    if (behind) {
                        _state.value = ServerState.Sending
                    } else {
                        if (wasBehind) {
                            _state.value = ServerState.Done
                            delay(DONE_SHOWN)
                        }
                        _state.value = ServerState.Here
                    }
                }
            }
        }
    }

    private companion object {
        val INTERVAL = 3.seconds
        val RETRY = 1.seconds
        val LIMIT = 2.seconds
        val DONE_SHOWN = 2.seconds
        const val SHOWN_AFTER_MS = 5_000
    }
}
