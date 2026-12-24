package app.wattlark.attendant.pay

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.api.PaymentMethods
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.FollowedAnswer
import app.wattlark.attendant.records.ShopCache
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map

/** What the shop takes besides cash, kept on the tablet and brought up to date when it changes (015 research R7). */
class PaymentMethodList(cache: ShopCache, ask: suspend () -> ApiResult<PaymentMethods>) {
    private val kept = FollowedAnswer(cache, Answer.Methods, PaymentMethods::revision, ask)

    /** Null until the list was received once. */
    val methods: Flow<List<PaymentMethod>?> = cache.watch(Answer.Methods).map { it?.value?.methods }

    suspend fun refresh() = kept.refresh()

    suspend fun follow(revision: Long) = kept.follow(revision)
}
