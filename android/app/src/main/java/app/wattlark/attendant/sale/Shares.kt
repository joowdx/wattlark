package app.wattlark.attendant.sale

import app.wattlark.attendant.api.SaleLine

/**
 * [amount] split over [weights], to the last cent: what is left over goes to the largest remainders, the
 * first on a tie. The server splits the same way for the owner's totals (018 research R6).
 */
fun shares(amount: Long, weights: List<Long>): List<Long> {
    val split = if (weights.sum() == 0L) weights.map { 1L } else weights
    val whole = split.sum()
    val shares = split.map { amount * it / whole }
    val first = split.indices.sortedByDescending { amount * split[it] % whole }.take((amount - shares.sum()).toInt()).toSet()
    return shares.mapIndexed { i, share -> if (i in first) share + 1 else share }
}

/** What [quantity] of an item cost in a package, and what one costs alone. */
data class PartPrice(val quantity: Long, val ownMinor: Long, val amountMinor: Long) {
    /** Of one, to the nearest cent. */
    val inPackageMinor: Long get() = (2 * amountMinor + quantity) / (2 * quantity)
    val lower: Boolean get() = inPackageMinor < ownMinor
}

/** For each part of a package, over all the packages of the line; null when the sale does not have the items' own prices. */
val SaleLine.partPrices: List<PartPrice>?
    get() {
        val own = parts.map { it.unitPriceMinor ?: return null }
        val amounts = shares(lineTotalMinor, parts.zip(own) { part, price -> part.quantity * price })
        return parts.indices.map { PartPrice(parts[it].quantity * quantity, own[it], amounts[it]) }
    }
