package app.wattlark.attendant.queue

import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.Load
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.OrderVoid
import app.wattlark.attendant.api.Queue
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.ShopQueue
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.KeptRecord
import app.wattlark.attendant.records.LastAnswer
import app.wattlark.attendant.records.MadeClock
import app.wattlark.attendant.records.MadeTime
import app.wattlark.attendant.records.Others
import app.wattlark.attendant.records.RecordStore
import app.wattlark.attendant.records.ShopCache
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.entry
import app.wattlark.attendant.records.notIn
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine

/**
 * An order with this tablet's records in it; [unsent] are their keys. [after] is the last entry that the
 * server gave, which a new step names. [machines] say what the meters know, so without the server there are none.
 */
data class ShownOrder(val order: Order, val now: OrderNow, val machines: List<Load>, val after: String?, val unsent: Set<String>) {
    val which: Which get() = if (order.id == order.key) Which(key = order.key) else Which(id = order.id)

    val whichSale: Which get() = order.saleId?.let { Which(id = it) } ?: Which(key = order.key)

    /** What the machine that it is in does; null when nobody knows. */
    fun loadOf(run: RunNow): Load? = machines.find { it.run == run.run }

    /** The step that released the last of it; its reason is there when it was early or offline. */
    val release: OrderEntry? get() = now.release?.entry

    fun which(entry: OrderEntry) = if (entry.key in unsent) Which(key = entry.key) else Which(id = entry.id)

    /** By how its number starts, or by any part of its name, as on the web. */
    fun isFound(query: String): Boolean {
        val sought = query.trim()
        return order.number.toString().startsWith(sought) || order.name.orEmpty().contains(sought, ignoreCase = true)
    }
}

/** [queue] by stage, the longest there first; [released] of the last 30 days, the newest first. [queues] are those of the shop. */
data class ShownOrders(val queue: List<ShownOrder>, val released: List<ShownOrder>, val queues: List<ShopQueue> = emptyList())

/** The server's last lists with the effect of the records that they do not include yet (014 research R17). */
class ShownQueue(cache: ShopCache, store: RecordStore, clock: MadeClock, serverIsAway: Flow<Boolean>) {
    val orders: Flow<ShownOrders> = combine(
        cache.watchOrders(),
        store.records,
        serverIsAway,
        cache.watch(Answer.Prices),
    ) { (queue, released), records, away, prices ->
        val queues = lastKnown(queue, prices)
        val given = given(queue) { it.orders } + given(released) { it.orders }
        val orders = given.sortedByDescending { it.receivedMs }.distinctBy { it.order.id }
        val missing = store.notIn(minOf(queue?.through ?: 0, released?.through ?: 0), records)
        val sales = missing.filter { it.seq > (queue?.through ?: 0) }.toSet()
        missing.zip(clock.timesOf(missing))
            .fold(orders) { all, (record, time) -> all.after(record, time, isNew = record in sales, queues) }
            .map { it.shown(away, queues) }
            .let { all ->
                val (gone, here) = all.partition { it.now.stage == Stage.Released }
                ShownOrders(here.sortedWith(compareBy({ it.now.stage }, { it.now.sinceMs })), gone.sortedByDescending { it.now.sinceMs }, queues)
            }
    }
}

/** Both lists have the queues of the shop; an older server sends none. */
private fun lastKnown(queue: LastAnswer<Queue>?, prices: LastAnswer<Catalogue>?): List<ShopQueue> =
    listOfNotNull(queue?.let { it.receivedMs to it.value.queues }, prices?.let { it.receivedMs to it.value.queues })
        .filter { (_, queues) -> queues.isNotEmpty() }
        .maxByOrNull { (receivedMs, _) -> receivedMs }?.second
        ?: listOf(ORIGINAL_QUEUE.copy(hasServices = prices?.value?.items.orEmpty().any { it.tracked }))

/** [through] and [receivedMs] are of the list that it came with. */
private data class Edited(val order: Order, val through: Long, val receivedMs: Long, val after: String?, val unsent: Set<String> = emptySet())

private fun <T> given(answer: LastAnswer<T>?, orders: (T) -> List<Order>): List<Edited> =
    answer?.let { orders(it.value).map { order -> Edited(order, it.through, it.receivedMs, order.entries.lastOrNull()?.id) } }.orEmpty()

