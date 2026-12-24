package app.wattlark.attendant.pay

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.api.PaymentMethods
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.ShopCache
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.sync.Mutex

/** What the shop takes besides cash, kept on the tablet and brought up to date when it changes (015 research R7). */
class PaymentMethodList(private val cache: ShopCache, private val ask: suspend () -> ApiResult<PaymentMethods>) {
    private val following = Mutex()

    /** Null until the list was received once. */
    val methods: Flow<List<PaymentMethod>?> = cache.watch(Answer.Methods).map { it?.value?.methods }

    /** Without an answer the last list stays. */
    suspend fun refresh() {
        val result = ask()
        if (result is ApiResult.Ok) cache.keep(Answer.Methods, result)
    }

    /** The server's list is now at [revision]. */
    suspend fun follow(revision: Long) {
        if (!following.tryLock()) return
        try {
            if (cache.last(Answer.Methods)?.value?.revision != revision) refresh()
        } finally {
            following.unlock()
        }
    }
}
