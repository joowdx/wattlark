package app.wattlark.attendant.queue

import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.SoldAddOn
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.api.Thing
import app.wattlark.attendant.api.machine

// The things of an order as the screens name them and as they go home (028).

/** One single item. [number] is its place among all of its name in the order, null for the only one. */
data class Single(val thing: Thing, val item: SoldItem, val number: Int?, val addOns: List<SoldAddOn>) {
    val label: String get() = listOfNotNull(item.name, number).joinToString(" ")

    /** With only its own photos. */
    val pictured: SoldItem get() = item.copy(photos = item.photos.filter { it.piece == thing.piece })
}

val Order.singles: List<Single>
    get() {
        val ones = items.flatMapIndexed { at, item -> (1..item.quantity.toInt()).map { piece -> item to item.thing(at, piece) } }
        val same = ones.groupBy({ (item, _) -> item.name }, { (_, thing) -> thing })
        return ones.map { (item, thing) ->
            val named = same.getValue(item.name)
            val addOns = item.addOns.filter { item.firstIn(it.piece) == thing.piece }
            Single(thing, item, (named.indexOf(thing) + 1).takeIf { named.size > 1 }, addOns)
        }
    }

fun Order.singlesOf(things: List<Thing>): List<Single> = singles.filter { it.thing in things }

/** What goes home by itself: a load with its wash and its dry, or a single item, also when several queues have it. */
data class Parcel(val things: List<Thing>, val isReady: Boolean)

/** Those that are still in the shop. */
val OrderNow.parcels: List<Parcel>
    get() {
        val loads = loads.map { load -> load.runs.filter { it.released == null }.map { Thing(it.run) } }.filter { it.isNotEmpty() }
        return (loads + left.filterNot { it.isRun }.map { listOf(it) }).map { things -> Parcel(things, things.all(::isReady)) }
    }

/** Those of [queueId] that are at [step] now, by whichever tablet. */
fun OrderNow.thingsAt(queueId: String, step: String): List<ThingNow> = partOf(queueId)?.here.orEmpty().filter { it.step == step }

/** Whether number [piece] of [sold], what is number [at] in the order, went home; a package did when all in it did that is followed. */
internal fun Order.isOut(now: OrderNow, of: Extended, sold: SoldItem, piece: Int): Boolean {
    val at = items.indexOf(sold)
    val things = when {
        of.kind == ItemKind.Package -> thingsInPackage(sold, piece)
        sold.kind.machine != null -> listOf(Thing(runOf(at, piece)))
        else -> listOf(sold.thing(at, piece))
    }
    val followed = now.things.filter { it in things }
    return followed.isNotEmpty() && followed.none { it in now.left }
}

private fun Order.thingsInPackage(first: SoldItem, number: Int): List<Thing> = items.withIndex()
    .filter { (_, item) -> item.packageLine != null && item.packageLine.lineNo == first.packageLine?.lineNo }
    .flatMap { (at, item) ->
        val pieces = item.firstIn(number)..<item.firstIn(number + 1)
        pieces.map { if (item.kind.machine != null) Thing(runOf(at, it)) else item.thing(at, it) }
    }
