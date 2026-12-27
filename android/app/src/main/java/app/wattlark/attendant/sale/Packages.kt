package app.wattlark.attendant.sale

import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.Family
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Sold
import app.wattlark.attendant.api.SoldVariant
import app.wattlark.attendant.api.machine
import app.wattlark.attendant.photos.NumberedPhotos
import app.wattlark.attendant.records.Entry

/** A part of one package in the sale. A choice has a name and [options]; a fixed part is its only option. */
data class DraftPart(
    val quantity: Long,
    val choice: String?,
    val options: List<CatalogueItem>,
    val pickedId: String?,
    val photos: NumberedPhotos = NumberedPhotos(),
    /** The values of each of the [options] by its id, when they are all variants of one item. */
    private val variantNames: Map<String, String> = emptyMap(),
) {
    /** Null when the owner took the picked product out of the choice, or when the usual one ran out. */
    val item: CatalogueItem? get() = options.firstOrNull { it.id == pickedId }
    val name: String get() = choice ?: item?.name.orEmpty()

    /** What tells one of the [options] from the others. */
    fun nameOf(option: CatalogueItem): String = variantNames[option.id] ?: option.name

    /** In so many [packages]. The photos stay with the single items while the pick asks for them. */
    internal fun picking(itemId: String, packages: Long): DraftPart {
        val pick = options.firstOrNull { it.id == itemId } ?: return this
        return copy(pickedId = pick.id, photos = photos.asked(countIn(packages)) { pick.asksPhoto })
    }

    /** How many there are in so many [packages]. */
    internal fun countIn(packages: Long): Int = (packages * quantity).toInt()

    /** Without those that came in this one of the packages. */
    internal fun withoutPackage(piece: Int) = copy(photos = photos.withoutItems(countIn(piece - 1L) + 1..countIn(piece.toLong())))

    /** What stays the same part when the owner changes the package. */
    internal val slot: Any? get() = choice?.let { "choice" to it } ?: pickedId
}

