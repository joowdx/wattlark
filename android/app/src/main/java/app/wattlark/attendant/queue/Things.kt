package app.wattlark.attendant.queue

import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.ShopQueue
import app.wattlark.attendant.api.SoldAddOn
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.api.Thing
import app.wattlark.attendant.api.machine

// What was sold as the replay reads it. The server reads the same in src/services/order_states/things.rs.

/** A single item with the ids of the [queues] that it is in. */
data class SoldThing(val thing: Thing, val queues: List<String>)

/** [queues] are at least those that [things] and what was added name, in the order of the shop. */
data class Sold(val washes: Int, val dries: Int, val things: List<SoldThing>, val queues: List<ShopQueue>, val ms: Long)

/** What was added at [ms]: more to do for [to] in [queues], or more [runs]. [run] is the wash or dry that a single item [to] is, which can be out by itself. */
data class Extra(val ms: Long, val to: Thing, val queues: List<String>, val runs: List<Run> = emptyList(), val run: Run? = null)

/** How far it is, with the [queues] of the shop. */
fun Order.now(queues: List<ShopQueue>): OrderNow {
    val things = items.flatMapIndexed { at, item -> things(item, at, queues) }
    val extras = extras(queues)
    val named = (things.flatMap { it.queues } + extras.flatMap { it.queues }).distinct()
    val known = queues + (named - queues.map { it.id }.toSet()).map { if (it == ORIGINAL_QUEUE.id) ORIGINAL_QUEUE else queues.named(it) }
    val sold = Sold(items.runNames(MachineKind.Washer).size, items.runNames(MachineKind.Dryer).size, things, known, soldMs)
    return replay(sold, extras, entries)
}

/** The place of single item [piece] of what is number [at] in the order; an older record does not say its line. */
internal fun SoldItem.thing(at: Int, piece: Int) = Thing(line = line ?: (at + 1), part = part, piece = piece)

private fun things(item: SoldItem, at: Int, queues: List<ShopQueue>): List<SoldThing> {
    val with = item.addOns.filter { it.saleId == null && it.tracked }.groupBy { item.firstIn(it.piece) }
    return (1..item.quantity.toInt()).mapNotNull { piece ->
        val of = item.queueIn(queues) + with[piece].orEmpty().map { queues.named(it.queueId).id }
        SoldThing(item.thing(at, piece), of.distinct()).takeIf { of.isNotEmpty() }
    }
}

private fun SoldItem.queueIn(queues: List<ShopQueue>): List<String> = if (tracked) listOf(queues.named(queueId).id) else emptyList()

/** What was taken with number [with] of a package is with the first single item in it. */
internal fun SoldItem.firstIn(with: Int): Int {
    val each = packageLine?.let { quantity / it.quantity.coerceAtLeast(1) } ?: 1
    return (with - 1) * each.toInt() + 1
}

private fun Order.extras(queues: List<ShopQueue>): List<Extra> {
    val added = items.flatMapIndexed { at, item -> item.addOns.filter { it.saleId != null }.map { Triple(item, at, it) } }
    val ofSales = added.map { (_, _, addOn) -> addOn.saleId }.toSet()
    val times = additions.map { it.tsMs }.distinct().sorted()
    val msOf = sales.drop(1).filter { it.id in ofSales }.map { it.id }.zip(times).toMap()
    return added.map { (item, at, addOn) -> extra(item, at, addOn, msOf[addOn.saleId] ?: times.lastOrNull() ?: soldMs, queues) }
}

/** Without a queue of its own there is more to do for what it was added to. */
private fun Order.extra(item: SoldItem, at: Int, addOn: SoldAddOn, ms: Long, queues: List<ShopQueue>): Extra {
    val to = item.thing(at, item.firstIn(addOn.piece))
    val followed = items.withIndex().find { (_, it) -> it.line == item.line && it.tracked && (item.line != null || it == item) }
    return when {
        addOn.tracked -> Extra(ms, to, listOf(queues.named(addOn.queueId).id), run = runAt(at, item.firstIn(addOn.piece)))
        followed != null -> followed.value.let {
            val piece = it.firstIn(addOn.piece)
            Extra(ms, it.thing(followed.index, piece), it.queueIn(queues), run = runAt(followed.index, piece))
        }
        item.kind.machine != null -> Extra(ms, Thing(runOf(at, item.firstIn(addOn.piece))), emptyList())
        else -> Extra(ms, to, emptyList())
    }
}

private fun Order.runAt(at: Int, piece: Int): Run? = items[at].kind.machine?.let { runOf(at, piece) }

/** The wash or dry that is single item [piece] of what is number [at] in the order. */
internal fun Order.runOf(at: Int, piece: Int): Run {
    val kind = checkNotNull(items[at].kind.machine)
    return Run(kind, items.take(at).filter { it.kind.machine == kind }.sumOf { it.quantity }.toInt() + piece)
}
