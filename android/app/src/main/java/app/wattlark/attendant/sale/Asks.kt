package app.wattlark.attendant.sale

import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.NoPhoto
import app.wattlark.attendant.photos.DraftPhotos
import app.wattlark.attendant.photos.NumberedPhotos

// What a sale still lacks of what its items ask for (021 FR-007, FR-011). The server decides the same,
// and both are tested over tests/fixtures/sale_asks.json.

/** An item of a sale that asks for itself, a line or a part of a package; [photos] counts those of each single item. */
data class Asking(val photo: Asks, val name: Asks, val photos: List<Int> = emptyList(), val noPhoto: NoPhoto? = null)

sealed interface Lack {
    /** The photo of the single item [piece], from 1, of the item at this place. */
    data class Photo(val at: Int, val piece: Int) : Lack

    /** The one name of the sale. */
    data object Name : Lack
}

/** The strictest of them. */
val List<Asking>.asksName: Asks get() = maxOfOrNull { it.name } ?: Asks.No

/** The first photo that is missing of each item, then the name. */
fun List<Asking>.lacking(name: String?): List<Lack> {
    val photos = mapIndexedNotNull { at, asking -> asking.pieceWithoutPhoto?.let { Lack.Photo(at, it) } }
    return if (asksName == Asks.Required && name.isNullOrBlank()) photos + Lack.Name else photos
}

private val Asking.pieceWithoutPhoto: Int?
    get() = if (photo == Asks.Required && noPhoto == null) photos.indexOf(0).takeIf { it >= 0 }?.inc() else null

/** Where a photo belongs in the sale on screen: to the single item [piece] of a line, or of the part of a package at this place among its parts. */
data class PhotoPlace(val lineId: Int, val part: Int? = null, val piece: Int = 1)

/** One helmet, one pair of shoes: what has photos of its own in the sale on screen (021 FR-005). */
data class SingleItem(
    val place: PhotoPlace,
    val item: CatalogueItem,
    val photos: DraftPhotos,
    val noPhoto: NoPhoto?,
    /** Null for the only one. */
    val number: Int?,
    private val inPackage: String?,
    /** What was taken with it. */
    val addOns: List<TakenAddOn> = emptyList(),
) {
    /** "Helmet cleaning 2, Rider set". */
    val label: String get() = listOfNotNull(listOfNotNull(item.name, number).joinToString(" "), inPackage).joinToString()

    /** The strictest of the item and its add-ons (024 FR-017). */
    val asksPhoto: Asks get() = maxOf(item.asksPhoto, addOns.asksPhoto)

    /** Also when a reason is given: the camera may work now. */
    val waitsForPhoto: Boolean get() = asksPhoto == Asks.Required && photos.taken.isEmpty()
    val lacksPhoto: Boolean get() = waitsForPhoto && noPhoto == null
}

/** An item of the sale on screen that asks for itself, [count] times. */
data class AskingItem(
    val lineId: Int,
    val part: Int?,
    val item: CatalogueItem,
    val count: Int,
    val photos: NumberedPhotos,
    val inPackage: String?,
    val addOns: LineAddOns = LineAddOns(),
) {
    /** Also those that no photo is asked of. */
    val all: List<SingleItem>
        get() = (1..count).map { piece ->
            SingleItem(PhotoPlace(lineId, part, piece), item, photos[piece], photos.noPhoto, piece.takeIf { count > 1 }, inPackage, addOns.ofPiece(piece))
        }
    val singleItems: List<SingleItem> get() = all.filter { it.asksPhoto != Asks.No }

    /** The single items that a missing photo is looked for in: with add-ons, one can need it and another not. */
    val strictest: List<SingleItem> get() = singleItems.filter { it.asksPhoto == photo }
    val asking get() = Asking(photo, name, strictest.map { it.photos.taken.size }, photos.noPhoto)
    private val photo: Asks get() = singleItems.maxOfOrNull { it.asksPhoto } ?: Asks.No
    private val name: Asks get() = (addOns.taken.map { it.item.asksName } + item.asksName).max()
}

/** What the line itself asks for with its add-ons; of a package these are the packages, and its parts ask for themselves. */
private val DraftLine.itself: AskingItem get() = AskingItem(id, part = null, item, quantity.toInt(), photos, inPackage = null, addOns)

val DraftLine.askingItems: List<AskingItem>
    get() = parts.mapIndexedNotNull { at, part -> part.item?.let { AskingItem(id, at, it, part.countIn(quantity), part.photos, item.name) } } + itself

val DraftLine.singleItems: List<SingleItem> get() = askingItems.flatMap { it.singleItems }

/** Each single item of the line in a row of its own, when it asks for a photo or offers add-ons (024 FR-013). */
val DraftLine.rows: List<SingleItem> get() = if (addOns.offered.isEmpty()) itself.singleItems else itself.all

internal fun DraftLine.asksPhotoOf(piece: Int): Asks = maxOf(item.asksPhoto, addOns.ofPiece(piece).asksPhoto)

/** These parts, whose items ask for what they asked for in the parts [before]. */
internal fun List<DraftPart>.askingAs(before: List<DraftPart>): List<DraftPart> {
    val known = before.flatMap { it.options }.associateBy { it.id }
    return map { part -> part.copy(options = part.options.map { it.askingAs(known[it.id] ?: it) }) }
}

internal fun CatalogueItem.askingAs(before: CatalogueItem) =
    copy(asksPhoto = before.asksPhoto, asksName = before.asksName, tracked = before.tracked)
