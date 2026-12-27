package app.wattlark.attendant.ui.shift

import app.wattlark.attendant.api.ExtraAddOn
import app.wattlark.attendant.api.ExtraSale
import app.wattlark.attendant.api.LaterPayment
import app.wattlark.attendant.api.OrderRef
import app.wattlark.attendant.api.PaidWhen
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.SaleLine
import app.wattlark.attendant.api.SaleState
import app.wattlark.attendant.api.UndoState
import app.wattlark.attendant.api.UnpaidOrder
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.ShownOrders
import app.wattlark.attendant.records.ShownShift
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.extrasOf
import app.wattlark.attendant.records.firstSaleOf
import app.wattlark.attendant.records.owedOf

/** How a sale was paid, as one shift knows it. */
sealed interface HowPaid {
    /** Without a [method] in cash. */
    data class By(val method: Ref?, val reference: String?) : HowPaid
    data object NotPaid : HowPaid

    /** In another shift. */
    data object Later : HowPaid
}

/** What the sheet of a row says was sold, as far as this tablet knows (018 US4). */
data class SoldSale(
    /** Null for an order that the tablet does not have. */
    val soldMs: Long?,
    val timeCertain: Boolean,
    val waiting: Boolean,
    val state: SaleState,
    val undo: UndoState?,
    /** Null when only the server has them. */
    val lines: List<SaleLine>?,
    val totalMinor: Long,
    val paid: HowPaid,
    val order: OrderRef?,
    /** As it is now, or as the sale has it when its order is not here or it made none. */
    val bagName: String?,
    /** Who sold it when that was the owner. */
    val owner: String?,
    /** The order that it added to later; what it added is in [addOns] in place of lines (024 US8). */
    val addsTo: OrderRef? = null,
    /** The same when it can be shown: the tablet has it. */
    val openOrder: Which? = null,
    val addOns: List<ExtraAddOn> = emptyList(),
    /** The sales that added to the order of this one. */
    val addedLater: List<ExtraSale> = emptyList(),
)

internal val Sale.howPaid: HowPaid
    get() = when {
        taken != null -> taken.howPaid
        paid == PaidWhen.NotPaid -> HowPaid.NotPaid
        paid == PaidWhen.Later -> HowPaid.Later
        else -> HowPaid.By(method, reference)
    }

private val LaterPayment.howPaid get() = HowPaid.By(method, reference)

internal fun ShownShift.sold(sale: Sale, orders: ShownOrders) = SoldSale(
    soldMs = sale.tsMs,
    timeCertain = sale.timeCertain,
    waiting = sale.id in waiting,
    state = sale.state,
    undo = sale.taken?.undo,
    lines = sale.lines,
    totalMinor = sale.totalMinor,
    paid = sale.howPaid,
    order = sale.order,
    bagName = sale.ofOrder?.let(orders::find)?.order?.name ?: sale.name,
    owner = sale.ownerName,
    addsTo = sale.ofOrder.takeIf { sale.addsTo != null },
    openOrder = sale.addsTo?.let { orders.find(OrderRef(it.id, it.number)) }?.which,
    addOns = sale.addOns,
    addedLater = shift.extrasOf(sale),
)

/** The money of this shift for an order of an earlier one: how it was paid is said of [payment], the rest of its sale. */
internal fun ShownShift.sold(payment: LaterPayment, orders: ShownOrders): SoldSale {
    val sold = payment.sale?.let { sold(it, orders) } ?: withoutLines(payment.order, payment.amountMinor, orders)
    return sold.copy(waiting = payment.id in waiting, undo = payment.undo, paid = payment.howPaid)
}

internal fun ShownShift.sold(unpaid: UnpaidOrder, orders: ShownOrders): SoldSale {
    val sale = shift.owedOf(unpaid.order) ?: unpaid.sale ?: shift.firstSaleOf(unpaid.order)
    return sale?.let { sold(it, orders) } ?: withoutLines(unpaid.order, unpaid.totalMinor, orders)
}

private fun withoutLines(order: OrderRef, totalMinor: Long, orders: ShownOrders): SoldSale {
    val known = orders.find(order)?.order
    return SoldSale(
        soldMs = known?.soldMs,
        timeCertain = true,
        waiting = false,
        state = SaleState.Recorded,
        undo = null,
        lines = null,
        totalMinor = totalMinor,
        paid = HowPaid.NotPaid,
        order = order,
        bagName = known?.name,
        owner = null,
    )
}

internal val ShownOrders.names: Map<String, String>
    get() = (queue + released).mapNotNull { (order) -> order.name?.let { order.id to it } }.toMap()

private fun ShownOrders.find(order: OrderRef): ShownOrder? = (queue + released).find { it.order.id == order.id }
