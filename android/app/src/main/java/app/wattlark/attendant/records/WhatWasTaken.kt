package app.wattlark.attendant.records

import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.sale.Taken
import app.wattlark.attendant.sale.TakingLine
import app.wattlark.attendant.sale.usedBy

// What a record that is still on this tablet took off the shelf (027 research R5).

/** A record that an answer of the server does not include, with the units that it sold and used of each item. */
internal class Missing(val entry: Entry, val time: MadeTime, items: List<CatalogueItem>) {
    private val lines = entry.taking
    private val used = items.usedBy(lines)
    private val taken = (lines.flatMap { it.sold } + used.map { Taken(it.productId, it.units) }).groupBy({ it.itemId }, { it.quantity }).mapValues { it.value.sum() }

    val changesUnits: Boolean get() = entry is Entry.StockMoved || used.isNotEmpty() || entry.sellsProducts

    fun unitsOf(itemId: String): Long = taken[itemId] ?: 0
}

private val Entry.taking: List<TakingLine>
    get() = when (this) {
        is Entry.SaleMade -> lines.map { it.taking }
        is Entry.AddedToOrder -> addOns.map { TakingLine(it.addOn.taken) }
        else -> emptyList()
    }

private val Entry.sellsProducts: Boolean
    get() = when (this) {
        is Entry.SaleMade -> lines.any { line -> line.contents.any { it.kind == ItemKind.Product } || line.addOns.any { it.kind == ItemKind.Product } }
        is Entry.AddedToOrder -> addOns.any { it.addOn.kind == ItemKind.Product }
        else -> false
    }

private val Entry.SaleMade.Line.taking: TakingLine
    get() = TakingLine(Taken(item.id, quantity), parts.map { Taken(it.item.id, it.quantity) }, addOns.map { it.taken })

private val Entry.SaleMade.AddOn.taken: Taken get() = Taken(item.id, quantity)
