package app.wattlark.attendant.ui.sale

import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.sale.DraftLine
import app.wattlark.attendant.sale.PhotoPlace
import app.wattlark.attendant.sale.askingItems
import app.wattlark.attendant.sale.merged
import app.wattlark.attendant.sale.rows
import app.wattlark.attendant.sale.singleItems

/** What was taken off last, by its [name], until Undo is gone; [line] is as it was before that. */
data class Removed(val line: DraftLine, val name: String)

/** One more of [line], which may be new in the sale; the camera opens for what it asks a photo of (021 AS2-5). */
internal fun SaleScreenState.withOneMore(line: DraftLine): SaleScreenState {
    val had = lines.firstOrNull { it.key == line.key }
    val more = had?.run { times(quantity + 1) } ?: line
    return withLines(if (had == null) lines + more else lines.with(more)).copy(removed = null).photographing(more)
}

/** The last one goes. Only one with photos or add-ons to lose is named, so that Undo can bring them back. */
internal fun SaleScreenState.withOneLess(line: DraftLine): SaleScreenState {
    val had = lines.firstOrNull { it.key == line.key } ?: return this
    if (had.quantity <= 1) return without(had)
    val less = withLines(lines.with(had.times(had.quantity - 1)))
    val last = had.rows.lastOrNull { it.place.piece == had.quantity.toInt() && (it.asksPhoto != Asks.No || it.addOns.isNotEmpty()) }
    if (last == null && had.singleItems.isEmpty()) return less
    return less.copy(removed = Removed(had, last?.label ?: had.item.name))
}

/** One of several goes, and those after it move up. A second quick tap may be for one that is gone already. */
internal fun SaleScreenState.without(place: PhotoPlace): SaleScreenState {
    val line = lines.firstOrNull { it.id == place.lineId && it.quantity > 1 } ?: return this
    val item = line.rows.firstOrNull { it.place == place } ?: return this
    return withLines(lines.with(line.withoutItem(place.piece))).copy(removed = Removed(line, item.label))
}

internal fun SaleScreenState.without(line: DraftLine): SaleScreenState {
    val left = lines.filterNot { it.key == line.key }
    return withLines(left).copy(removed = Removed(line, line.item.name), sheetOpen = sheetOpen && left.isNotEmpty())
}

internal fun SaleScreenState.withRemoved(): SaleScreenState {
    val line = removed?.line ?: return this
    val back = if (lines.any { it.id == line.id }) lines.with(line) else (lines + line).merged()
    return withLines(back).copy(removed = null).withPricesOfNow()
}

/** [line] in the place of what it was. */
private fun List<DraftLine>.with(line: DraftLine) = map { if (it.id == line.id) line else it }

/** Opens the camera for each single item that the last one of [line] brought and that asks for a photo, one after the other. */
private fun SaleScreenState.photographing(line: DraftLine): SaleScreenState {
    val places = line.askingItems.flatMap { asking ->
        val before = asking.count - asking.count / line.quantity.toInt()
        asking.singleItems.map { it.place }.filter { it.piece > before }
    }
    return if (places.isEmpty()) this else copy(photographing = Photographing(places.first(), places.drop(1)))
}