/** One line of the sale on screen, at the price of now; of a package or a variant it also keeps what was shown when it was added. */
data class DraftLine(
    val item: CatalogueItem,
    val quantity: Long,
    val parts: List<DraftPart> = emptyList(),
    /** Given when it is added, one for each line of the sale. */
    val id: Int = 0,
    val photos: NumberedPhotos = NumberedPhotos(),
    /** Of its single items; of a package these are the packages themselves. */
    val addOns: LineAddOns = LineAddOns(),
    /** Null when the item has no variants. */
    val variant: SoldVariant? = null,
    /** Why it cannot be sold as it is. */
    val stop: PackageChange.Stop? = null,
    private val shownMinor: Long = item.priceMinor,
    private val shownParts: List<DraftPart> = parts,
) {
    /** The same package with other picks is another line. */
    val key: String get() = (listOf(item.id) + parts.filter { it.choice != null }.map { it.pickedId.orEmpty() }).joinToString(" ")

    /** The item, without the values of its variant. */
    val name: String get() = variant?.name ?: item.name

    /** As in "Premium, White"; null when the item has no variants, and empty while one must be picked. */
    val values: String? get() = variant?.valueNames
    internal val familyId: String? get() = (stop as? PackageChange.NowInVariants)?.familyId ?: item.family
    internal val picked: Picked get() = if (stop is PackageChange.NowInVariants) emptyList() else item.values

    /** Without its add-ons. */
    val ownMinor: Long get() = item.priceMinor * quantity
    val totalMinor: Long get() = ownMinor + addOns.totalMinor
    val makesOrder: Boolean
        get() = item.makesOrder || parts.any { it.item?.makesOrder == true } || addOns.taken.any { it.item.makesOrder }

    /** The first choice without a product. */
    val missingPick: String? get() = parts.firstOrNull { it.item == null }?.name

    /** Whether the owner took a picked product out of its choice. */
    internal val pickIsGone: Boolean get() = parts.any { it.pickedId != null && it.item == null }

    /** Since it was added. A pick is the attendant's own change, and a pick that is gone is said by its chip. */
    val changes: List<PackageChange>
        get() = when {
            stop != null -> listOf(stop)
            item.kind == ItemKind.Package -> priceChange() + partChanges() + addOns.changes
            item.family != null -> priceChange() + addOns.changes
            else -> addOns.changes
        }

    /** Another item in the choice at this place among the [parts]; two choices may have the same name. */
    fun picking(place: Int, itemId: String) = copy(parts = parts.mapIndexed { i, part -> if (i == place) part.picking(itemId, quantity) else part })

    /** So [each] of the single items has of the add-on. */
    fun taking(itemId: String, each: EachHas) = copy(addOns = addOns.having(itemId, each)).withPhotosAsked()

    /** So many of it; the last ones go, with their photos and add-ons, and new ones have none. */
    fun times(quantity: Long) = copy(
        quantity = quantity,
        photos = photos.ofFirst(quantity.toInt()),
        addOns = addOns.times(quantity.toInt()),
        parts = parts.map { it.copy(photos = it.photos.ofFirst(it.countIn(quantity))) },
    )

    /** One less: the single item [piece], and the others keep their photos and add-ons. */
    fun withoutItem(piece: Int) = copy(
        photos = photos.withoutItems(piece..piece),
        addOns = addOns.withoutItem(piece),
        parts = parts.map { it.withoutPackage(piece) },
    ).times(quantity - 1)

    /** What is sold in [other], the same with the same picks, comes after all of this one. */
    internal fun followedBy(other: DraftLine) = copy(
        quantity = quantity + other.quantity,
        photos = photos.followedBy(other.photos, after = quantity.toInt()),
        addOns = addOns.followedBy(other.addOns, mine = quantity.toInt(), theirs = other.quantity.toInt()),
        parts = parts.mapIndexed { at, part ->
            val same = other.parts.getOrNull(at)?.takeIf { it.pickedId == part.pickedId } ?: return@mapIndexed part
            part.copy(photos = part.photos.followedBy(same.photos, after = part.countIn(quantity)))
        },
    )

    /** As [catalogue] has it now, with the same picks, asking for what it did when it was added. An item that is gone stays as it was, and says so. */
    internal fun of(catalogue: Catalogue): DraftLine {
        val now = catalogue.items.firstOrNull { it.id == item.id && it.sold != Sold.NotSold }
        val family = catalogue.familySince(this, now)
        if (family != null) return copy(item = now?.askingAs(item) ?: item, variant = SoldVariant(family.name, emptyList()), stop = PackageChange.NowInVariants(family.id))
        if (now == null) return copy(stop = PackageChange.NoLongerSold)
        return copy(
            item = now.askingAs(item),
            variant = catalogue.variantOf(now),
            stop = null,
            parts = catalogue.partsOf(now).withPicksOf(parts).withPhotosOf(parts).askingAs(parts),
            addOns = addOns.offering(catalogue.addOnsOf(now)),
        ).withPhotosAsked()
    }

    /** The attendant's own change to the variant [now]: as many, with the photos and add-ons that it has too. */
    internal fun ofVariant(now: CatalogueItem, catalogue: Catalogue) = copy(
        item = now,
        variant = catalogue.variantOf(now),
        stop = null,
        addOns = addOns.movedTo(catalogue.addOnsOf(now)),
        shownMinor = now.priceMinor,
    ).withPhotosAsked()

    /** Whether something was taken for its single items that is theirs alone. */
    private val hasOwn: Boolean get() = addOns.taken.isNotEmpty() || (1..quantity.toInt()).any { photos[it].taken.isNotEmpty() }

    /** The same thing; but the photos and add-ons of a variant stay on their own line (025 AS2-6). */
    internal fun isOneWith(other: DraftLine) = key == other.key && stop == other.stop && (item.family == null || !hasOwn && !other.hasOwn)

    /** What nothing asks a photo of any more has none. */
    private fun withPhotosAsked() = copy(photos = photos.asked(quantity.toInt(), ::asksPhotoOf))

    /** A choice that is new has no pick, so that the attendant sees it. */
    private fun List<DraftPart>.withPicksOf(before: List<DraftPart>): List<DraftPart> {
        val picked = before.filter { it.choice != null }
        val choices = filter { it.choice != null }.mapIndexed { i, choice ->
            val same = picked.getOrNull(i)?.takeIf { it.choice == choice.choice } ?: picked.firstOrNull { it.choice == choice.choice }
            choice.copy(pickedId = same?.pickedId)
        }.iterator()
        return map { if (it.choice != null) choices.next() else it }
    }

    /** A part that is still there keeps its photos, of as many as there are now. */
    private fun List<DraftPart>.withPhotosOf(before: List<DraftPart>): List<DraftPart> {
        val left = before.toMutableList()
        return map { part ->
            val same = left.firstOrNull { it.slot == part.slot && it.pickedId == part.pickedId } ?: return@map part
            left.remove(same)
            part.copy(photos = same.photos.ofFirst(part.countIn(quantity)))
        }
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

/** Washes, dries and tracked services are followed in the queue until they are fetched. */
private val CatalogueItem.makesOrder get() = kind.machine != null || tracked

/** What the owner changed in a line, a package or its add-ons, while it was in the sale. */
sealed interface PackageChange {
    data class Price(val nowMinor: Long, val wasMinor: Long) : PackageChange
    data class NowWith(val quantity: Long, val name: String) : PackageChange
    data class NoLongerWith(val name: String) : PackageChange
    data class NowSoMany(val quantity: Long, val name: String) : PackageChange
    data class AddOnPrice(val name: String, val nowMinor: Long, val wasMinor: Long) : PackageChange
    data class AddOnGone(val name: String) : PackageChange

    /** The rest of it came off. */
    data class AddOnOnlyOne(val name: String) : PackageChange

    /** The line has to go, or be another variant, before the sale is recorded. */
    sealed interface Stop : PackageChange
    data object NoLongerSold : Stop
    data class NowInVariants(val familyId: String) : Stop
}

/** One of [item], a package with its usual products, and with no add-ons taken. */
fun Catalogue.lineOf(item: CatalogueItem) = DraftLine(item, 1, partsOf(item), addOns = addOnsOf(item), variant = variantOf(item))

/** What [item] is offered, with none taken. */
internal fun Catalogue.addOnsOf(item: CatalogueItem): LineAddOns {
    val (offered, refused) = item.addOns.mapNotNull { offer -> items.firstOrNull { it.id == offer.id }?.let { it to offer.notFor } }
        .partition { (_, notFor) -> notFor.isEmpty() }
    return LineAddOns(offered.map { it.first }, refused = refused.map { (addOn, notFor) -> RefusedAddOn(addOn, valueNames(item, notFor)) })
}

/** The family that the item of [line] became, which has no variant picked yet. The item is [now] one of them, or was dropped for them. */
private fun Catalogue.familySince(line: DraftLine, now: CatalogueItem?): Family? = when {
    line.item.family != null && line.stop !is PackageChange.NowInVariants -> null
    now != null -> families.firstOrNull { it.id == now.family }
    else -> families.firstOrNull { it.id == line.familyId || it.name == line.item.name }
}

private fun Catalogue.partsOf(item: CatalogueItem): List<DraftPart> {
    if (item.parts.isEmpty()) return emptyList()
    val byId = items.associateBy { it.id }
    return item.parts.map { part ->
        val options = part.items.mapNotNull(byId::get)
        DraftPart(part.quantity, part.name, options, part.usual, variantNames = if (part.name == null) emptyMap() else variantNamesOf(options))
    }
}

private fun Catalogue.variantNamesOf(options: List<CatalogueItem>): Map<String, String> {
    if (options.distinctBy { it.family }.size != 1) return emptyMap()
    return options.mapNotNull { option -> variantOf(option)?.let { option.id to it.valueNames } }.toMap()
}

/** Lines that became the same are one, at the place of the first. */
fun List<DraftLine>.merged(): List<DraftLine> = fold(emptyList()) { lines, line ->
    val same = lines.firstOrNull { it.isOneWith(line) }
    if (same == null) lines + line else lines.map { if (it === same) it.followedBy(line) else it }
}

/** With this [change] of the lines, which can make some the same. A line that keeps its picks stays where it is. */
internal fun List<DraftLine>.changed(change: (DraftLine) -> DraftLine): List<DraftLine> {
    val now = map(change)
    return if (now.map { it.key } == map { it.key }) now else now.merged()
}

internal fun DraftLine.photographing(place: PhotoPlace, change: NumberedPhotos.() -> NumberedPhotos): DraftLine =
    if (place.part == null) {
        copy(photos = photos.change())
    } else {
        copy(parts = parts.mapIndexed { at, part -> if (at == place.part) part.copy(photos = part.photos.change()) else part })
    }

fun List<DraftLine>.pricedBy(catalogue: Catalogue?): List<DraftLine> =
    if (catalogue == null) this else changed { it.of(catalogue) }

val List<DraftLine>.missingPick: String? get() = firstNotNullOfOrNull { it.missingPick }

/** A line that cannot be sold as it is. */
val List<DraftLine>.isStopped: Boolean get() = any { it.stop != null }

/** Something about a package, a variant or an add-on that the attendant has to see before it is sold. */
val List<DraftLine>.packagesChanged: Boolean get() = any { it.changes.isNotEmpty() || it.pickIsGone }

/** As recorded at [nowMs] on the tablet's running clock. */
fun DraftLine.sold(nowMs: Long) = Entry.SaleMade.Line(
    item = Ref(item.id, item.name),
    kind = item.kind,
    quantity = quantity,
    priceMinor = item.priceMinor,
    parts = parts.mapNotNull { it.sold(nowMs) },
    tracked = item.tracked,
    asksPhoto = item.asksPhoto,
    asksName = item.asksName,
    photos = photos.sold(nowMs),
    noPhoto = photos.noPhoto.takeIf { item.asksPhoto == Asks.Required },
    addOns = (1..quantity.toInt()).flatMap(::soldWith),
    queueId = item.queueId,
)

/** The reason for a missing photo is on the line when that needs one itself, and else on each add-on that does. */
private fun DraftLine.soldWith(piece: Int): List<Entry.SaleMade.AddOn> {
    val reason = photos.noPhoto.takeIf { item.asksPhoto != Asks.Required && photos[piece].taken.isEmpty() }
    return addOns.ofPiece(piece).map { (addOn, quantity) ->
        Entry.SaleMade.AddOn(
            piece = piece,
            item = Ref(addOn.id, addOn.name),
            kind = addOn.kind,
            quantity = quantity,
            priceMinor = addOn.priceMinor,
            tracked = addOn.tracked,
            asksPhoto = addOn.asksPhoto,
            asksName = addOn.asksName,
            noPhoto = reason.takeIf { addOn.asksPhoto == Asks.Required },
            queueId = addOn.queueId,
        )
    }
}

private fun DraftPart.sold(nowMs: Long) = item?.let {
    Entry.SaleMade.Part(
        item = Ref(it.id, it.name),
        kind = it.kind,
        quantity = quantity,
        choice = choice,
        priceMinor = it.priceMinor,
        tracked = it.tracked,
        asksPhoto = it.asksPhoto,
        asksName = it.asksName,
        photos = photos.sold(nowMs),
        noPhoto = photos.noPhoto,
        queueId = it.queueId,
    )
}
