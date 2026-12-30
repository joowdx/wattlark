package app.wattlark.attendant.ui.sale

import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Machine
import app.wattlark.attendant.api.Sold
import app.wattlark.attendant.api.machine
import app.wattlark.attendant.pay.ShownCode
import app.wattlark.attendant.photos.ServicePhoto
import app.wattlark.attendant.records.having
import app.wattlark.attendant.sale.AddOnRoom
import app.wattlark.attendant.sale.AskingItem
import app.wattlark.attendant.sale.DraftLine
import app.wattlark.attendant.sale.Lack
import app.wattlark.attendant.sale.MOST_ADD_ONS
import app.wattlark.attendant.sale.PhotoPlace
import app.wattlark.attendant.sale.SellCard
import app.wattlark.attendant.sale.ShortSupply
import app.wattlark.attendant.sale.Shortage
import app.wattlark.attendant.sale.SingleItem
import app.wattlark.attendant.sale.UnitsLeft
import app.wattlark.attendant.sale.askingItems
import app.wattlark.attendant.sale.asksName
import app.wattlark.attendant.sale.has
import app.wattlark.attendant.sale.haveOneOf
import app.wattlark.attendant.sale.isStopped
import app.wattlark.attendant.sale.lacking
import app.wattlark.attendant.sale.leftAfterUses
import app.wattlark.attendant.sale.leftToSell
import app.wattlark.attendant.sale.lineFrom
import app.wattlark.attendant.sale.lineOf
import app.wattlark.attendant.sale.missingPick
import app.wattlark.attendant.sale.named
import app.wattlark.attendant.sale.packagesChanged
import app.wattlark.attendant.sale.pricedBy
import app.wattlark.attendant.sale.sellCards
import app.wattlark.attendant.sale.shortSupplies
import app.wattlark.attendant.sale.shortage
import app.wattlark.attendant.sale.singleItems
import app.wattlark.attendant.ui.components.Status

/** The kind chips. */
enum class KindFilter(val kind: ItemKind?) {
    All(null),
    Wash(ItemKind.Washer),
    Dry(ItemKind.Dryer),
    Packages(ItemKind.Package),
    Services(ItemKind.Service),
    Products(ItemKind.Product),
}

sealed interface SaleProblem {
    data object NoOpenShift : SaleProblem

    /** Nothing was kept; the sale stays on screen. */
    data object TabletFull : SaleProblem

    /** Not one object: each try leads to the name again. */
    class NameNeeded : SaleProblem

    /** As [NameNeeded], to the single item that [item] names. */
    class PhotoNeeded(val place: PhotoPlace, val item: String) : SaleProblem

    /** The sale takes more of a product than there is, because others sold it meanwhile. */
    data class NotEnough(val of: Shortage) : SaleProblem

    data class ReferenceUsed(val used: UsedReference) : SaleProblem

    /** Any other refusal (`invalid`, `reference_used`, ...): the server's own words. */
    data class Refused(val message: String?) : SaleProblem
}

/** [kept] when the sale is on the tablet and still has to be sent; [order] when it made one. */
data class RecordedSale(
    val totalMinor: Long,
    val kept: Boolean,
    val photoLost: Boolean = false,
    val order: NewOrder? = null,
    /** There was no room for the photos of what was sold. */
    val servicePhotosLost: Boolean = false,
)

/** What the attendant writes on the bag; [owedMinor] when the order is to be paid later. Without [laundry] nothing goes in a machine. */
data class NewOrder(val number: Long, val name: String?, val owedMinor: Long?, val laundry: Boolean = true)

