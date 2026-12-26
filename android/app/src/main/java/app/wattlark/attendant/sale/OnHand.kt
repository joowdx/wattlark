package app.wattlark.attendant.sale

import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem

/** A product that a sale takes more of than the [onHand] units there are. */
data class Shortage(val name: String, val onHand: Long)

/** The units of each product that a sale leaves on the shelf, below zero when it takes too many. What is not in it has no units to count. */
typealias UnitsLeft = Map<String, Long>

/** What each item of the line takes, also those in a package and the add-ons. */
private val DraftLine.taken: List<Pair<String, Long>>
    get() = listOf(item.id to quantity) +
        parts.mapNotNull { part -> part.item?.let { it.id to part.quantity * quantity } } +
        addOns.taken.map { it.item.id to it.each.total }

fun Catalogue.unitsLeft(lines: List<DraftLine>): UnitsLeft {
    val taken = lines.flatMap { it.taken }.groupingBy { it.first }.fold(0L) { sum, (_, units) -> sum + units }
    return items.mapNotNull { item -> item.onHand?.let { item.id to it - (taken[item.id] ?: 0) } }.toMap()
}

/** The first product in [lines] that there is not enough of. */
fun Catalogue.shortage(lines: List<DraftLine>): Shortage? {
    val left = unitsLeft(lines)
    val short = lines.asSequence().flatMap { it.taken }.firstOrNull { (id, _) -> left.has(id, 0).not() }?.first ?: return null
    return items.first { it.id == short }.let { Shortage(it.name, it.onHand ?: 0) }
}

fun UnitsLeft.has(itemId: String, units: Long): Boolean = this[itemId]?.let { units <= it } != false

/** Whether one more of [line] can be sold, which has no add-ons yet. */
fun UnitsLeft.haveOneOf(line: DraftLine): Boolean =
    line.copy(addOns = LineAddOns()).times(1).taken.groupingBy { it.first }.fold(0L) { sum, (_, units) -> sum + units }.all { (id, units) -> has(id, units) }

/** One of [item] from what is [left], or null when there is not enough for it. A choice whose usual product ran out has no pick, so that the attendant chooses another. */
fun Catalogue.lineFrom(left: UnitsLeft, item: CatalogueItem): DraftLine? {
    val usual = lineOf(item)
    val picked = usual.parts.runningFold(emptyList<DraftPart>()) { before, part ->
        val rest = left.without(usual.parts.filter { it.choice == null } + before.filter { it.choice != null })
        before + if (part.choice == null || part.item?.let { rest.has(it.id, part.quantity) } == true) part else part.copy(pickedId = null)
    }.last()
    val line = usual.copy(parts = picked)
    val rest = left.without(picked)
    val canChoose = picked.filter { it.choice != null && it.item == null }.all { part -> part.options.any { rest.has(it.id, part.quantity) } }
    return line.takeIf { canChoose && left.haveOneOf(it) }
}

/** After one package with these [parts]. */
private fun UnitsLeft.without(parts: List<DraftPart>): UnitsLeft =
    parts.fold(this) { left, part -> part.item?.id?.let { id -> left[id]?.let { left + (id to it - part.quantity) } } ?: left }
