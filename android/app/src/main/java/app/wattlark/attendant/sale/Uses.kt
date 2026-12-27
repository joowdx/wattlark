package app.wattlark.attendant.sale

import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.LeftOut

// What a sale uses beside what it sells (027 research R5, R6). What is sold can never be more than is on hand; what
// is used only warns. The server and the owner's Counter work out the same, all over tests/fixtures/uses.json.

/** So many of an item. */
data class Taken(val itemId: String, val quantity: Long)

/** A line of a sale as the stock sees it: [parts] are what is in one package, [addOns] are for one piece each. */
data class TakingLine(val item: Taken, private val parts: List<Taken> = emptyList(), val addOns: List<Taken> = emptyList()) {
    /** In all the packages. */
    internal val allParts: List<Taken> get() = parts.map { it.copy(quantity = it.quantity * item.quantity) }
    internal val sold: List<Taken> get() = listOf(item) + allParts + addOns
}

/** So many [units] of a product that went into the item [by]. */
data class Used(val by: String, val productId: String, val units: Long)

/** The units of each product that a sale leaves on the shelf, below zero when it takes too many. What is not in it has no units to count. */
typealias UnitsLeft = Map<String, Long>

/** What each product and item uses, once each, in the order of the sale. */
fun List<CatalogueItem>.usedBy(lines: List<TakingLine>): List<Used> {
    val known = associateBy { it.id }
    return lines.flatMap { line ->
        val leftOut = known[line.item.itemId]?.leftOut.orEmpty()
        known.usesOf(line.item) + line.allParts.flatMap { known.usesOf(it, leftOut) } + line.addOns.flatMap { known.usesOf(it) }
    }.groupBy { it.by to it.productId }.values.map { same -> same.first().copy(units = same.sumOf { it.units }) }
}

private fun Map<String, CatalogueItem>.usesOf(taken: Taken, leftOut: List<LeftOut> = emptyList()): List<Used> =
    this[taken.itemId]?.uses.orEmpty()
        .filterNot { LeftOut(taken.itemId, it.itemId) in leftOut }
        .map { Used(taken.itemId, it.itemId, it.amount * taken.quantity) }

/** On hand less what the sale sells. Every limit asks only this. */
fun UnitsLeft.leftToSell(lines: List<TakingLine>): UnitsLeft = less(lines.flatMap { it.sold })

/** What the cards show: of what is left to sell, less what the sale uses. */
fun UnitsLeft.leftAfterUses(used: List<Used>): UnitsLeft = less(used.map { Taken(it.productId, it.units) })

/** Of what is left to sell: each product that the sale uses more of, once, with what is left of it. */
fun UnitsLeft.shortOf(used: List<Used>): Map<String, Long> {
    val after = leftAfterUses(used)
    return used.map { it.productId }.distinct().filterNot { after.has(it, 0) }.associateWith { getValue(it).coerceAtLeast(0) }
}

/** Of what is left to sell: the items that the sale sells more of than there are. */
internal fun UnitsLeft.refused(lines: List<TakingLine>): List<String> = lines.flatMap { it.sold }.map { it.itemId }.distinct().filterNot { has(it, 0) }

fun UnitsLeft.has(itemId: String, units: Long): Boolean = this[itemId]?.let { units <= it } != false

internal fun UnitsLeft.hasAll(taken: List<Taken>): Boolean = less(taken).let { rest -> taken.all { rest.has(it.itemId, 0) } }

/** A product that has no units to count stays out of it. */
internal fun UnitsLeft.less(taken: List<Taken>): UnitsLeft {
    val units = taken.groupingBy { it.itemId }.fold(0L) { sum, one -> sum + one.quantity }
    return mapValues { (id, left) -> left - (units[id] ?: 0) }
}
