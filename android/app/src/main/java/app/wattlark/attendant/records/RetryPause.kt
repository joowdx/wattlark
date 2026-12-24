package app.wattlark.attendant.records

import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.withTimeoutOrNull
import kotlin.time.Duration
import kotlin.time.Duration.Companion.seconds

/** The time between tries: from 1 second, twice as long after each one, to [longest]. */
class RetryPause(private val longest: Duration) {
    private val sooner = Channel<Unit>(Channel.CONFLATED)
    private var next = SHORTEST

    /** The last try did some good. */
    fun startAgain() {
        next = SHORTEST
    }

    /** The server was found again, so there is no reason to wait longer. */
    fun end() {
        sooner.trySend(Unit)
    }

    suspend fun pass() {
        val ended = withTimeoutOrNull(next) { sooner.receive() } != null
        next = if (ended) SHORTEST else minOf(next * 2, longest)
    }

    private companion object {
        val SHORTEST = 1.seconds
    }
}
