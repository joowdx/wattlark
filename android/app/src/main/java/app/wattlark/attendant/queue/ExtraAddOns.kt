package app.wattlark.attendant.queue

import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.SoldAddOn
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Entry.AddedToOrder.ToLine
import app.wattlark.attendant.sale.AddOnRoom
import app.wattlark.attendant.sale.EachHas
import app.wattlark.attendant.sale.LineAddOns
import app.wattlark.attendant.sale.MOST_ADD_ONS
import app.wattlark.attendant.sale.NoRoom
import app.wattlark.attendant.sale.ShortSupply
import app.wattlark.attendant.sale.Taken
import app.wattlark.attendant.sale.TakingLine
import app.wattlark.attendant.sale.addOnsOf
import app.wattlark.attendant.sale.noneOf
import app.wattlark.attendant.sale.shortFor

// Taking add-ons for an order that was sold already (024 US8). What it has stays; only the new ones are sold.

/** One single item or package of an order, by its line in the first sale, with the add-ons that it [had] before. [number] counts all that were sold, also those that went home. */
data class OrderPlace(val line: Int, val piece: Int, val number: Int, val had: List<SoldAddOn>) {
    fun has(itemId: String): Boolean = had.any { it.itemId == itemId }
}

/** What in an order can get add-ons: a single item by its name, or a package. */
data class Extended(val kind: ItemKind, val name: String)

/** The new add-ons of [places], all sold as [of], which is [item] in the price list of now. */
data class ExtraDraft(val of: Extended, val item: CatalogueItem, val places: List<OrderPlace>, val addOns: LineAddOns) {
    val totalMinor: Long get() = addOns.totalMinor

    val isEmpty: Boolean get() = addOns.taken.isEmpty()

    /** So many of [addOn] each place gets on top of what it had. */
    fun each(addOn: CatalogueItem): EachHas = addOns.of(addOn.id) ?: noneOf(places.size)

    /** Those of [piece], or of all with null, that can take [addOn]: One only is not taken twice (AS8-2). */
    fun free(addOn: CatalogueItem, piece: Int?): List<Int> = inView(piece).filterNot { isBlocked(addOn, it) }

    /** Whether all in view had [addOn] before. */
    fun had(addOn: CatalogueItem, piece: Int?): Boolean = inView(piece).all { places[it - 1].has(addOn.id) }

    /** Whether each in view that can take [addOn] does. */
    fun isNew(addOn: CatalogueItem, piece: Int?): Boolean = free(addOn, piece).let { free -> free.isNotEmpty() && free.all { each(addOn).isOn(it) } }

    /** How many of all have [addOn], from before or new. */
    fun have(addOn: CatalogueItem): Int = places.indices.count { places[it].has(addOn.id) || each(addOn).isOn(it + 1) }

    /** For all it goes only to those that can take it and are without it, or off when none is. */
    fun tapped(addOn: CatalogueItem, piece: Int?): ExtraDraft = having(addOn, onTap(addOn, piece))

    /** Why a tap does nothing; null also when it is only had already. */
    fun whyNotTapped(addOn: CatalogueItem, piece: Int?): NoRoom? = noRoomFor(addOn, onTap(addOn, piece))

    private fun onTap(addOn: CatalogueItem, piece: Int?): EachHas {
        val free = free(addOn, piece)
        val now = each(addOn)
        return when {
            free.isEmpty() -> now
            piece != null -> now.tapped(piece, addOn.oneOnly)
            else -> isNew(addOn, null).let { off -> EachHas(now.counts.mapIndexed { at, count -> if (off || at + 1 !in free) 0 else count.coerceAtLeast(1) }) }
        }
    }

    fun more(addOn: CatalogueItem, piece: Int): ExtraDraft = if (isBlocked(addOn, piece)) this else having(addOn, each(addOn).more(piece, addOn.oneOnly))

    fun canAdd(addOn: CatalogueItem, piece: Int): Boolean = more(addOn, piece) != this

    fun less(addOn: CatalogueItem, piece: Int): ExtraDraft = having(addOn, each(addOn).less(piece))

