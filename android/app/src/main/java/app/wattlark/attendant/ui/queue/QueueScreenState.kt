package app.wattlark.attendant.ui.queue

import app.wattlark.attendant.api.Catalogue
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
import app.wattlark.attendant.api.ShopQueue
import app.wattlark.attendant.api.Thing
import app.wattlark.attendant.api.UndoState
import app.wattlark.attendant.queue.ExtraDraft
import app.wattlark.attendant.queue.RunState
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.queue.isFirstPaid
import app.wattlark.attendant.queue.isThe
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Entry.OrderMarked.Mark
import app.wattlark.attendant.records.ShownShift
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.ui.components.shopDay
import app.wattlark.attendant.ui.sale.SalePayment
import app.wattlark.attendant.ui.sale.UsedReference
import app.wattlark.attendant.ui.theme.PriceListPictures
import java.time.LocalDate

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

    /** Asks which of the several items at [step] of a queue goes on (028 AS3-5). */
    data class WhichItem(override val of: Which, val queueId: String, val step: String) : QueueSheet

    /** Picks what goes home now (028 AS4-2). */
    data class ReleaseSome(override val of: Which, val ticked: Set<Thing> = emptySet()) : QueueSheet

    /** Asks why something goes back that is not ready: what was picked in [from], or all without it. */
    data class Release(override val of: Which, val from: ReleaseSome? = null) : QueueSheet

    /** Asks why what went home with [release], the key of its entry, is back in the shop. */
    data class PutBack(override val of: Which, val release: String) : QueueSheet

    /** Money is taken, in place of the tabs. */
    sealed interface Paying : QueueSheet {
        val payment: SalePayment

        fun with(payment: SalePayment): Paying
    }

    /** Takes what is owed, for several [sales] at once when something was added; with a [release] the order goes back to its customer right after. */
    data class Payment(
        override val of: Which,
        val owedMinor: Long,
        val release: Mark?,
        override val payment: SalePayment,
        val sales: List<Which> = emptyList(),
    ) : Paying {
        override fun with(payment: SalePayment) = copy(payment = payment)
    }

    /** Takes new add-ons, of one thing in the order, for its single item [piece] or for all with null (024 US8). */
    data class AddOns(override val of: Which, val draft: ExtraDraft, val piece: Int?) : QueueSheet

    /** Sells the new ones that were taken in [from]. */
    data class PayAddOns(val from: AddOns, override val payment: SalePayment) : Paying {
        override val of: Which get() = from.of

        override fun with(payment: SalePayment) = copy(payment = payment)
    }

    /** Asks why the order's sale has to be voided. */
    data class Void(override val of: Which) : QueueSheet
}

/** Add-ons are taken that are not recorded yet. */
fun QueueSheet?.hasNewAddOns() = when (this) {
    is QueueSheet.AddOns -> !draft.isEmpty
    is QueueSheet.PayAddOns -> true
    else -> false
}

/** The picked machine is in use: it [runs], or holds the clothes of [others]. */
data class Taken(val machine: Ref, val others: List<OrderLabel>, val runs: Boolean = false)

sealed interface QueueProblem {
    data object OrderChanged : QueueProblem

    data object TabletFull : QueueProblem

    /** Another tablet released it at [ms]. */
    data class AlreadyReleased(val ms: Long, val by: String?) : QueueProblem

    data object AlreadyPaid : QueueProblem

    data object Voided : QueueProblem

    data class ReferenceUsed(val used: UsedReference) : QueueProblem

    /** The payment is recorded without it. */
    data object PhotoLost : QueueProblem

    /** The payment is recorded without it, and [problem] is with the release behind it. */
    data class AndPhotoLost(val problem: QueueProblem) : QueueProblem

    data class Refused(val message: String?) : QueueProblem
}

/**
 * A step that was just recorded; [undo] takes it back. It was of [what], one single item, or of [count] things, and [to] is the
 * step they are in, null for Ready. [photoLost] is about the payment that came before it. [closedPhotos] is said after a step
 * from the opened order.
 */
data class StepDone(
    val number: Long,
    val step: QueueStep,
    val machine: String?,
    val what: String? = null,
    val count: Int? = null,
    val to: String? = null,
    val undo: Entry.StepUndone? = null,
    val photoLost: Boolean = false,
    val closedPhotos: Boolean = false,
)

