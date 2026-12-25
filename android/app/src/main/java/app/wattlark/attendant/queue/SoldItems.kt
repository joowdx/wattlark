package app.wattlark.attendant.queue

import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.api.machine
import app.wattlark.attendant.records.Entry

// What was sold with an order (018 research R1). The server works out the same from the same lines, and
// both are tested over tests/fixtures/sold_items.json.

val Entry.SaleMade.soldItems: List<SoldItem>
    get() = lines.flatMap { line ->
        val inPackage = line.item.name.takeIf { line.kind == ItemKind.Package }
        line.contents.map { SoldItem(it.kind, it.item.name, it.quantity, inPackage, it.tracked) }
    }

/** A name for each wash, or each dry, in the order of their numbers. */
fun List<SoldItem>.runNames(kind: MachineKind): List<String> =
    filter { it.kind.machine == kind }.flatMap { sold -> List(sold.quantity.toInt()) { sold.name } }

/** What [run] was sold as. */
fun Order.nameOf(run: Run): String = items.runNames(run.kind).getOrNull(run.no - 1).orEmpty()

/** The same, with its number when the order has that name more than once: "Wash 2". */
fun Order.nameApart(run: Run): String = nameOf(run).let { name ->
    if (items.runNames(run.kind).count { it == name } > 1) "$name ${run.no}" else name
}

/** Washes, or dries, that were sold under one name. */
data class NamedRuns(val name: String, val runs: List<Run>)

fun Order.byName(runs: List<Run>): List<NamedRuns> =
    runs.groupBy { it.kind to nameOf(it) }.map { (sold, same) -> NamedRuns(sold.second, same) }

/** What can go in a machine next: the washes that wait, or with none the dries. */
val ShownOrder.nextByName: List<NamedRuns>
    get() {
        val waiting = now.unmarked.map { it.run }
        return order.byName(waiting.filter { it.kind == waiting.first().kind })
    }

/** Things that were bought in one package, or without one. */
data class Bought(val inPackage: String?, val items: List<SoldItem>)

val List<SoldItem>.boughtTogether: List<Bought>
    get() = fold(emptyList()) { all, item ->
        val last = all.lastOrNull()?.takeIf { it.inPackage == item.inPackage }
        if (last == null) all + Bought(item.inPackage, listOf(item)) else all.dropLast(1) + last.copy(items = last.items + item)
    }
