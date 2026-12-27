package app.wattlark.attendant.ui.sale

import app.wattlark.attendant.sale.DraftLine
import app.wattlark.attendant.sale.PhotoPlace
import app.wattlark.attendant.sale.changed
import app.wattlark.attendant.sale.labelOf
import app.wattlark.attendant.sale.singleItems

/** An add-on that a variant with these [values] is not offered. */
data class ComesOff(val name: String, val values: List<String>)

/** The photos of [items] and these add-ons would go with this [change] of a line, so the attendant is asked first (024 AS2-19, AS4-4). */
class Erasing(val items: List<String>, val comingOff: List<ComesOff>, internal val lineId: Int, internal val change: DraftLine.() -> DraftLine)

/** Changes [line], or asks first when it loses photos that nothing asks for afterwards, or add-ons. */
internal fun SaleScreenState.changing(line: DraftLine, change: DraftLine.() -> DraftLine): SaleScreenState {
    val after = line.change()
    val lost = line.photographed - after.photographed.keys
    val comingOff = line.comingOffFor(after)
    return if (lost.isEmpty() && comingOff.isEmpty()) changed(line.id, change) else copy(erasing = Erasing(lost.values.toList(), comingOff, line.id, change))
}

private fun DraftLine.comingOffFor(after: DraftLine): List<ComesOff> = addOns.taken.map { it.item }
    .filter { had -> after.addOns.offered.none { it.id == had.id } }
    .map { had -> ComesOff(had.name, after.addOns.refused.firstOrNull { it.item.id == had.id }?.values.orEmpty().ifEmpty { listOf(after.values.orEmpty()) }) }

internal fun SaleScreenState.withErased(): SaleScreenState = erasing?.let { copy(erasing = null).changed(it.lineId, it.change) } ?: this

private fun SaleScreenState.changed(lineId: Int, change: DraftLine.() -> DraftLine) =
    withLines(lines.changed { if (it.id == lineId) it.change() else it })

/** What has photos, by its place. */
private val DraftLine.photographed: Map<PhotoPlace, String>
    get() = singleItems.filter { it.photos.taken.isNotEmpty() }.associate { it.place to it.label } + photographedWithoutPick

/** They stay with a part whose picked item is gone, until another is picked. */
private val DraftLine.photographedWithoutPick: Map<PhotoPlace, String>
    get() = parts.flatMapIndexed { at, part ->
        val count = if (part.item == null) part.countIn(quantity) else 0
        (1..count).filter { part.photos[it].taken.isNotEmpty() }
            .map { PhotoPlace(id, at, it) to labelOf(part.name, it.takeIf { count > 1 }, item.name) }
    }.toMap()
