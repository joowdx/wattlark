package app.wattlark.attendant.ui.sale

import app.wattlark.attendant.sale.DraftLine
import app.wattlark.attendant.sale.EachHas
import app.wattlark.attendant.sale.PhotoPlace
import app.wattlark.attendant.sale.noneOf
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update

/** The add-ons of a line are open for its single item [piece], or for all of them. */
data class AddOnsOpen(val lineId: Int, val piece: Int?)

/** What the add-ons on screen belong to; null once the line is gone, or offers none any more. */
val SaleScreenState.addOnsOf: DraftLine? get() = addOnsOpen?.let { open -> lines.firstOrNull { it.id == open.lineId && it.addOns.offered.isNotEmpty() } }

/** What is taken on top of the single items, in the sale on screen (024 US2). */
class SaleAddOns(private val sale: MutableStateFlow<SaleScreenState>) {
    fun open(place: PhotoPlace) = sale.update { if (it.busy) it else it.copy(addOnsOpen = AddOnsOpen(place.lineId, place.piece)) }

    /** Another single item of the line, or all with null. */
    fun lookAt(piece: Int?) = sale.update { it.copy(addOnsOpen = it.addOnsOpen?.copy(piece = piece)) }

    fun close() = sale.update { it.copy(addOnsOpen = null) }

    fun tap(itemId: String) = change(itemId) { piece, oneOnly -> tapped(piece, oneOnly) }

    fun more(itemId: String) = change(itemId) { piece, oneOnly -> if (piece == null) this else more(piece, oneOnly) }

    fun less(itemId: String) = change(itemId) { piece, _ -> if (piece == null) this else less(piece) }

    private fun change(itemId: String, wanted: EachHas.(piece: Int?, oneOnly: Boolean) -> EachHas) = sale.update { state ->
        val line = state.addOnsOf ?: return@update state
        val item = line.addOns.offered.firstOrNull { it.id == itemId } ?: return@update state
        val now = line.addOns.of(itemId) ?: noneOf(line.quantity.toInt())
        val each = now.wanted(state.addOnsOpen?.piece, item.oneOnly)
        if (state.busy || each == now || now.noRoomFor(each, state.roomFor(item)) != null) state else state.changing(line) { taking(itemId, each) }
    }
}
