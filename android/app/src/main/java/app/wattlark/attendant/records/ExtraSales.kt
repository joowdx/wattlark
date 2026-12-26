package app.wattlark.attendant.records

import app.wattlark.attendant.api.AddsTo
import app.wattlark.attendant.api.ExtraAddOn
import app.wattlark.attendant.api.ExtraSale
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.LaterPayment
import app.wattlark.attendant.api.OrderRef
import app.wattlark.attendant.api.PaidWhen
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.SaleState
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.api.UnpaidOrder
import app.wattlark.attendant.queue.isOf

// The sales of a shift that added to an order later (024 research R6 and R9).

/** The first sale of [order], when this shift made it. */
internal fun Shift.firstSaleOf(order: OrderRef): Sale? = sales.firstOrNull { it.addsTo == null && it.order?.id == order.id }

/** Those that added to what [first] sold, the earliest first; what this shift knows of its own is newer than what the first sale lists. */
internal fun Shift.extrasOf(first: Sale): List<ExtraSale> {
    val order = first.order ?: return emptyList()
    val own = sales.filter { it.addsTo?.id == order.id }.map { ExtraSale(it.id, it.tsMs, it.totalMinor, voided = it.state == SaleState.Voided) }
    return (own + first.orderAdditions).distinctBy { it.id }.sortedBy { it.tsMs }
}

/** What a void of [sale] takes along (research R10). */
internal fun Shift.laterMinor(sale: Sale): Long = extrasOf(sale).filterNot { it.voided }.sumOf { it.totalMinor }

/** The sale that an order's row under Not paid is about: the first one that is owed. */
internal fun Shift.owedOf(order: OrderRef): Sale? =
    sales.filter { it.ofOrder?.id == order.id && it.paid == PaidWhen.NotPaid }.minByOrNull { if (it.addsTo == null) 0 else 1 }

/** Under the id that the order has in this shift, which the server may have given after a record named it by its key. */
internal fun Shift.refOf(order: Which, number: Long): OrderRef =
    sales.firstOrNull { it.addsTo == null && order.key != null && it.key == order.key }?.order ?: OrderRef(checkNotNull(order.id ?: order.key), number)

/** An order is there once, with all that it owes to this shift. */
internal fun List<UnpaidOrder>.owing(order: OrderRef, minor: Long): List<UnpaidOrder> =
    if (any { it.order.id == order.id }) {
        map { if (it.order.id == order.id) it.copy(totalMinor = it.totalMinor + minor) else it }
    } else {
        this + UnpaidOrder(order, minor)
    }

/** Those of this shift that a payment for [order] is of: the [named] ones, or the first alone. */
internal fun Shift.salesPaid(order: OrderRef, named: List<Which>): List<Sale> =
    if (named.isEmpty()) listOfNotNull(firstSaleOf(order)) else sales.filter { sale -> named.any { it.isOf(sale.id, sale.key) } }

/** The share of [sale] in a payment, which for one sale is all of it. */
internal fun LaterPayment.shareOf(sale: Sale, named: List<Which>): LaterPayment = if (named.isEmpty()) this else copy(amountMinor = sale.totalMinor)

internal val Entry.AddedToOrder.sellsProducts: Boolean get() = addOns.any { it.addOn.kind == ItemKind.Product }

internal fun Entry.AddedToOrder.unitsOf(itemId: String): Long = addOns.filter { it.addOn.item.id == itemId }.sumOf { it.addOn.quantity }

internal fun Entry.AddedToOrder.sale(made: NewRecord, time: MadeTime, shift: Shift): Sale {
    val to = shift.refOf(order, number)
    return Sale(
        id = made.key,
        key = made.key,
        tsMs = time.ms,
        timeCertain = time.certain,
        payment = paid.payment,
        method = (paid as? Paid.By)?.method,
        reference = (paid as? Paid.By)?.reference?.number,
        photo = if (photo == null) PhotoState.None else PhotoState.Waiting,
        totalMinor = totalMinor,
        state = SaleState.Recorded,
        recordedBy = made.attendant.name,
        paid = if (paid == Paid.Later) PaidWhen.NotPaid else PaidWhen.AtOnce,
        addsTo = AddsTo(to.id, to.number, saleId = shift.firstSaleOf(to)?.id),
        addOns = addOns.map { (line, with, it) -> ExtraAddOn(line, with, it.piece, it.item.id, it.item.name, it.kind, it.quantity, it.priceMinor) },
    )
}
