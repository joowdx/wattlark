package app.wattlark.attendant.records

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.IconBackground
import app.wattlark.attendant.api.LaterPayment
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderNumberList
import app.wattlark.attendant.api.OrderVoid
import app.wattlark.attendant.api.PaymentMethods
import app.wattlark.attendant.api.Queue
import app.wattlark.attendant.api.RecordKind
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.ReleasedOrders
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.api.Stock
import app.wattlark.attendant.api.StockEntries
import app.wattlark.attendant.queue.change
import app.wattlark.attendant.queue.order
import app.wattlark.attendant.queue.waitingForOwner
import app.wattlark.attendant.queue.with
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.onStart
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.serialization.KSerializer
import kotlinx.serialization.Serializable
import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.decodeFromJsonElement

/** The answers that the tablet still needs while the server is away. */
sealed class Answer<T : Any>(val name: String, val shape: KSerializer<T>) {
    /** The price list with the machines. */
    data object Prices : Answer<Catalogue>("prices", Catalogue.serializer())

    /** Which setup of the shop [Prices] has at least (028). */
    data object Setup : Answer<KeptSetup>("setup", KeptSetup.serializer())

    data object Units : Answer<Stock>("units", Stock.serializer())

    /** The shop's name, currency and time zone. */
    data object ThisShop : Answer<Shop>("shop", Shop.serializer())

    /** The shop's icon, with its picture (020). */
    data object Icon : Answer<KeptIcon>("shop_icon", KeptIcon.serializer())

    /** What the shop takes besides cash, with the payment codes. */
    data object Methods : Answer<PaymentMethods>("payment_methods", PaymentMethods.serializer())

    /** The orders that wait or are being washed, dried and folded. */
    data object InQueue : Answer<Queue>("queue", Queue.serializer())

    /** The orders fetched in the last 30 days. */
    data object Released : Answer<ReleasedOrders>("released_orders", ReleasedOrders.serializer())

    /** This tablet's numbers for new orders. */
    data object OrderNumbers : Answer<OrderNumberList>("order_numbers", OrderNumberList.serializer())

    /** The open shift of one attendant, with its sales. */
    data class OpenShift(val userId: String) : Answer<Shift>("open_shift:$userId", Shift.serializer())

    /** Whose shift is open in the shop; only one can be. */
    data object ShiftInShop : Answer<Holder>("shift_in_shop", Holder.serializer())
}

@Serializable
data class KeptSetup(val revision: Long)

/** [picture] is a WebP in base64. */
@Serializable
data class KeptIcon(val version: String, val background: IconBackground, val picture: String)

/** Null when no shift is open. */
@Serializable
data class Holder(val attendant: Ref?)

/** [through] is the last record of this tablet that [value] includes; [receivedMs] is the server's time. */
data class LastAnswer<T>(val value: T, val through: Long, val receivedMs: Long)

/** The two lists that an order is in one of, as they were at the same moment. */
data class OrderLists(val queue: LastAnswer<Queue>?, val released: LastAnswer<ReleasedOrders>?)

/** Keeps the last answer of each kind on the tablet, and in memory when there is no room for it. */
class ShopCache(private val store: RecordStore, private val clock: MadeClock) {
    /** Null for an answer that the tablet does not have. */
    private val known = MutableStateFlow<Map<String, LastAnswer<*>?>>(emptyMap())
    private val turn = Mutex()

    /** An answer older than the one here, overtaken on its way, changes nothing. */
    suspend fun <T : Any> keep(answer: Answer<T>, result: ApiResult.Ok<T>) = turn.withLock {
        val new = LastAnswer(result.value, result.through ?: 0, clock.now().ms)
        if (new.through >= (find(answer)?.through ?: 0)) put(answer, new)
    }

    /** Null when it was never received, or by an app whose shapes were different. */
    suspend fun <T : Any> last(answer: Answer<T>): LastAnswer<T>? = turn.withLock { find(answer) }

    fun <T : Any> watch(answer: Answer<T>): Flow<LastAnswer<T>?> =
        known.onStart { last(answer) }.filter { answer.name in it }.map { it.of(answer) }.distinctUntilChanged()

    fun watchOrders(): Flow<OrderLists> = known
        .onStart {
            last(Answer.InQueue)
            last(Answer.Released)
        }
        .filter { Answer.InQueue.name in it && Answer.Released.name in it }
        .map { OrderLists(it.of(Answer.InQueue), it.of(Answer.Released)) }
        .distinctUntilChanged()

