package app.wattlark.attendant.ui.sale

import app.wattlark.attendant.sale.DraftLine
import app.wattlark.attendant.sale.SingleItem
import app.wattlark.attendant.sale.merged
import app.wattlark.attendant.sale.singleItems

/** The photos of [items] would go with this [change] of a line, so the attendant is asked first (024 AS4-4). */
class Erasing(val items: List<String>, internal val lineId: Int, internal val change: DraftLine.() -> DraftLine)

/** Changes [line], or asks first when photos were taken that nothing asks for afterwards. */
internal fun SaleScreenState.changing(line: DraftLine, change: DraftLine.() -> DraftLine): SaleScreenState {
    val left = line.change().singleItems.withPhotos().map { it.place }
    val lost = line.singleItems.withPhotos().filterNot { it.place in left }
    return if (lost.isEmpty()) changed(line.id, change) else copy(erasing = Erasing(lost.map { it.label }, line.id, change))
}

internal fun SaleScreenState.withErased(): SaleScreenState = erasing?.let { copy(erasing = null).changed(it.lineId, it.change) } ?: this

private fun SaleScreenState.changed(lineId: Int, change: DraftLine.() -> DraftLine) =
    withLines(lines.map { if (it.id == lineId) it.change() else it }.merged())

private fun List<SingleItem>.withPhotos() = filter { it.photos.taken.isNotEmpty() }
