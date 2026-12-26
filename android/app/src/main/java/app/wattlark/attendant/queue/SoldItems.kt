package app.wattlark.attendant.queue

import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.ItemPhoto
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderVoid
import app.wattlark.attendant.api.PackageLine
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.SoldAddOn
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.api.SoldPhoto
import app.wattlark.attendant.api.machine
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.sale.SoldOne
import app.wattlark.attendant.sale.SoldPlace

// What was sold with an order (018 research R1). The server works out the same from the same lines, and
// both are tested over tests/fixtures/sold_items.json.

val Entry.SaleMade.soldItems: List<SoldItem>
    get() = lines.flatMapIndexed { i, line ->
        val sold = line.takeIf { it.kind == ItemKind.Package }
        val packageLine = sold?.let { PackageLine(lineNo = i + 1, it.item.id, it.quantity) }
        line.contents.mapIndexed { at, it ->
            SoldItem(
                it.kind, it.item.name, it.quantity, sold?.item?.name, it.item.id, packageLine, it.tracked, it.photos.shown, it.noPhoto,
                line = i + 1, part = sold?.let { at + 1 }, it.asksPhoto,
                addOns = if (at == 0) line.addOns.map { addOn -> addOn.sold() } else emptyList(),
            )
        }
    }

private fun Entry.SaleMade.AddOn.sold() = SoldAddOn(piece, item.id, item.name, kind, quantity, tracked = tracked)

/** As the server gives them once it has the sale. */
val List<SoldPhoto>.shown: List<ItemPhoto> get() = map { ItemPhoto(sha256 = it.sha256, state = PhotoState.Waiting, piece = it.piece) }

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

/** Things that were bought in packages of one name, or without one; the same thing is one of them, with how many. */
data class Bought(val inPackage: BoughtPackage?, val items: List<SoldItem>)

/** Without an item and a quantity when the order was kept before it had them. */
data class BoughtPackage(val name: String, val itemId: String?, val quantity: Long?)

val List<SoldItem>.boughtTogether: List<Bought>
    get() = groupBy { it.inPackage }.map { (inPackage, items) -> Bought(inPackage?.let { items.packageOf(it) }, items.sameTogether()) }

/** What is followed in the queue as a service, each name once. */
val Order.services: List<SoldItem> get() = items.filter { it.isFollowed }.sameTogether()

/** Those that are not finished yet. */
val ShownOrder.unfinishedServices: List<SoldItem>
    get() = if (now.services?.stage in listOf(Stage.ToDo, Stage.InProgress)) order.services else emptyList()

/** Each single one of what [item] adds up, numbered through all the lines and packages that it was sold in. */
fun Order.onesOf(item: SoldItem): List<SoldOne> {
    val same = items.filter { it.kind == item.kind && it.name == item.name && it.inPackage == item.inPackage }
    val pieces = same.flatMap { sold -> (1..sold.quantity.toInt()).map { sold to it } }
    return pieces.mapIndexed { at, (sold, piece) ->
        val photos = sold.photos.filter { it.piece == piece }
        SoldOne(
            sold.name, (at + 1).takeIf { pieces.size > 1 }, photos, sold.noPhoto.takeIf { photos.isEmpty() }, sold.asksPhoto,
            sold.line?.let { SoldPlace(it, sold.part, piece) },
        )
    }
}

/** The part of the order whose start closes its photos. */
val SoldItem.orderPart: OrderPart?
    get() = when {
        kind.machine != null -> OrderPart.Laundry
        tracked -> OrderPart.Services
        else -> null
    }

/** Whether the photos of [item] can be changed now (021 AS4-15). */
fun ShownOrder.canChangePhotos(item: SoldItem): Boolean =
    item.asksPhoto != Asks.No && order.void != OrderVoid.Voided && item.orderPart?.let { now.photosOpen(it) } == true

val ShownOrder.canChangeAnyPhotos: Boolean get() = order.items.any(::canChangePhotos)

private fun List<SoldItem>.sameTogether(): List<SoldItem> =
    groupBy { it.kind to it.name }.values.map { same ->
        same.first().copy(
            quantity = same.sumOf(SoldItem::quantity),
            photos = same.flatMap(SoldItem::photos),
            noPhoto = same.firstNotNullOfOrNull(SoldItem::noPhoto),
            changeWaiting = same.any(SoldItem::changeWaiting),
        )
    }

private fun List<SoldItem>.packageOf(name: String): BoughtPackage {
    val lines = mapNotNull { it.packageLine }.distinctBy { it.lineNo }
    return BoughtPackage(name, lines.firstOrNull()?.itemId, lines.sumOf { it.quantity }.takeIf { lines.isNotEmpty() })
}