data class SaleScreenState(
    val catalogue: Catalogue? = null,
    /** Without the server: when the prices on screen were received. */
    val pricesFromMs: Long? = null,
    val offline: Boolean = false,
    /** The units on hand are this tablet's, not the shop's. */
    val unitsAreOwn: Boolean = false,
    val loading: Boolean = true,
    val refreshing: Boolean = false,
    val filter: KindFilter = KindFilter.All,
    /** As typed in the search. */
    val searched: String = "",
    val lines: List<DraftLine> = emptyList(),
    val payment: SalePayment = SalePayment(),
    /** As typed, for the bag. */
    val name: String = "",
    private val namesInQueue: List<String> = emptyList(),
    private val nextNumber: Long? = null,
    val sheetOpen: Boolean = false,
    val busy: Boolean = false,
    val banner: Status? = null,
    val problem: SaleProblem? = null,
    val removed: Removed? = null,
    val recorded: RecordedSale? = null,
    val photographing: Photographing? = null,
    /** Whose add-ons are open. */
    val addOnsOpen: AddOnsOpen? = null,
    /** Whose variants are open. */
    val variantsOpen: VariantsOpen? = null,
    /** A change that waits for a yes, because photos or add-ons go with it. */
    val erasing: Erasing? = null,
) {
    /** All, and then in the owner's order each kind that the shop sells something of (028 US6). */
    val filters: List<KindFilter>
        get() {
            val sold = soldAlone.map { it.kind }.toSet()
            return listOf(KindFilter.All) + catalogue?.kinds.orEmpty().filter { it in sold }.mapNotNull { kind -> KindFilter.entries.find { it.kind == kind } }
        }

    /** What is sold on its own; add-ons and choices are offered with what they belong to. */
    val items: List<CatalogueItem> get() = soldAlone.filter { filter.kind == null || it.kind == filter.kind }
    private val soldAlone: List<CatalogueItem> get() = catalogue?.items.orEmpty().filter { it.sold == Sold.Alone }

    /** The kinds of [items] in the owner's order. Wash and Dry have no title, so they share a row where they are together. */
    val sections: List<List<ItemKind>>
        get() {
            val shown = items.map { it.kind }.toSet()
            return catalogue?.kinds.orEmpty().filter { it in shown }.fold(emptyList()) { rows, kind ->
                val row = rows.lastOrNull().orEmpty()
                if (kind.machine != null && row.any { it.machine != null }) rows.dropLast(1) + listOf(row + kind) else rows + listOf(listOf(kind))
            }
        }

    /** What the search finds, of every kind; null while there is none. */
    val found: List<CatalogueItem>? by lazy { soldAlone.named(searched) }
    val sellCards: List<SellCard> get() = catalogue?.sellCards(items).orEmpty()
    val count: Long get() = lines.sumOf { it.quantity }
    val totalMinor: Long get() = lines.sumOf { it.totalMinor }

    /** The code on the payment screen, for the total as it is now. */
    val code: ShownCode? get() = payment.code(totalMinor)
    val canConfirm: Boolean get() = !busy && lines.isNotEmpty() && missingPick == null && !lines.isStopped && payment.isComplete

    /** A choice without a product: one must be picked before the sale is recorded. */
    val missingPick: String? get() = lines.missingPick

    /** Washes, dries and tracked services make an order (014 FR-001, 021 FR-013), also those in a package. */
    val makesOrder: Boolean get() = lines.any { it.makesOrder }

    /** Whether the bag needs a name, by the strictest of what is sold (021 FR-011). */
    val asksName: Asks get() = askingItems.map { it.asking }.asksName

    /** What there is not enough of, then the first of what the items ask for and the sale does not have. */
    val lack: SaleProblem? get() = shortage?.let { SaleProblem.NotEnough(it) } ?: asked
    internal val shortage: Shortage? get() = catalogue?.shortage(lines)

    /** What the sale uses more of than there is: a warning, and no reason to stop (027 FR-013). */
    val shortSupplies: List<ShortSupply> get() = catalogue?.shortSupplies(lines).orEmpty()

    private val asked: SaleProblem?
        get() = when (val first = askingItems.map { it.asking }.lacking(name).firstOrNull()) {
            is Lack.Photo -> askingItems[first.at].all[first.piece - 1].let { SaleProblem.PhotoNeeded(it.place, it.label) }
            Lack.Name -> SaleProblem.NameNeeded()
            null -> null
        }

    /** Where a tap on Confirm led to, while it is still missing. */
    val photoNeeded: SaleProblem.PhotoNeeded? get() = problem as? SaleProblem.PhotoNeeded

    /** What the camera is open for. */
    val photographed: SingleItem? get() = photographing?.let { turn -> singleItems.firstOrNull { it.place == turn.place } }
    val canTakePhoto: Boolean get() = photographing?.replacing != null || photographed?.photos?.areAll == false
    val servicePhotos: List<ServicePhoto> get() = singleItems.flatMap { it.photos.taken }
    private val singleItems: List<SingleItem> get() = lines.flatMap { it.singleItems }
    private val askingItems: List<AskingItem> get() = lines.flatMap { it.askingItems }

    /** Names in the queue that hold what is typed: a customer who buys one more dry is there already. */
    val offeredNames: List<String>
        get() = if (name.isBlank()) emptyList() else namesInQueue.filter { it.contains(name.trim(), ignoreCase = true) && it != name.trim() }.take(NAMES_OFFERED)

    /** An order needs its number before the sale is recorded. */
    fun canAdd(item: CatalogueItem): Boolean = nextNumber != null || catalogue?.lineOf(item)?.makesOrder != true

    private val leftToSell: UnitsLeft by lazy { catalogue?.leftToSell(lines).orEmpty() }
    private val leftAfterUses: UnitsLeft by lazy { catalogue?.leftAfterUses(lines).orEmpty() }

    /** With the units that this sale leaves. Too few is said by the sale, so the card stops at none, or at what was below zero before. */
    fun shown(item: CatalogueItem): CatalogueItem {
        val now = item.onHand ?: return item
        val left = leftAfterUses[item.id] ?: return item
        return item.having(left.coerceAtLeast(minOf(now, 0)))
    }

    fun shown(card: SellCard): SellCard = card.copy(item = shown(card.item))

    /** One more of [item] as a tap adds it, or null when there is not enough on hand (010 FR-006). */
    fun oneOf(item: CatalogueItem): DraftLine? = catalogue?.lineFrom(leftToSell, item)

    /** How many more of the add-on the sale can take. */
    fun roomFor(addOn: CatalogueItem) = AddOnRoom(leftToSell[addOn.id], MOST_ADD_ONS - lines.sumOf { it.addOns.rows })

    fun hasOneMoreOf(line: DraftLine): Boolean = line.stop == null && leftToSell.haveOneOf(line)

    /** Whether all of [line] can be [variant] instead. */
    fun canBecome(line: DraftLine, variant: CatalogueItem): Boolean = variant.id == line.item.id || leftToSell.has(variant.id, line.quantity)

    /** How many of a card's item, or of all its variants, are in the sale. */
    fun inSale(card: SellCard): Long =
        lines.filter { if (card.familyId == null) it.item.id == card.item.id else it.familyId == card.familyId }.sumOf { it.quantity }

    /** Whether every package of [line] can have [itemId] in the choice at [place]. */
    fun canPick(line: DraftLine, place: Int, itemId: String): Boolean {
        val part = line.parts.getOrNull(place) ?: return false
        return part.pickedId == itemId || leftToSell.has(itemId, part.quantity * line.quantity)
    }

    fun machinesFor(item: CatalogueItem): List<Machine> = catalogue?.machines.orEmpty().filter { it.kind == item.kind.machine }
}

