package app.wattlark.attendant.sale

import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.NoPhoto
import app.wattlark.attendant.photos.DraftPhotos

// What a sale still lacks of what its items ask for (021 FR-007, FR-011). The server decides the same,
// and both are tested over tests/fixtures/sale_asks.json.

/** One item of a sale that asks for itself: a line, or a part of a package. */
data class Asking(val photo: Asks, val name: Asks, val photos: Int = 0, val noPhoto: NoPhoto? = null)

sealed interface Lack {
    /** The photo of the item at this place. */
    data class Photo(val at: Int) : Lack

    /** The one name of the sale. */
    data object Name : Lack
}

/** The strictest of them. */
val List<Asking>.asksName: Asks get() = maxOfOrNull { it.name } ?: Asks.No

/** The photos that are missing, then the name. */
fun List<Asking>.lacking(name: String?): List<Lack> {
    val photos = indices.filter { this[it].lacksPhoto }.map(Lack::Photo)
    return if (asksName == Asks.Required && name.isNullOrBlank()) photos + Lack.Name else photos
}

private val Asking.lacksPhoto: Boolean get() = photo == Asks.Required && photos == 0 && noPhoto == null

/** Where a photo belongs in the sale on screen: to a line, or to the part of a package at this place among its parts. */
data class PhotoPlace(val lineId: Int, val part: Int? = null)

/** An item of the sale on screen that asks for itself, with the photos it has. */
data class AskingItem(val place: PhotoPlace, val item: CatalogueItem, val photos: DraftPhotos) {
    val asking get() = Asking(item.asksPhoto, item.asksName, photos.taken.size, photos.noPhoto)
    val asksPhoto: Boolean get() = item.asksPhoto != Asks.No
    val lacksPhoto: Boolean get() = asking.lacksPhoto
}

/** A package leaves it to its parts. */
val DraftLine.askingItems: List<AskingItem>
    get() = if (item.kind == ItemKind.Package) {
        parts.mapIndexedNotNull { at, part -> part.item?.let { AskingItem(PhotoPlace(id, at), it, part.photos) } }
    } else {
        listOf(AskingItem(PhotoPlace(id), item, photos))
    }

/** These parts, whose items ask for what they asked for in the parts [before]. */
internal fun List<DraftPart>.askingAs(before: List<DraftPart>): List<DraftPart> {
    val known = before.flatMap { it.options }.associateBy { it.id }
    return map { part -> part.copy(options = part.options.map { it.askingAs(known[it.id] ?: it) }) }
}

internal fun CatalogueItem.askingAs(before: CatalogueItem) =
    copy(asksPhoto = before.asksPhoto, asksName = before.asksName, tracked = before.tracked)
