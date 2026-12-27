package app.wattlark.attendant.queue

import app.wattlark.attendant.api.Addition
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderSale
import app.wattlark.attendant.api.OrderVoid
import app.wattlark.attendant.api.Payment
import app.wattlark.attendant.api.SoldAddOn
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.payment

// The sales of an order: the first one, and those that added to it later (024 research R6 and R9).

/** All of them, the first one first. What a paid one cost is not always known, and nothing asks for it. */
private val Order.everySale: List<OrderSale>
    get() = sales.ifEmpty {
        listOf(OrderSale(saleId ?: key ?: id, key, owedMinor ?: 0, paid = owedMinor == null, voided = void == OrderVoid.Voided))
    }

/** Those that a payment of all that is owed pays; empty when that is only the first, as for an order that nothing was added to. */
val Order.salesToPay: List<Which>
    get() {
        val owed = everySale.filter { it.isOwed }
        return if (owed == everySale.take(1)) emptyList() else owed.map { it.which }
    }

/** Whether [minor] for [sales] is still all that is owed; no sales are the first one alone. */
internal fun Order.owes(minor: Long, sales: List<Which>): Boolean =
    owedMinor == minor && everySale.paidWith(sales) == everySale.filter { it.isOwed }

private fun List<OrderSale>.paidWith(sales: List<Which>): List<OrderSale> =
    if (sales.isEmpty()) take(1) else filter { sale -> sales.any { it.isOf(sale.id, sale.key) } }

/** Whether its first sale is paid, whatever was added to it later. */
val Order.isFirstPaid: Boolean get() = everySale.first().paid

/** What was added later and still counts: a void of the first sale takes it along (research R10). */
val Order.laterMinor: Long get() = sales.drop(1).filterNot { it.voided }.sumOf { it.totalMinor }

private val OrderSale.isOwed: Boolean get() = !paid && !voided

private val OrderSale.which: Which get() = if (id == key) Which(key = key) else Which(id = id)

/** Null when nothing is owed, which is not the same as an owed sale of nothing. */
private val List<OrderSale>.owedMinor: Long? get() = filter { it.isOwed }.ifEmpty { null }?.sumOf { it.totalMinor }

/** After a payment of [paid]; empty for the first sale alone. */
internal fun Order.with(paid: Entry.OrderPaid): Order {
    if (sales.isEmpty()) return copy(owedMinor = null)
    val paying = sales.paidWith(paid.sales)
    val now = sales.map { if (it in paying) it.copy(paid = true) else it }
    return copy(sales = now, owedMinor = now.owedMinor)
}

internal fun Which.isOf(id: String, key: String?) = this.id == id || this.key != null && this.key == key

/** With what [added] gives it at [ms], whose sale has the record key [key] and, until the server gives another, that as its [id]. */
internal fun Order.with(added: Entry.AddedToOrder, key: String, ms: Long, id: String = key): Order {
    if (sales.any { it.key == key }) return this
    val now = everySale + OrderSale(id, key, added.totalMinor, paid = added.paid.payment != Payment.Later)
    return copy(
        items = items.map { item ->
            val new = if ((item.part ?: 1) == 1) added.addOns.filter { it.line == item.line }.map { it.addOn.sold(id) } else emptyList()
            item.copy(addOns = (item.addOns + new).sortedBy { it.piece })
        },
        sales = now,
        owedMinor = now.owedMinor,
        additions = additions + Addition(ms, tracked = added.addOns.any { it.addOn.tracked || isTracked(it.line) }),
    )
}

private fun Order.isTracked(line: Int) = items.any { it.line == line && it.tracked }

/** The order has its photos by then, so it asks for none (AS8-10). */
private fun Entry.SaleMade.AddOn.sold(saleId: String) =
    SoldAddOn(piece, item.id, item.name, kind, quantity, saleId, tracked, asksPhoto = Asks.No, queueId = queueId)