private fun Edited.shown(away: Boolean, queues: List<ShopQueue>): ShownOrder {
    val now = order.now(queues)
    val inside = now.runs.filter { it.state == RunState.In }.associate { it.run to it.machine?.id }
    return ShownOrder(order, now, order.machines.orEmpty().filter { !away && inside[it.run] == it.id }, after, unsent)
}

private fun List<Edited>.after(record: KeptRecord, time: MadeTime, isNew: Boolean, queues: List<ShopQueue>): List<Edited> {
    val made = record.made
    fun change(which: Which?, edit: (Order) -> Order) = edit(record, { it.isThe(which) }, edit)
    return when (val entry = record.entry()) {
        is Entry.SaleMade -> {
            val order = entry.order(made, time)?.takeIf { isNew && none { it.order.key == made.key } } ?: return this
            this + Edited(order, through = 0, time.ms, after = null, setOf(made.key))
        }
        is Entry.OrderMarked -> entry.steps.fold(this) { all, mark -> all.after(record, entry.order, mark, time, queues) }
        is Entry.OrderNamed -> change(entry.order) { it.copy(name = entry.name) }
        is Entry.StepUndone -> change(entry.order) { order ->
            val undone = entry.undoes.id ?: order.entries.firstOrNull { it.key == entry.undoes.key }?.id
            order.with(record, time) { copy(step = QueueStep.Undo, undoes = undone, reason = entry.reason, things = entry.things) }
        }
        is Entry.PhotoChanged -> change(entry.order) { it.with(entry) }
        is Entry.AddedToOrder -> change(entry.order) { it.with(entry, made.key, time.ms) }
        is Entry.OrderPaid -> change(entry.order) { it.with(entry) }
        is Entry.VoidAsked -> change(entry.order) { it.copy(void = it.void ?: OrderVoid.Requested) }
        is Entry.ShiftOpened, is Entry.ShiftClosed, is Entry.StockMoved, is Entry.UndoAsked, null -> this
    }
}

private fun List<Edited>.after(
    record: KeptRecord,
    which: Which,
    mark: Entry.OrderMarked.Mark,
    time: MadeTime,
    queues: List<ShopQueue>,
): List<Edited> {
    val emptied = if (mark.others == Others.TakenOut) takeOutOthers(record, which, mark.machine?.id, time, queues) else this
    return emptied.edit(record, { it.isThe(which) }) { order ->
        order.with(record, time) {
            val by = record.made.attendant.name.takeIf { mark.step in SAY_WHO }
            copy(
                step = mark.step, run = mark.run, machine = mark.machine, reason = mark.reason, by = by, queueId = mark.queueId,
                fromStepId = mark.fromStepId, toStepId = mark.toStepId, stepName = mark.stepName, things = mark.things,
            )
        }
    }
}

private val SAY_WHO = listOf(QueueStep.Started, QueueStep.Finished, QueueStep.Released)

private fun List<Edited>.takeOutOthers(record: KeptRecord, which: Which, machine: String?, time: MadeTime, queues: List<ShopQueue>): List<Edited> {
    fun Order.runsInIt(): List<Run> = now(queues).runs.filter { it.state == RunState.In && it.machine?.id == machine }.map { it.run }
    return edit(record, { !it.isThe(which) && it.runsInIt().isNotEmpty() }) { order ->
        order.runsInIt().fold(order) { all, run -> all.with(record, time) { copy(step = QueueStep.TakeOut, run = run) } }
    }
}

/** Changes the orders that [which] says, unless their list includes [record] already. */
private fun List<Edited>.edit(record: KeptRecord, which: (Order) -> Boolean, edit: (Order) -> Order) = map {
    if (record.seq > it.through && which(it.order)) it.copy(order = edit(it.order), unsent = it.unsent + record.made.key) else it
}

private fun Order.with(record: KeptRecord, time: MadeTime, say: OrderEntry.() -> OrderEntry): Order {
    val key = record.made.key
    return copy(entries = entries + OrderEntry("$key:${entries.size}", key, QueueStep.Named, tsMs = time.ms).say())
}
