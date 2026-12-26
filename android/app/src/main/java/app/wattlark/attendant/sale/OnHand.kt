package app.wattlark.attendant.sale

import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.records.amountText

/** A product that a sale takes more of than the [onHand] units there are. */
data class Shortage(val name: String, val onHand: Long)

/** A product that a sale uses more of than the [left] units there are, which only warns. */
data class ShortSupply(val name: String, val left: Long, val unit: String?) {
    /** `500 ml`, or only `1` of what is counted by the piece. Null for none. */
    val leftText: String? get() = if (left > 0) amountText(left, unit?.takeIf { it.lowercase() in MEASURES }) else null
}

private val MEASURES = setOf("ml", "l", "g", "kg")

/** What the line takes, with the picks as they are now. */
private val DraftLine.taking: TakingLine
    get() = TakingLine(
        Taken(item.id, quantity),
        parts.mapNotNull { part -> part.item?.let { Taken(it.id, part.quantity) } },
        addOns.taken.map { Taken(it.item.id, it.each.total) },
    )

private val Catalogue.onHand: UnitsLeft get() = items.mapNotNull { item -> item.onHand?.let { item.id to it } }.toMap()

fun Catalogue.leftToSell(lines: List<DraftLine>): UnitsLeft = onHand.leftToSell(lines.map { it.taking })

fun Catalogue.leftAfterUses(lines: List<DraftLine>): UnitsLeft = leftToSell(lines).leftAfterUses(items.usedBy(lines.map { it.taking }))

/** The first product in [lines] that there is not enough of to sell. */
fun Catalogue.shortage(lines: List<DraftLine>): Shortage? {
    val short = leftToSell(lines).refused(lines.map { it.taking }).firstOrNull() ?: return null
    return items.first { it.id == short }.let { Shortage(it.name, it.onHand ?: 0) }
}

/** What the [lines] use more of than there is, in the order of the sale. */
fun Catalogue.shortSupplies(lines: List<DraftLine>): List<ShortSupply> = shortFor(lines.map { it.taking })

internal fun Catalogue.shortFor(taking: List<TakingLine>): List<ShortSupply> {
    val byId = items.associateBy { it.id }
    return onHand.leftToSell(taking).shortOf(items.usedBy(taking)).map { (id, left) -> byId.getValue(id).let { ShortSupply(it.name, left, it.unit) } }
}

/** Whether one more of [line] can be sold, which has no add-ons yet. */
fun UnitsLeft.haveOneOf(line: DraftLine): Boolean = hasAll(line.copy(addOns = LineAddOns()).times(1).taking.sold)

/** One of [item] from what is [left] to sell, or null when there is not enough for it. A choice whose usual product ran out has no pick, so that the attendant chooses another. */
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
private fun UnitsLeft.without(parts: List<DraftPart>): UnitsLeft = less(parts.mapNotNull { part -> part.item?.let { Taken(it.id, part.quantity) } })