    /** The server said that there is none, when [seen] was here; something newer stays. */
    suspend fun <T : Any> drop(answer: Answer<T>, seen: LastAnswer<T>?) = turn.withLock { if (find(answer) == seen) remove(answer) }

    /** For a new enrolment, whose shop may be another. */
    suspend fun clear() = turn.withLock {
        store.clearCache()
        known.update { all -> all.mapValues { null } }
    }

    /**
     * The server stored [record] and answered with [body]; what is here then includes it. The body of
     * one that came before a rebuild is empty.
     */
    suspend fun include(record: KeptRecord, body: JsonObject) = turn.withLock {
        val ownShift = Answer.OpenShift(record.made.attendant.id)
        when (record.made.kind) {
            RecordKind.ShiftOpen -> body.read<Shift>()?.let {
                put(ownShift, LastAnswer(it, record.seq, clock.now().ms))
                hold(record.made.attendant, record.seq)
            }
            RecordKind.ShiftClose -> {
                remove(ownShift)
                hold(null, record.seq)
            }
            RecordKind.Sale -> {
                useNumber(record)
                body.read<Sale>()?.let { sale ->
                    change(ownShift, record.seq) { it.withSale(sale) }
                    changeUnits(sale.onHand, record.seq)
                    (record.entry() as? Entry.AddedToOrder)?.let { added ->
                        changeOrder(added.order, record.seq) { it.with(added, record.made.key, sale.tsMs, sale.id) }
                    }
                    sale.order?.let { made -> changeQueue(record.newOrder(sale)?.copy(id = made.id), record.seq) }
                }
            }
            RecordKind.VoidRequest -> (record.entry() as? Entry.VoidAsked)?.let { asked ->
                change(ownShift, record.seq) { it.withVoidAsked(asked.sale) }
                changeOrder(asked.order, record.seq) { it.copy(void = it.void ?: OrderVoid.Requested) }
            }
            RecordKind.Stock -> body.read<StockEntries>()?.let { stored ->
                changeUnits(stored.onHand, record.seq, counted = stored.entries.filter { it.counted != null }.associate { it.itemId to it.tsMs })
            }
            RecordKind.Queue -> body.read<Order>()?.let { changeQueue(it, record.seq) }
            RecordKind.Photos -> {
                body.read<Order>()?.let { changeQueue(it, record.seq) }
                (record.entry() as? Entry.PhotoChanged)?.let { made -> change(ownShift, record.seq) { it.with(made) } }
            }
            RecordKind.Payment -> body.read<LaterPayment>()?.let { taken ->
                val paid = record.entry() as? Entry.OrderPaid
                change(ownShift, record.seq) { it.withPayment(taken.copy(amountMinor = paid?.amountMinor ?: taken.amountMinor), paid?.sales.orEmpty()) }
                changeOrder(Which(id = taken.order.id), record.seq) { if (paid == null) it.copy(owedMinor = null) else it.with(paid) }
            }
            RecordKind.PaymentUndo -> (record.entry() as? Entry.UndoAsked)?.let { asked ->
                change(ownShift, record.seq) { it.withUndoAsked(asked.payment) }
            }
        }
        Unit
    }

    /** The owner decides about [record]. The number of a held sale is on a bag, so no other order gets it. */
    suspend fun held(record: KeptRecord) = turn.withLock {
        useNumber(record)
        (record.entry() as? Entry.PhotoChanged)?.let { asked ->
            changeOrder(asked.order, record.seq) { it.waitingForOwner(asked) }
            change(Answer.OpenShift(record.made.attendant.id), record.seq) { it }
        }
        Unit
    }

    /**
     * A step was [refused] because the order had changed, with how it is now. The list is asked for again
     * at the next contact, since it may hold something newer than this.
     */
    suspend fun correct(refused: JsonObject) = turn.withLock {
        val order = (refused["order"] as? JsonObject)?.read<Order>() ?: return@withLock
        put(
            find(Answer.InQueue)?.let { New(Answer.InQueue, it.copy(value = it.value.with(order).copy(revision = ASK_AGAIN))) },
            find(Answer.Released)?.let { New(Answer.Released, it.copy(value = it.value.with(order).copy(releasedRevision = ASK_AGAIN))) },
        )
    }

