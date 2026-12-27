package app.wattlark.attendant.records

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Catalogue

/** The price list is asked for again when the owner changed a queue or the order of the kinds (028 research R11). */
class FollowedSetup(private val cache: ShopCache, private val ask: suspend () -> ApiResult<Catalogue>) {
    /** The server's is now at [revision]; null from one that does not say. */
    suspend fun follow(revision: Long?) {
        if (revision == null || cache.last(Answer.Setup)?.value?.revision == revision) return
        val result = ask()
        if (result !is ApiResult.Ok) return
        cache.keep(Answer.Prices, result)
        cache.keep(Answer.Setup, ApiResult.Ok(KeptSetup(revision), result.through))
    }
}
