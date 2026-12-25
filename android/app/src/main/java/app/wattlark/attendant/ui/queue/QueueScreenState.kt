package app.wattlark.attendant.ui.queue

import app.wattlark.attendant.api.LaterPayment
import app.wattlark.attendant.api.Machine
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderRef
import app.wattlark.attendant.api.PaidWhen
import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.UndoState
import app.wattlark.attendant.queue.RunState
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.isThe
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Entry.OrderMarked.Mark
import app.wattlark.attendant.records.ShownShift
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.ui.sale.SalePayment
import app.wattlark.attendant.ui.sale.UsedReference
import app.wattlark.attendant.ui.theme.PriceListPictures

/** How an order is called on the screens. */
data class OrderLabel(val number: Long, val name: String?)

val ShownOrder.label get() = OrderLabel(order.number, order.name)

/** What is open over the queue, about the order [of]. */
sealed interface QueueSheet {
    val of: Which

    data class Steps(override val of: Which) : QueueSheet

    /** Asks which of its washes, or of its dries, goes in a machine. */
    data class WhichOne(override val of: Which) : QueueSheet

    /** Picks the machine that [run] goes in, or that it was in all along when the one marked is [wrong]. */
    data class PickMachine(override val of: Which, val run: Run, val wrong: Boolean, val taken: Taken? = null) : QueueSheet

    data class NotDone(override val of: Which, val run: Run) : QueueSheet

    /** Asks about each of [runs] in turn, for nobody marked them; [answers] are of the first ones. */
    data class Packing(override val of: Which, val runs: List<Run>, val answers: List<Mark> = emptyList(), val notDone: Boolean = false) : QueueSheet {
        val asked: Run get() = runs[answers.size]
    }

    data class Rename(override val of: Which) : QueueSheet

    /** Asks why an order goes back that is not ready. */
    data class Release(override val of: Which) : QueueSheet

    /** Asks why a released order is back in the shop. */
    data class PutBack(override val of: Which) : QueueSheet

    /** Takes what is owed; with a [release] the order goes back to its customer right after. */
    data class Payment(override val of: Which, val owedMinor: Long, val release: Mark?, val payment: SalePayment) : QueueSheet

    /** Asks why the order's sale has to be voided. */
    data class Void(override val of: Which) : QueueSheet
}

/** The picked machine is in use: it [runs], or holds the clothes of [others]. */
data class Taken(val machine: Ref, val others: List<OrderLabel>, val runs: Boolean = false)

sealed interface QueueProblem {
    data object OrderChanged : QueueProblem

    data object TabletFull : QueueProblem

    /** Another tablet released it at [ms]. */
    data class AlreadyReleased(val ms: Long, val by: String?) : QueueProblem

    data object AlreadyPaid : QueueProblem

    data class ReferenceUsed(val used: UsedReference) : QueueProblem

    /** The payment is recorded without it. */
    data object PhotoLost : QueueProblem

    /** The payment is recorded without it, and [problem] is with the release behind it. */
    data class AndPhotoLost(val problem: QueueProblem) : QueueProblem

    data class Refused(val message: String?) : QueueProblem
}

/** A step that was just recorded; [undo] takes it back. [photoLost] is about the payment that came before it. */
data class StepDone(
    val number: Long,
    val step: QueueStep,
    val machine: String?,
    val undo: Entry.StepUndone? = null,
    val photoLost: Boolean = false,
)

/** [orders] are in the shop; [released] went back to their customers in the last 30 days. */
data class QueueScreenState(
    val orders: List<ShownOrder> = emptyList(),
    val released: List<ShownOrder> = emptyList(),
    val search: String = "",
    val machines: List<Machine> = emptyList(),
    val pictures: PriceListPictures = PriceListPictures(),
    /** The attendant's own; without one no money is taken. */
    val shift: ShownShift? = null,
    /** Null until the tablet has received once what the shop takes. */
    val methods: List<PaymentMethod>? = null,
    val offline: Boolean = false,
    val refreshing: Boolean = false,
    val sheet: QueueSheet? = null,
    val busy: Boolean = false,
    val problem: QueueProblem? = null,
    val done: StepDone? = null,
) {
    /** The order that the sheet is about, as it is now. */
    val open: ShownOrder? get() = sheet?.let { find(it.of) }

    /** The queue, or what is sought in it and among the released. */
    val found: List<ShownOrder> get() = if (search.isBlank()) orders else (orders + released).filter { it.isFound(search) }

    fun find(which: Which): ShownOrder? = (orders + released).find { it.order.isThe(which) }

    /** Whose clothes are in the machine with [machineId], other than those of [of]. After it started again it holds nobody's (014 AS2-12). */
    fun othersIn(machineId: String, of: Which): List<OrderLabel> = orders
        .filterNot { it.order.isThe(of) }
        .filter { shown -> shown.now.runs.any { it.state == RunState.In && it.machine?.id == machineId && shown.loadOf(it)?.again != true } }
        .map { it.label }

    /** An order that is not paid, whoever sold it, and one whose money is in the own shift (014 FR-037). */
    fun mayAskVoid(order: ShownOrder): Boolean {
        val shift = shift?.shift ?: return false
        return order.order.void == null && (
            order.order.owedMinor != null ||
                shift.earlier.any { it.isOf(order.order) } ||
                shift.sales.any { it.isPaidHere(order.order) }
            )
    }
}

private fun OrderRef.isOf(order: Order) = id == order.id || id == order.key

private fun LaterPayment.isOf(paid: Order) = order.isOf(paid) && undo != UndoState.Undone

/** Only the owner voids the owner's sales (011 AS1-7). */
private fun Sale.isPaidHere(sold: Order) =
    !byOwner && order?.isOf(sold) == true && (paid == PaidWhen.AtOnce || taken?.isOf(sold) == true)