private const val NAMES_OFFERED = 3

/** Once a method is chosen the prices stay: the customer may already be paying the total on screen. So does a package under the camera. */
internal fun SaleScreenState.withPricesOfNow() = if (payment.method == null && photographing == null) withLines(lines.pricedBy(catalogue)) else this

/** By its name too: when others were taken off, another item may have that number, or this one another name. */
private fun List<DraftLine>.stillLack(needed: SaleProblem.PhotoNeeded) =
    any { line -> line.singleItems.any { it.place == needed.place && it.label == needed.item && it.lacksPhoto } }

private fun SaleScreenState.hasSolved(problem: SaleProblem?) = when (problem) {
    is SaleProblem.PhotoNeeded -> !lines.stillLack(problem)
    is SaleProblem.NotEnough -> problem.of != shortage
    else -> false
}

/** Undo goes when its line changes in another way. A sale that no longer makes an order cannot be paid later. The banner stands while a package differs from what was shown. */
internal fun SaleScreenState.withLines(now: List<DraftLine>): SaleScreenState {
    val settled = now.isEmpty() || lines.packagesChanged
    val changed = copy(
        lines = now,
        removed = removed?.takeIf { gone -> lines.firstOrNull { it.id == gone.line.id } == now.firstOrNull { it.id == gone.line.id } },
        banner = if (now.packagesChanged) Status.PricesChanged else banner.takeUnless { it == Status.PricesChanged && settled },
    )
    val said = changed.copy(problem = problem.takeUnless { changed.hasSolved(it) })
    return if (payment.isLater && !changed.makesOrder) said.copy(payment = payment.cash()) else said
}