    private suspend fun changeQueue(order: Order?, seq: Long) {
        if (order == null) return
        put(changed(Answer.InQueue, seq) { it.with(order) }, changed(Answer.Released, seq) { it.with(order) })
    }

    private suspend fun changeOrder(which: Which?, seq: Long, edit: (Order) -> Order) {
        change(Answer.InQueue, seq) { it.copy(orders = it.orders.change(which, edit)) }
        change(Answer.Released, seq) { it.copy(orders = it.orders.change(which, edit)) }
    }

    private suspend fun useNumber(record: KeptRecord) {
        val used = (record.entry() as? Entry.SaleMade)?.number ?: return
        change(Answer.OrderNumbers, record.seq) { it.copy(numbers = it.numbers - used) }
    }

    private suspend fun hold(shift: Ref?, seq: Long) {
        if ((find(Answer.ShiftInShop)?.through ?: 0) < seq) put(Answer.ShiftInShop, LastAnswer(Holder(shift), seq, clock.now().ms))
    }

    private suspend fun changeUnits(onHand: Map<String, Long>, seq: Long, counted: Map<String, Long> = emptyMap()) {
        change(Answer.Prices, seq) { all ->
            all.copy(items = all.items.map { item -> onHand[item.id]?.let { item.copy(onHand = it, belowZero = it < 0) } ?: item })
        }
        change(Answer.Units, seq) { all ->
            Stock(
                all.items.map { item ->
                    onHand[item.id]?.let { item.copy(onHand = it, belowZero = it < 0, lastCountMs = counted[item.id] ?: item.lastCountMs) } ?: item
                },
            )
        }
    }

    private suspend fun <T : Any> change(answer: Answer<T>, seq: Long, edit: (T) -> T) = put(changed(answer, seq, edit))

    private suspend fun <T : Any> changed(answer: Answer<T>, seq: Long, edit: (T) -> T): New<T>? =
        find(answer)?.takeIf { it.through < seq }?.let { New(answer, it.copy(value = edit(it.value), through = seq)) }

    private suspend fun <T : Any> find(answer: Answer<T>): LastAnswer<T>? {
        if (answer.name !in known.value) {
            val kept = store.cached(answer.name)
            val value = kept?.let { read(answer.shape, it.json) }
            known.update { all -> all + (answer.name to value?.let { LastAnswer(it, kept.through, kept.receivedMs) }) }
        }
        return known.value.of(answer)
    }

    private suspend fun <T : Any> put(answer: Answer<T>, last: LastAnswer<T>) = put(New(answer, last))

    /** Whoever watches sees all of [new] at once: an order that goes from one list to the other is never in neither. */
    private suspend fun put(vararg new: New<*>?) {
        val all = new.filterNotNull()
        all.forEach { ifThereIsRoom { store.keep(it.answer.name, it.cached()) } }
        known.update { known -> known + all.associate { it.answer.name to it.last } }
    }

    private suspend fun remove(answer: Answer<*>) {
        ifThereIsRoom { store.dropCached(answer.name) }
        known.update { it + (answer.name to null) }
    }

    private class New<T : Any>(val answer: Answer<T>, val last: LastAnswer<T>) {
        fun cached() = Cached(ApiJson.encodeToString(answer.shape, last.value), last.through, last.receivedMs)
    }

    private companion object {
        /** No revision of the server's. */
        const val ASK_AGAIN = -1L
    }
}

@Suppress("UNCHECKED_CAST")
private fun <T : Any> Map<String, LastAnswer<*>?>.of(answer: Answer<T>) = this[answer.name] as LastAnswer<T>?

private fun KeptRecord.newOrder(sale: Sale): Order? =
    (entry() as? Entry.SaleMade)?.order(made, MadeTime(sale.tsMs, sale.timeCertain))

private fun <T> read(shape: KSerializer<T>, json: String): T? = try {
    ApiJson.decodeFromString(shape, json)
} catch (_: SerializationException) {
    null
}

private inline fun <reified T> JsonObject.read(): T? = try {
    ApiJson.decodeFromJsonElement<T>(this)
} catch (_: SerializationException) {
    null
}

/** For what the server has, or gives again: losing it must not stop the screen that needs it. */
internal inline fun ifThereIsRoom(write: () -> Unit) = try {
    write()
} catch (_: NotSaved) {
}
