package app.wattlark.attendant.queue

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.OrderNumberList
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.KeptRecord
import app.wattlark.attendant.records.RecordStore
import app.wattlark.attendant.records.ShopCache
import app.wattlark.attendant.records.entry
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.sync.Mutex

/** The numbers that only this tablet gives to orders, so that a sale has its number without the server (014 research R4). */
class OrderNumbers(private val cache: ShopCache, store: RecordStore, private val ask: suspend () -> ApiResult<OrderNumberList>) {
    private val filling = Mutex()

    private val unused: Flow<List<Long>> = combine(cache.watch(Answer.OrderNumbers), store.records) { kept, records ->
        kept?.value?.numbers.orEmpty() - records.numbers()
    }

    /** For the next order; null when none is left. */
    val next: Flow<Long?> = unused.map { it.firstOrNull() }.distinctUntilChanged()

    /** Asks for more when few are left. */
    suspend fun fill() {
        if (!filling.tryLock()) return
        try {
            if (unused.first().size >= ENOUGH) return
            val result = ask()
            if (result is ApiResult.Ok) cache.keep(Answer.OrderNumbers, result)
        } finally {
            filling.unlock()
        }
    }

    private companion object {
        const val ENOUGH = 150
    }
}

private fun List<KeptRecord>.numbers() = mapNotNull { (it.entry() as? Entry.SaleMade)?.number }.toSet()
