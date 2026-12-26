package app.wattlark.attendant.sale

import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.CatalogueItem

/** An add-on that a line of the sale has, at the price of now. */
data class DraftAddOn(val item: CatalogueItem, val each: EachHas) {
    val totalMinor: Long get() = item.priceMinor * each.total
}

/** So many of an add-on with one single item. */
data class TakenAddOn(val item: CatalogueItem, val quantity: Long) {
    val amountMinor: Long get() = item.priceMinor * quantity
}

/** An add-on that a variant with these [values] is not offered. */
data class RefusedAddOn(val item: CatalogueItem, val values: List<String>)

/** What a line [offered] on top, in the owner's order, and what its single items have [taken]; [seen] is that as the attendant took it. */
data class LineAddOns(
    val offered: List<CatalogueItem> = emptyList(),
    val taken: List<DraftAddOn> = emptyList(),
    private val seen: List<DraftAddOn> = taken,
    /** Shown with the reason, so that nobody looks for them. */
    val refused: List<RefusedAddOn> = emptyList(),
) {
    val isEmpty: Boolean get() = offered.isEmpty() && refused.isEmpty()
    val totalMinor: Long get() = taken.sumOf { it.totalMinor }

    /** Each add-on counts once for each single item that has it. */
    val rows: Int get() = taken.sumOf { it.each.rows }

    /** What the owner changed about them meanwhile. */
    val changes: List<PackageChange>
        get() = seen.flatMap { was ->
            val now = taken.firstOrNull { it.item.id == was.item.id } ?: return@flatMap listOf(PackageChange.AddOnGone(was.item.name))
            listOfNotNull(
                PackageChange.AddOnPrice(now.item.name, now.item.priceMinor, was.item.priceMinor).takeIf { now.item.priceMinor != was.item.priceMinor },
                PackageChange.AddOnOnlyOne(now.item.name).takeIf { now.each != was.each },
            )
        }

    fun of(itemId: String): EachHas? = taken.firstOrNull { it.item.id == itemId }?.each

    fun ofPiece(piece: Int): List<TakenAddOn> = taken.filter { it.each.isOn(piece) }.map { TakenAddOn(it.item, it.each[piece]) }

    /** The attendant's own change of one of the [offered]. */
    internal fun having(itemId: String, each: EachHas): LineAddOns {
        val item = offered.firstOrNull { it.id == itemId } ?: return this
        val had = taken.firstOrNull { it.item.id == itemId }?.item ?: item
        val now = DraftAddOn(item.askingAs(had), each)
        return copy(taken = taken.with(now).inOrderOf(offered), seen = seen.with(now))
    }

    internal fun times(items: Int) = changing { it.times(items) }

    internal fun withoutItem(piece: Int) = changing { it.withoutItem(piece) }

    /** Those of the [theirs] single items of [other] come after the [mine] of this one. */
    internal fun followedBy(other: LineAddOns, mine: Int, theirs: Int) =
        copy(taken = taken.followedBy(other.taken, mine, theirs).inOrderOf(offered), seen = seen.followedBy(other.seen, mine, theirs))

    /** What is [now] offered: the rest comes off, and One only leaves one. A change that is taken back is no change. They ask for what they did when they were taken. */
    internal fun offering(now: LineAddOns) = copy(
        offered = now.offered,
        refused = now.refused,
        taken = seen.mapNotNull { had ->
            now.offered.firstOrNull { it.id == had.item.id }?.let { DraftAddOn(it.askingAs(had.item), if (it.oneOnly) had.each.onlyOne() else had.each) }
        }.inOrderOf(now.offered),
    )

    /** With another variant, by the attendant's own change: what is not in [now] comes off for good. */
    internal fun movedTo(now: LineAddOns): LineAddOns {
        val kept = taken.map { it.item.id }.filter { id -> now.offered.any { it.id == id } }
        return copy(seen = seen.filter { it.item.id in kept }).offering(now)
    }

    private fun changing(change: (EachHas) -> EachHas) = copy(taken = taken.changed(change), seen = seen.changed(change))
}

val List<TakenAddOn>.asksPhoto: Asks get() = maxOfOrNull { it.item.asksPhoto } ?: Asks.No

private fun List<DraftAddOn>.inOrderOf(offered: List<CatalogueItem>) = sortedBy { addOn -> offered.indexOfFirst { it.id == addOn.item.id } }

private fun List<DraftAddOn>.with(addOn: DraftAddOn): List<DraftAddOn> {
    val now = if (none { it.item.id == addOn.item.id }) this + addOn else map { if (it.item.id == addOn.item.id) addOn else it }
    return now.filter { it.each.total > 0 }
}

private fun List<DraftAddOn>.changed(change: (EachHas) -> EachHas) = map { it.copy(each = change(it.each)) }.filter { it.each.total > 0 }

private fun List<DraftAddOn>.followedBy(other: List<DraftAddOn>, mine: Int, theirs: Int) = (this + other).distinctBy { it.item.id }.map { addOn ->
    fun List<DraftAddOn>.each(items: Int) = firstOrNull { it.item.id == addOn.item.id }?.each ?: noneOf(items)
    addOn.copy(each = EachHas(each(mine).counts + other.each(theirs).counts))
}