/** [orders] are in the shop; [released] went back to their customers in the last 30 days. */
data class QueueScreenState(
    val orders: List<ShownOrder> = emptyList(),
    val released: List<ShownOrder> = emptyList(),
    val search: String = "",
    val machines: List<Machine> = emptyList(),
    val pictures: PriceListPictures = PriceListPictures(),
    /** What can be added to an order, at the prices of now; null until the tablet has received it once. */
    val catalogue: Catalogue? = null,
    /** Whether its units count what this tablet has not sent yet. */
    val ownUnits: Boolean = false,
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
    /** Of the shop, also those that were removed. */
    val queues: List<ShopQueue> = emptyList(),
    /** The id of the queue whose tab is chosen; null for the laundry. */
    val chosen: String? = null,
    /** Whether the released orders of the days before today are shown too. */
    val earlier: Boolean = false,
) {
    /** The queues with a tab beside Laundry: what the price list sells for them, or an order has in them (028 AS3-1). */
    val tabs: List<ShopQueue>
        get() = (queues + orders.flatMap { it.now.queues }.map { it.queue }).distinctBy { it.id }
            .filter { it.hasServices && it.removedMs == null || count(it) > 0 }
            .sortedBy { it.place }

    /** A shop without any has only its laundry (021 AS4-9). */
    val hasChoice: Boolean get() = tabs.isNotEmpty()

    /** Null for the laundry, also when the chosen one has no tab any more. */
    val tab: ShopQueue? get() = tabs.find { it.id == chosen }

    /** Whether orders are sought, which is in all queues and among the released. */
    val seeks: Boolean get() = search.isNotBlank()

    /** The order that the sheet is about, as it is now. */
    val open: ShownOrder? get() = sheet?.let { find(it.of) }

    /** Those in the shop by their step in the chosen queue, and what is sought by the stage of the whole order. */
    val groups: List<QueueGroup>
        get() = when {
            seeks -> (orders + released).filter { it.isFound(search) }.byStage(Listed.Whole) { it.now.stage }
            else -> tab?.let(orders::byStepOf) ?: laundryGroups
        }

    private val laundryGroups: List<QueueGroup>
        get() {
            if (!hasChoice) return orders.byStage(Listed.Laundry) { it.now.stage }
            val laundry = orders.mapNotNull { order -> order.now.laundry?.takeIf { it.stage != Stage.Released }?.let { order to it } }
            return laundry.sortedWith(compareBy({ (_, at) -> at.stage }, { (_, at) -> at.sinceMs })).map { it.first }
                .byStage(Listed.Laundry) { it.now.laundry?.stage ?: it.now.stage }
        }

    /** How many orders have something in the shop for [queue], or for the laundry with null. */
    fun count(queue: ShopQueue?): Int = orders.count { order ->
        if (queue == null) order.now.laundry.let { it != null && it.stage != Stage.Released } else order.now.partOf(queue.id)?.step != null
    }

    /** What the rows of the released ones are about. */
    val releasedOf: Listed get() = if (!hasChoice) Listed.Whole else tab?.let { Listed.In(it.id, step = null) } ?: Listed.Laundry

    /** All of whose things there went home, today or in the last 30 days with the [earlier] ones, by the day in the shop; the last first (028 AS4-6). */
    fun releasedByDay(nowMs: Long, timeZone: String): List<Pair<LocalDate, List<ShownOrder>>> {
        val today = shopDay(nowMs, timeZone)
        val from = if (earlier) today.minusDays(RELEASED_DAYS) else today
        return (orders + released).filter { it.isOut(releasedOf) }
            .sortedByDescending(::releasedMs)
            .groupBy { shopDay(releasedMs(it), timeZone) }
            .filterKeys { it >= from }
            .toList()
    }

    private fun releasedMs(order: ShownOrder): Long = when (val of = releasedOf) {
        Listed.Whole -> order.now.sinceMs
        Listed.Laundry -> order.now.laundry?.sinceMs
        is Listed.In -> order.now.partOf(of.queueId)?.sinceMs
    } ?: order.now.sinceMs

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
            !order.order.isFirstPaid ||
                shift.earlier.any { it.isOf(order.order) } ||
                shift.sales.any { it.isPaidHere(order.order) }
            )
    }
}

/** As long as the server gives them (014 FR-030). */
private const val RELEASED_DAYS = 30L

private fun OrderRef.isOf(order: Order) = id == order.id || id == order.key

/** Of the first sale: a payment of only what was added says nothing about it. */
private fun LaterPayment.isOf(paid: Order) = order.isOf(paid) && undo != UndoState.Undone && sale?.addsTo == null

/** Only the owner voids the owner's sales (011 AS1-7). */
private fun Sale.isPaidHere(sold: Order) =
    !byOwner && addsTo == null && order?.isOf(sold) == true && (paid == PaidWhen.AtOnce || taken?.isOf(sold) == true)