    /** Why [wanted] cannot be in place of what is taken of [addOn]. */
    fun noRoomFor(addOn: CatalogueItem, wanted: EachHas): NoRoom? = each(addOn).noRoomFor(wanted, roomFor(addOn))

    private fun roomFor(addOn: CatalogueItem) = AddOnRoom(addOn.onHand?.let { it - each(addOn).total }, MOST_ADD_ONS - addOns.rows)

    private fun having(addOn: CatalogueItem, wanted: EachHas) =
        if (wanted == each(addOn) || noRoomFor(addOn, wanted) != null) this else copy(addOns = addOns.having(addOn.id, wanted))

    /** What the new ones use more of than there is. */
    fun shortSupplies(catalogue: Catalogue): List<ShortSupply> = catalogue.shortFor(addOns.taken.map { TakingLine(Taken(it.item.id, it.each.total)) })

    private fun inView(piece: Int?): List<Int> = if (piece == null) places.indices.map { it + 1 } else listOf(piece)

    private fun isBlocked(addOn: CatalogueItem, piece: Int) = addOn.oneOnly && places[piece - 1].has(addOn.id)

    /** After [order] or the price list changed; null when nothing can be added any more. */
    fun now(order: Order, catalogue: Catalogue, now: OrderNow? = null): ExtraDraft? {
        val fresh = order.draftOf(of, catalogue, now)?.takeIf { it.places.size == places.size } ?: return null
        val kept = fresh.copy(addOns = addOns.offering(fresh.addOns))
        return kept.addOns.taken.fold(kept) { draft, taken ->
            val counts = taken.each.counts.mapIndexed { at, count -> if (draft.isBlocked(taken.item, at + 1)) 0 else count }
            if (counts == taken.each.counts) draft else draft.copy(addOns = draft.addOns.having(taken.item.id, EachHas(counts)))
        }
    }

    /** As they are recorded, each with the line and the number of what it is for. */
    fun toLines(): List<ToLine> = places.flatMapIndexed { at, place ->
        addOns.ofPiece(at + 1).map { ToLine(place.line, of.name, it.item.addOn(place.piece, it.quantity)) }
    }
}

private fun CatalogueItem.addOn(piece: Int, quantity: Long) =
    Entry.SaleMade.AddOn(piece, Ref(id, name), kind, quantity, priceMinor, tracked, asksPhoto, asksName, queueId = queueId)

/** Without any taken, for what is in the shop as [now] says; null when the price list of now offers nothing for it, or the tablet does not know its line. */
fun Order.draftOf(of: Extended, catalogue: Catalogue, now: OrderNow? = null): ExtraDraft? {
    val item = itemId(of)?.let { id -> catalogue.items.firstOrNull { it.id == id } } ?: return null
    val offered = catalogue.addOnsOf(item)
    val places = placesOf(of, now)
    return if (offered.offered.isEmpty() || places.isEmpty()) null else ExtraDraft(of, item, places, offered)
}

private fun Order.itemId(of: Extended): String? = sold(of).firstOrNull()?.let { if (of.kind == ItemKind.Package) it.packageLine?.itemId else it.itemId }

/** In the order in which its single items are numbered everywhere; none when an older record does not name a line. */
private fun Order.placesOf(of: Extended, now: OrderNow?): List<OrderPlace> {
    val sold = sold(of)
    if (sold.any { it.line == null }) return emptyList()
    return sold.flatMap { item ->
        val count = if (of.kind == ItemKind.Package) item.packageLine?.quantity ?: 0 else item.quantity
        (1..count.toInt()).map { item to it }
    }.mapIndexedNotNull { at, (item, piece) ->
        OrderPlace(item.line ?: 0, piece, at + 1, item.addOns.filter { it.piece == piece }).takeUnless { now != null && isOut(now, of, item, piece) }
    }
}

/** For a package its first item, which has the add-ons of it. */
private fun Order.sold(of: Extended): List<SoldItem> =
    if (of.kind == ItemKind.Package) {
        items.firstsOf(of.name)
    } else {
        items.filter { it.inPackage == null && it.kind == of.kind && it.name == of.name }
    }
