package app.wattlark.attendant.sale

import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.PackagePart
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.machine
import app.wattlark.attendant.records.Entry

/** A part of one package in the sale. A choice has a name and [options]; a fixed part is its only option. */
data class DraftPart(val quantity: Long, val choice: String?, val options: List<CatalogueItem>, val pickedId: String?) {
    /** Null when the owner took the picked product out of the choice. */
    val item: CatalogueItem? get() = options.firstOrNull { it.id == pickedId }
    val name: String get() = choice ?: item?.name.orEmpty()

    fun picking(itemId: String) = if (options.any { it.id == itemId }) copy(pickedId = itemId) else this

    /** What stays the same part when the owner changes the package. */
    internal val slot: Any? get() = choice?.let { "choice" to it } ?: pickedId
}

/** One line of the sale on screen, at the price of now; of a package it also keeps what was shown when it was added. */
data class DraftLine(
    val item: CatalogueItem,
    val quantity: Long,
    val parts: List<DraftPart> = emptyList(),
    private val shownMinor: Long = item.priceMinor,
    private val shownParts: List<DraftPart> = parts,
) {
    /** The same package with other picks is another line. */
    val key: String get() = (listOf(item.id) + parts.filter { it.choice != null }.map { it.pickedId.orEmpty() }).joinToString(" ")
    val totalMinor: Long get() = item.priceMinor * quantity
    val makesOrder: Boolean get() = item.kind.machine != null || parts.any { it.item?.kind?.machine != null }

    /** The first choice whose product is gone. */
    val missingPick: String? get() = parts.firstOrNull { it.item == null }?.name

    /** Since it was added. A pick is the attendant's own change, and a pick that is gone is said by its chip. */
    val changes: List<PackageChange> get() = if (item.kind == ItemKind.Package) priceChange() + partChanges() else emptyList()

    /** Another product in the choice at this place among the [parts]; two choices may have the same name. */
    fun picking(place: Int, itemId: String) = copy(parts = parts.mapIndexed { i, part -> if (i == place) part.picking(itemId) else part })

    /** As [catalogue] has it now, with the same picks, asking for what it did when it was added. An item that is gone stays as it was. */
    internal fun of(catalogue: Catalogue): DraftLine {
        val now = catalogue.items.firstOrNull { it.id == item.id } ?: return this
        return copy(item = now.askingAs(item), parts = catalogue.partsOf(now).withPicksOf(parts).askingAs(parts))
    }

    /** A choice that is new has no pick, so that the attendant sees it. */
    private fun List<DraftPart>.withPicksOf(before: List<DraftPart>): List<DraftPart> {
        val picked = before.filter { it.choice != null }
        val choices = filter { it.choice != null }.mapIndexed { i, choice ->
            val same = picked.getOrNull(i)?.takeIf { it.choice == choice.choice } ?: picked.firstOrNull { it.choice == choice.choice }
            choice.copy(pickedId = same?.pickedId)
        }.iterator()
        return map { if (it.choice != null) choices.next() else it }
    }

    private fun priceChange() = listOfNotNull(PackageChange.Price(item.priceMinor, shownMinor).takeIf { item.priceMinor != shownMinor })

    private fun partChanges(): List<PackageChange> {
        val now = parts.bySlot()
        val was = shownParts.bySlot()
        return (now - was.keys).values.map { PackageChange.NowWith(it.quantity, it.name) } +
            (was - now.keys).values.map { PackageChange.NoLongerWith(it.name) } +
            now.filter { (slot, part) -> was[slot]?.let { it.quantity != part.quantity } == true }.values.map { PackageChange.NowSoMany(it.quantity, it.name) }
    }

    private fun List<DraftPart>.bySlot(): Map<Any?, DraftPart> =
        groupBy { it.slot }.mapValues { (_, same) -> same.first().copy(quantity = same.sumOf { it.quantity }) }
}

/** What the owner changed in a package while it was in the sale. */
sealed interface PackageChange {
    data class Price(val nowMinor: Long, val wasMinor: Long) : PackageChange
    data class NowWith(val quantity: Long, val name: String) : PackageChange
    data class NoLongerWith(val name: String) : PackageChange
    data class NowSoMany(val quantity: Long, val name: String) : PackageChange
}

/** One of [item], a package with its usual products. */
fun Catalogue.lineOf(item: CatalogueItem) = DraftLine(item, 1, partsOf(item))

private fun Catalogue.partsOf(item: CatalogueItem): List<DraftPart> {
    if (item.parts.isEmpty()) return emptyList()
    val byId = items.associateBy { it.id }
    return item.parts.map { it.draft(byId) }
}

private fun PackagePart.draft(byId: Map<String, CatalogueItem>) = DraftPart(quantity, name, items.mapNotNull(byId::get), usual)

/** Lines that became the same are one, at the place of the first. */
fun List<DraftLine>.merged(): List<DraftLine> =
    groupBy { it.key }.values.map { same -> same.first().copy(quantity = same.sumOf { it.quantity }) }

fun List<DraftLine>.pricedBy(catalogue: Catalogue?): List<DraftLine> =
    if (catalogue == null) this else map { it.of(catalogue) }.merged()

val List<DraftLine>.missingPick: String? get() = firstNotNullOfOrNull { it.missingPick }

/** Something about a package that the attendant has to see before it is sold. */
val List<DraftLine>.packagesChanged: Boolean get() = any { it.changes.isNotEmpty() || it.missingPick != null }

fun DraftLine.sold() = Entry.SaleMade.Line(
    item = Ref(item.id, item.name),
    kind = item.kind,
    quantity = quantity,
    priceMinor = item.priceMinor,
    parts = parts.mapNotNull { it.sold() },
    tracked = item.tracked,
    asksPhoto = item.asksPhoto,
    asksName = item.asksName,
)

private fun DraftPart.sold() = item?.let {
    Entry.SaleMade.Part(Ref(it.id, it.name), it.kind, quantity, choice, it.tracked, it.asksPhoto, it.asksName)
}
