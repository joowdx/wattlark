package app.wattlark.attendant.sale

import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.ItemPhoto
import app.wattlark.attendant.api.NoPhoto
import app.wattlark.attendant.api.SaleAddOn
import app.wattlark.attendant.api.SaleLine
import app.wattlark.attendant.api.SalePart
import app.wattlark.attendant.photos.MOST_PHOTOS
import kotlinx.serialization.Serializable

/** Where a photo belongs in a recorded sale: its line, its [part] when that is a package, and which one of that; each from 1. */
@Serializable
data class SoldPlace(val line: Int, val part: Int? = null, val piece: Int = 1)

/** One helmet, one pair of shoes, that was sold, with its own photos. */
data class SoldOne(
    val name: String,
    /** Null for the only one. */
    val number: Int?,
    val photos: List<ItemPhoto>,
    val noPhoto: NoPhoto?,
    val asksPhoto: Asks = Asks.No,
    /** Null where nothing changes: under Shift, and for one that asks for no photo. */
    val place: SoldPlace? = null,
    /** Under Shift, what was taken with it at the names and prices of its sale; an order lists its own. */
    val addOns: List<SaleAddOn> = emptyList(),
) {
    /** "Helmet cleaning 2". */
    val label: String get() = listOfNotNull(name, number).joinToString(" ")

    val areAll: Boolean get() = photos.size >= MOST_PHOTOS

    /** Its photo can only be replaced. */
    val needsItsPhoto: Boolean get() = asksPhoto == Asks.Required && photos.size == 1

    /** Whether there is anything to see of it. */
    val saysAnything: Boolean get() = photos.isNotEmpty() || noPhoto != null || addOns.isNotEmpty()
}

/** Of a package these are the packages. */
val SaleLine.ones: List<SoldOne> get() = soldOnes(itemName, quantity, photos, noPhoto, addOns)

/** In all the [packages] of its line. */
fun SalePart.ones(packages: Long): List<SoldOne> = soldOnes(itemName, packages * quantity, photos, noPhoto)

private fun soldOnes(name: String, count: Long, photos: List<ItemPhoto>, noPhoto: NoPhoto?, addOns: List<SaleAddOn> = emptyList()): List<SoldOne> =
    if (photos.isEmpty() && noPhoto == null && addOns.isEmpty()) {
        emptyList()
    } else {
        (1..count.toInt()).map { piece ->
            val own = photos.filter { it.piece == piece }
            SoldOne(name, piece.takeIf { count > 1 }, own, noPhoto.takeIf { own.isEmpty() }, addOns = addOns.filter { it.piece == piece })
        }.filter { it.saysAnything }
    }
