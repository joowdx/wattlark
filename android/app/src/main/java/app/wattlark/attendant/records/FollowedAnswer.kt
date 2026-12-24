package app.wattlark.attendant.records

import app.wattlark.attendant.api.ApiResult
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

/** A kept answer that is asked for again when the server says that it has another revision of it. */
class FollowedAnswer<T : Any>(
    private val cache: ShopCache,
    private val answer: Answer<T>,
    private val revisionOf: (T) -> Long,
    private val ask: suspend () -> ApiResult<T>,
) {
    /** One request at a time, so that an older answer never comes after a newer one. */
    private val turn = Mutex()

    /** Without an answer the last one stays. */
    suspend fun refresh() = turn.withLock { receive() }

    /** The server's is now at [revision]. */
    suspend fun follow(revision: Long) {
        if (!turn.tryLock()) return
        try {
            if (cache.last(answer)?.value?.let(revisionOf) != revision) receive()
        } finally {
            turn.unlock()
        }
    }

    private suspend fun receive() {
        val result = ask()
        if (result is ApiResult.Ok) cache.keep(answer, result)
    }
}
