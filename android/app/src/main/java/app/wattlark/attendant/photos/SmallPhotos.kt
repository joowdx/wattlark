package app.wattlark.attendant.photos

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ItemPhoto
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.ShownOrders
import app.wattlark.attendant.records.MadeClock
import java.io.IOException
import kotlin.time.Duration.Companion.days
import kotlin.time.Duration.Companion.hours
import kotlin.time.Duration.Companion.milliseconds
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import okhttp3.ResponseBody

/**
 * The small photos of the orders in the queue and among the released, sealed on the tablet so that the lists have
 * them without a connection (021 research R18). Each goes with its order, and at the latest 90 days after the
 * sale while nobody can say whether the order is still there (SC-007).
 */
class SmallPhotos(
    private val files: PhotoFiles,
    orders: Flow<ShownOrders>,
    private val connected: Flow<Boolean>,
    private val clock: MadeClock,
    private val disk: CoroutineDispatcher = Dispatchers.IO,
    private val ask: suspend (id: String) -> ApiResult<ResponseBody>,
) {
    private val needed = combine(orders, connected, ::Pair)

    /** The app on screen and the background job may both be at it. */
    private val turn = Mutex()

    /** Again after each change, and each hour for the age and for those that did not come. */
    suspend fun keepUpToDate() = needed.collectLatest { (orders, connected) ->
        while (true) {
            bringUpToDate(orders, connected)
            delay(1.hours)
        }
    }

    suspend fun bringUpToDate() = needed.first().let { (orders, connected) -> bringUpToDate(orders, connected) }

    /** From the tablet, or else from the server, for a sale whose order is in no list too. */
    suspend fun picture(photo: ItemPhoto): ByteArray? = read(photo.sha256) ?: if (connected.first()) photo.askedFrom(ask) else null

    private suspend fun bringUpToDate(orders: ShownOrders, connected: Boolean) = turn.withLock {
        val wanted = (orders.queue + orders.released)
            .filter { connected || !it.isOld() }
            .flatMap { it.order.items }
            .flatMap { it.photos }
            .filter { it.state != PhotoState.Missing && it.state != PhotoState.Erased }
        val here = withContext(disk) {
            (files.keys - wanted.map { it.sha256 }.toSet()).forEach(files::erase)
            files.keys
        }
        if (connected) load(wanted.filter { it.isHere && it.sha256 !in here }.distinctBy { it.sha256 })
    }

    private suspend fun load(photos: List<ItemPhoto>) {
        for (photo in photos) {
            when (val answer = ask(photo.id ?: continue)) {
                is ApiResult.Ok -> withContext(disk) { files.write(photo.sha256, answer.value.bytes()) }
                // The next one would do no better.
                is ApiResult.Unreachable -> return
                else -> Unit
            }
        }
    }

    private suspend fun read(sha256: String): ByteArray? = withContext(disk) {
        try {
            files.read(sha256)
        } catch (_: IOException) {
            null
        }
    }

    private suspend fun ShownOrder.isOld() = (clock.now().ms - order.soldMs).milliseconds > LONGEST_WITHOUT_SERVER

    private companion object {
        val LONGEST_WITHOUT_SERVER = 90.days
    }
}

private val ItemPhoto.isHere get() = state == PhotoState.Here

/** Null when the server does not have it, or does not answer. */
internal suspend fun ItemPhoto.askedFrom(server: suspend (id: String) -> ApiResult<ResponseBody>): ByteArray? =
    id?.takeIf { isHere }?.let { (server(it) as? ApiResult.Ok)?.value?.bytes() }
