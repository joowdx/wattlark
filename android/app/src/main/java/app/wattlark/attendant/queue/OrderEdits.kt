package app.wattlark.attendant.queue

import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.Queue
import app.wattlark.attendant.api.ReleasedOrders
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.MadeTime
import app.wattlark.attendant.records.NewRecord
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.Which

/** The order as the server answered a step; one without machines left the queue. */
internal fun Queue.with(order: Order) = copy(orders = if (order.machines == null) orders.without(order) else orders.with(order))

internal fun ReleasedOrders.with(order: Order): ReleasedOrders {
    val released = order.machines == null && order.now.stage == Stage.Released
    return copy(orders = if (released) orders.with(order) else orders.without(order))
}

internal fun List<Order>.with(order: Order) = if (any { it.id == order.id }) map { if (it.id == order.id) order else it } else this + order

private fun List<Order>.without(order: Order) = filterNot { it.id == order.id }

internal fun List<Order>.change(which: Which?, edit: (Order) -> Order) = map { if (it.isThe(which)) edit(it) else it }

internal fun Order.isThe(which: Which?) = which != null && (id == which.id || which.key != null && key == which.key)

/** The order that the sale makes, under the key of its record until the server gives it an id; null without one. */
internal fun Entry.SaleMade.order(made: NewRecord, time: MadeTime): Order? = number?.let {
    Order(
        id = made.key,
        key = made.key,
        number = it,
        name = name,
        soldMs = time.ms,
        washes = count(ItemKind.Washer),
        dries = count(ItemKind.Dryer),
        owedMinor = totalMinor.takeIf { paid == Paid.Later },
        machines = emptyList(),
    )
}

private fun Entry.SaleMade.count(kind: ItemKind) = lines.filter { it.kind == kind }.sumOf { it.quantity }.toInt()
