package app.wattlark.attendant.pay

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.api.PaymentMethods
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.ShopCache
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

/** What the shop takes besides cash, kept on the tablet and brought up to date when it changes (015 research R7). */
class PaymentMethodList(private val cache: ShopCache, private val ask: suspend () -> ApiResult<PaymentMethods>) {
    /** One request at a time, so that an older answer never comes after a newer one. */
    private val turn = Mutex()

    /** Null until the list was received once. */
    val methods: Flow<List<PaymentMethod>?> = cache.watch(Answer.Methods).map { it?.value?.methods }

    /** Without an answer the last list stays. */
    suspend fun refresh() = turn.withLock { receive() }

    /** The server's list is now at [revision]. */
    suspend fun follow(revision: Long) {
        if (!turn.tryLock()) return
        try {
            if (cache.last(Answer.Methods)?.value?.revision != revision) receive()
        } finally {
            turn.unlock()
        }
    }

    private suspend fun receive() {
        val result = ask()
        if (result is ApiResult.Ok) cache.keep(Answer.Methods, result)
    }
}
