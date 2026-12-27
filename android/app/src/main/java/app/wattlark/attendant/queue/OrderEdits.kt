package app.wattlark.attendant.queue

import app.wattlark.attendant.api.ItemPhoto
import app.wattlark.attendant.api.NoPhoto
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.api.Queue
import app.wattlark.attendant.api.ReleasedOrders
import app.wattlark.attendant.api.SoldAddOn
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.MadeTime
import app.wattlark.attendant.records.NewRecord
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.sale.SoldPlace

/** The order as the server answered a step; one without machines left the queue. */
internal fun Queue.with(order: Order) = copy(orders = if (order.machines == null) orders.without(order) else orders.with(order))

internal fun ReleasedOrders.with(order: Order): ReleasedOrders {
    val released = order.machines == null && order.now(emptyList()).stage == Stage.Released
    return copy(orders = if (released) orders.with(order) else orders.without(order))
}

internal fun List<Order>.with(order: Order) = if (any { it.id == order.id }) map { if (it.id == order.id) order else it } else this + order

private fun List<Order>.without(order: Order) = filterNot { it.id == order.id }

internal fun List<Order>.change(which: Which?, edit: (Order) -> Order) = map { if (it.isThe(which)) edit(it) else it }

internal fun Order.isThe(which: Which?) = which != null && (id == which.id || which.key != null && key == which.key)

internal fun Order.with(change: Entry.PhotoChanged) = changing(change.place) { item ->
    val photos = item.photos.with(change)
    item.copy(
        photos = photos,
        noPhoto = item.noPhoto.stillOf(photos, item.quantity),
        addOns = if (item.inPackage == null) item.addOns.map { it.stillWithout(photos) } else item.addOns,
    )
}

/** Its reason goes once its single item has one of [photos]. */
private fun SoldAddOn.stillWithout(photos: List<ItemPhoto>) = if (photos.any { it.piece == piece }) copy(noPhoto = null) else this

/** Until the next list from the server says it. */
internal fun Order.waitingForOwner(change: Entry.PhotoChanged) = changing(change.place) { it.copy(changeWaiting = true) }

private fun Order.changing(place: SoldPlace, edit: (SoldItem) -> SoldItem) =
    copy(items = items.map { if (it.line == place.line && it.part == place.part) edit(it) else it })

/** A new photo comes in the place of the one that goes; nothing changes when that one is not there. */
internal fun List<ItemPhoto>.with(change: Entry.PhotoChanged): List<ItemPhoto> {
    val piece = change.place.piece
    val added = listOfNotNull(change.adds?.let { ItemPhoto(sha256 = it.sha256, state = PhotoState.Waiting, piece = piece) })
    if (change.removes == null) return this + added
    val gone = find { it.piece == piece && it.sha256 == change.removes }
    return flatMap { if (it == gone) added else listOf(it) }
}

/** The reason stays while one of so many single items has none of [photos]. */
internal fun NoPhoto?.stillOf(photos: List<ItemPhoto>, items: Long): NoPhoto? =
    takeIf { (1..items.toInt()).any { piece -> photos.none { it.piece == piece } } }

/** The order that the sale makes, under the key of its record until the server gives it an id; null without one. */
internal fun Entry.SaleMade.order(made: NewRecord, time: MadeTime): Order? = number?.let {
    Order(
        id = made.key,
        key = made.key,
        number = it,
        name = name,
        soldMs = time.ms,
        items = soldItems,
        owedMinor = totalMinor.takeIf { paid == Paid.Later },
        machines = emptyList(),
    )
}
