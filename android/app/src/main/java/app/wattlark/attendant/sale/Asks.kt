package app.wattlark.attendant.sale

import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.NoPhoto
import app.wattlark.attendant.photos.DraftPhotos
import app.wattlark.attendant.photos.NumberedPhotos

// What a sale still lacks of what its items ask for (021 FR-007, FR-011). The server decides the same,
// and both are tested over tests/fixtures/sale_asks.json.

/** What an item asks for itself, or what an add-on asks of the single item that it was taken with. */
data class Asked(val photo: Asks, val name: Asks = Asks.No, val noPhoto: NoPhoto? = null)

/** What is asked for one single item, which has so many [photos]. */
data class AskedOne(val photo: Asks, val name: Asks, val photos: Int, val noPhoto: NoPhoto?) {
    /** Also when a reason is given: the camera may work now. */
    val waitsForPhoto: Boolean get() = photo == Asks.Required && photos == 0
    val lacksPhoto: Boolean get() = waitsForPhoto && noPhoto == null
}

/** The strictest of [item] and its [addOns] decides (024 research R4). */
fun askedOf(item: Asked, addOns: List<Asked>, photos: Int): AskedOne {
    val all = addOns + item
    return AskedOne(all.maxOf { it.photo }, all.maxOf { it.name }, photos, reasonOf(item, addOns))
}

/** It is with the item when that requires the photo itself, and else with each add-on that does. */
private fun reasonOf(item: Asked, addOns: List<Asked>): NoPhoto? {
    val requiring = addOns.filter { it.photo == Asks.Required }
    if (item.photo == Asks.Required || requiring.isEmpty()) return item.noPhoto
    return requiring.first().noPhoto.takeIf { requiring.all { it.noPhoto != null } }
}

/** An item of a sale that asks for itself, a line or a part of a package, by its single items. */
data class Asking(val ones: List<AskedOne>) {
    val name: Asks get() = ones.maxOfOrNull { it.name } ?: Asks.No
}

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
    get() = ones.indexOfFirst { it.lacksPhoto }.takeIf { it >= 0 }?.inc()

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
    val label: String get() = labelOf(item.name, number, inPackage)

    /** The line has one reason for all of it. */
    val asked: AskedOne get() = askedOf(item.asked, addOns.map { it.item.asked }, photos.taken.size)
    val asksPhoto: Asks get() = asked.photo
    val waitsForPhoto: Boolean get() = asked.waitsForPhoto
    val lacksPhoto: Boolean get() = asked.lacksPhoto

    private val CatalogueItem.asked get() = Asked(asksPhoto, asksName, noPhoto)
}

internal fun labelOf(name: String, number: Int?, inPackage: String?): String =
    listOfNotNull(listOfNotNull(name, number).joinToString(" "), inPackage).joinToString()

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
    val asking get() = Asking(all.map { it.asked })
}

/** What the line itself asks for with its add-ons; of a package these are the packages, and its parts ask for themselves. */
private val DraftLine.itself: AskingItem get() = AskingItem(id, part = null, item, quantity.toInt(), photos, inPackage = null, addOns)

val DraftLine.askingItems: List<AskingItem>
    get() = parts.mapIndexedNotNull { at, part -> part.item?.let { AskingItem(id, at, it, part.countIn(quantity), part.photos, item.name) } } + itself

val DraftLine.singleItems: List<SingleItem> get() = askingItems.flatMap { it.singleItems }

/** Each single item of the line in a row of its own, when it asks for a photo or offers add-ons (024 FR-013). */
val DraftLine.rows: List<SingleItem> get() = if (addOns.isEmpty) itself.singleItems else itself.all

internal fun DraftLine.asksPhotoOf(piece: Int): Asks = maxOf(item.asksPhoto, addOns.ofPiece(piece).asksPhoto)

/** These parts, whose items ask for what they asked for in the parts [before]. */
internal fun List<DraftPart>.askingAs(before: List<DraftPart>): List<DraftPart> {
    val known = before.flatMap { it.options }.associateBy { it.id }
    return map { part -> part.copy(options = part.options.map { it.askingAs(known[it.id] ?: it) }) }
}

internal fun CatalogueItem.askingAs(before: CatalogueItem) =
    copy(asksPhoto = before.asksPhoto, asksName = before.asksName, tracked = before.tracked, queueId = before.queueId)
