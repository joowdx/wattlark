package app.wattlark.attendant.ui.queue

import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.OrderVoid
import app.wattlark.attendant.queue.Extended
import app.wattlark.attendant.queue.ExtraDraft
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.queue.draftOf
import app.wattlark.attendant.sale.ShortSupply
import app.wattlark.attendant.ui.sale.SalePayment
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update

/** Takes new add-ons for the order that is open, before they are paid (024 US8). */
class AddingToOrder(private val state: MutableStateFlow<QueueScreenState>) {
    /** For the single item with this [number], or for all with null. */
    fun open(order: ShownOrder, of: Extended, number: Int?) = state.update {
        val draft = it.draftOf(order, of)
        val at = draft?.places?.indexOfFirst { place -> place.number == number } ?: -1
        if (it.busy || draft == null || number != null && at < 0) {
            it
        } else {
            it.copy(sheet = QueueSheet.AddOns(order.which, draft, (at + 1).takeIf { number != null }), problem = null)
        }
    }

    /** Another single item, or all with null. */
    fun lookAt(piece: Int?) = change { it.copy(piece = piece) }

    fun tap(addOn: CatalogueItem) = change { it.copy(draft = it.draft.tapped(addOn, it.piece)) }

    fun more(addOn: CatalogueItem) = change { if (it.piece == null) it else it.copy(draft = it.draft.more(addOn, it.piece)) }

    fun less(addOn: CatalogueItem) = change { if (it.piece == null) it else it.copy(draft = it.draft.less(addOn, it.piece)) }

    fun goOn() = state.update {
        val sheet = it.sheet as? QueueSheet.AddOns
        if (it.busy || sheet?.draft?.isEmpty != false) it else it.copy(sheet = QueueSheet.PayAddOns(sheet, SalePayment(it.methods)), problem = null)
    }

    /** From the payment to what is taken. */
    fun back() = state.update {
        val sheet = it.sheet as? QueueSheet.PayAddOns
        if (it.busy || sheet == null) it else it.copy(sheet = sheet.from, problem = null).withAddOnsOfNow()
    }

    private fun change(change: (QueueSheet.AddOns) -> QueueSheet.AddOns) = state.update {
        val sheet = it.sheet as? QueueSheet.AddOns
        if (it.busy || sheet == null) it else it.copy(sheet = change(sheet), problem = null)
    }
}

/** What [of] of [order] can get now, without any taken yet; null when nothing (AS8-1). */
internal fun QueueScreenState.draftOf(order: ShownOrder, of: Extended): ExtraDraft? =
    if (shift == null || order.isClosed) null else catalogue?.let { order.order.draftOf(of, it, order.now) }

/** What the add-ons to be paid use more of than there is, which only warns (027 FR-013). */
internal val QueueScreenState.shortSupplies: List<ShortSupply>
    get() = (sheet as? QueueSheet.PayAddOns)?.let { paying -> catalogue?.let(paying.from.draft::shortSupplies) }.orEmpty()

private val ShownOrder.isClosed get() = now.stage == Stage.Released || order.void == OrderVoid.Voided

/** Why nothing can be added to it any more; null while it can. */
internal val ShownOrder.whyNotAdded: QueueProblem?
    get() = when {
        order.void == OrderVoid.Voided -> QueueProblem.Voided
        now.stage == Stage.Released -> QueueProblem.AlreadyReleased(now.sinceMs, release?.by)
        else -> null
    }

/**
 * The open add-ons as the order and the price list are now. The order may be gone from the shop, or the shift closed.
 * While a customer pays by a method, the amount on screen stays, unless the server [refused] it.
 */
internal fun QueueScreenState.withAddOnsOfNow(refused: Boolean = false): QueueScreenState {
    val paying = sheet as? QueueSheet.PayAddOns
    val taking = paying?.from ?: sheet as? QueueSheet.AddOns ?: return this
    val order = open?.takeUnless { busy } ?: return this
    if (shift == null || order.isClosed) return copy(sheet = QueueSheet.Steps(order.which), problem = order.whyNotAdded)
    if (paying?.payment?.method != null && !refused) return this
    val prices = catalogue ?: return this
    val draft = taking.draft.now(order.order, prices, order.now) ?: return copy(sheet = QueueSheet.Steps(order.which), problem = QueueProblem.OrderChanged)
    val now = taking.copy(draft = draft)
    return copy(sheet = if (paying == null || draft.isEmpty) now else paying.copy(from = now))
}
