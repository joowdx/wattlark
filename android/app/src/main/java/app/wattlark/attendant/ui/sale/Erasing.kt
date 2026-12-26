package app.wattlark.attendant.ui.sale

import app.wattlark.attendant.sale.DraftLine
import app.wattlark.attendant.sale.PhotoPlace
import app.wattlark.attendant.sale.labelOf
import app.wattlark.attendant.sale.merged
import app.wattlark.attendant.sale.singleItems

/** The photos of [items] would go with this [change] of a line, so the attendant is asked first (024 AS4-4). */
class Erasing(val items: List<String>, internal val lineId: Int, internal val change: DraftLine.() -> DraftLine)

/** Changes [line], or asks first when photos were taken that nothing asks for afterwards. */
internal fun SaleScreenState.changing(line: DraftLine, change: DraftLine.() -> DraftLine): SaleScreenState {
    val lost = line.photographed - line.change().photographed.keys
    return if (lost.isEmpty()) changed(line.id, change) else copy(erasing = Erasing(lost.values.toList(), line.id, change))
}

internal fun SaleScreenState.withErased(): SaleScreenState = erasing?.let { copy(erasing = null).changed(it.lineId, it.change) } ?: this

private fun SaleScreenState.changed(lineId: Int, change: DraftLine.() -> DraftLine) =
    withLines(lines.map { if (it.id == lineId) it.change() else it }.merged())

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
