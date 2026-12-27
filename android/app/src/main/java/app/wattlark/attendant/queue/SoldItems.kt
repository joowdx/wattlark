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
import app.wattlark.attendant.sale.Asked
import app.wattlark.attendant.sale.AskedOne
import app.wattlark.attendant.sale.SoldOne
import app.wattlark.attendant.sale.SoldPlace
import app.wattlark.attendant.sale.askedOf

// What was sold with an order (018 research R1). The server works out the same from the same lines, and
// both are tested over tests/fixtures/sold_items.json.

val Entry.SaleMade.soldItems: List<SoldItem>
    get() = lines.flatMapIndexed { i, line ->
        val sold = line.takeIf { it.kind == ItemKind.Package }
        val packageLine = sold?.let { PackageLine(lineNo = i + 1, it.item.id, it.quantity) }
        line.contents.mapIndexed { at, it ->
            val isFirst = at == 0
            SoldItem(
                it.kind, it.item.name, it.quantity, sold?.item?.name, it.item.id,
                if (isFirst) packageLine?.copy(photos = line.photos.shown) else packageLine, it.tracked, it.photos.shown, it.noPhoto,
                line = i + 1, part = sold?.let { at + 1 }, it.asksPhoto,
                addOns = if (isFirst) line.addOns.map { addOn -> addOn.sold() }.sortedBy { addOn -> addOn.piece } else emptyList(),
                queueId = it.queueId,
            )
        }
    }

private fun Entry.SaleMade.AddOn.sold() = SoldAddOn(piece, item.id, item.name, kind, quantity, tracked = tracked, asksPhoto = asksPhoto, noPhoto = noPhoto, queueId = queueId)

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

/**
 * Without an item and a quantity when the order was kept before it had them. [addOns] and [photos] are of the
 * packages themselves, numbered through all of them.
 */
data class BoughtPackage(
    val name: String,
    val itemId: String?,
    val quantity: Long?,
    val addOns: List<SoldAddOn> = emptyList(),
    val photos: List<ItemPhoto> = emptyList(),
) {
    /** Each single package. */
    val ones: List<SoldOne>
        get() = (1..(quantity ?: 0).toInt()).map { piece ->
            val own = photos.filter { it.piece == piece }
            val asked = askedOf(Asked(Asks.No), addOns.askedOf(piece), own.size)
            SoldOne(name, piece.takeIf { quantity != 1L }, own, asked.noPhoto.takeIf { own.isEmpty() })
        }
}

val List<SoldItem>.boughtTogether: List<Bought>
    get() = groupBy { it.inPackage }.map { (inPackage, items) -> Bought(inPackage?.let { items.packageOf(it) }, items.sameTogether()) }

/** What was taken on top in an order, each name once: the first two are [shown], and how many [more] there are. */
data class AddOnNames(val all: List<String>) {
    val shown: List<String> get() = all.take(2)
    val more: Int get() = all.size - shown.size
}

val Order.addOnNames: AddOnNames get() = AddOnNames(items.flatMap { it.addOns }.map { it.itemName }.distinct())

/** What is followed in the queue as a service, each name once. */
val Order.services: List<SoldItem> get() = items.filter { it.hasService }.sameTogether()

/** Those that are not finished yet. */
val ShownOrder.unfinishedServices: List<SoldItem>
    get() = if (now.services?.stage in listOf(Stage.ToDo, Stage.InProgress)) order.services else emptyList()

/** Each single one of what [item] adds up, numbered through all the lines and packages that it was sold in. */
fun Order.onesOf(item: SoldItem): List<SoldOne> {
    val same = items.filter { it.kind == item.kind && it.name == item.name && it.inPackage == item.inPackage }
    val pieces = same.flatMap { sold -> (1..sold.quantity.toInt()).map { sold to it } }
    return pieces.mapIndexed { at, (sold, piece) ->
        val photos = sold.photos.filter { it.piece == piece }
        val asked = sold.asked(piece, photos.size)
        SoldOne(
            sold.name, (at + 1).takeIf { pieces.size > 1 }, photos, asked.noPhoto.takeIf { photos.isEmpty() }, asked.photo,
            sold.line?.takeIf { asked.photo != Asks.No }?.let { SoldPlace(it, sold.part, piece) },
        )
    }
}

private fun SoldItem.asked(piece: Int, photos: Int): AskedOne =
    askedOf(Asked(asksPhoto, noPhoto = noPhoto), ownAddOns.askedOf(piece), photos)

private fun List<SoldAddOn>.askedOf(piece: Int): List<Asked> = filter { it.piece == piece }.map { Asked(it.asksPhoto, noPhoto = it.noPhoto) }

/** Whether any single one of it takes photos. */
private val SoldItem.takesPhotos: Boolean get() = asksPhoto != Asks.No || ownAddOns.any { it.asksPhoto != Asks.No }

/** The part of the order whose start closes its photos. */
val SoldItem.orderPart: OrderPart?
    get() = when {
        kind.machine != null -> OrderPart.Laundry
        isFollowed -> OrderPart.Services
        else -> null
    }

/** Whether the photos of [item] can be changed now (021 AS4-15). */
fun ShownOrder.canChangePhotos(item: SoldItem): Boolean =
    item.takesPhotos && order.void != OrderVoid.Voided && item.orderPart?.let { now.photosOpen(it) } == true

val ShownOrder.canChangeAnyPhotos: Boolean get() = order.items.any(::canChangePhotos)

private fun List<SoldItem>.sameTogether(): List<SoldItem> =
    groupBy { it.kind to it.name }.values.map { same ->
        same.first().copy(
            quantity = same.sumOf(SoldItem::quantity),
            photos = same.flatMap(SoldItem::photos),
            noPhoto = same.firstNotNullOfOrNull(SoldItem::noPhoto),
            changeWaiting = same.any(SoldItem::changeWaiting),
            addOns = same.withCountBefore(SoldItem::quantity).flatMap { (sold, before) -> sold.ownAddOns.after(before) },
        )
    }

private fun List<SoldItem>.packageOf(name: String): BoughtPackage {
    val firsts = firstsOf(name)
    val numbered = firsts.withCountBefore { it.packages }
    return BoughtPackage(
        name,
        firsts.firstOrNull()?.packageLine?.itemId,
        firsts.sumOf { it.packages }.takeIf { firsts.isNotEmpty() },
        numbered.flatMap { (first, before) -> first.addOns.after(before) },
        numbered.flatMap { (first, before) -> first.packageLine?.photos.orEmpty().map { it.copy(piece = before + it.piece) } },
    )
}

private val SoldItem.packages: Long get() = packageLine?.quantity ?: 0

/** The first item of each line with the package [name]: it has the add-ons and photos of the package. */
internal fun List<SoldItem>.firstsOf(name: String): List<SoldItem> =
    filter { it.inPackage == name && it.packageLine != null && (it.part ?: 1) == 1 }.distinctBy { it.packageLine?.lineNo }

/** Each with how many single ones there are in those before it. */
private fun List<SoldItem>.withCountBefore(count: (SoldItem) -> Long): List<Pair<SoldItem, Int>> =
    zip(runningFold(0) { sum, sold -> sum + count(sold).toInt() })

private fun List<SoldAddOn>.after(before: Int): List<SoldAddOn> = map { it.copy(piece = before + it.piece) }
