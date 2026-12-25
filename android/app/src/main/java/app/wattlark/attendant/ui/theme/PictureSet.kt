package app.wattlark.attendant.ui.theme

import android.content.res.AssetManager
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

/** What an item or a machine is drawn as; without an icon or colour it is the plain one of its kind. */
data class ItemPicture(val kind: ItemKind, val icon: String? = null, val colour: Int? = null)

val CatalogueItem.picture: ItemPicture get() = ItemPicture(kind, icon, colour)

/** The pictures of the last price list, for sales and stock, which only have the item's id. */
class PriceListPictures(prices: Catalogue? = null) {
    private val items = prices?.items.orEmpty().associateBy { it.id }

    fun of(itemId: String, kind: ItemKind): ItemPicture = items[itemId]?.picture ?: ItemPicture(kind)
}

@Serializable
enum class Shade {
    @SerialName("light")
    Light,

    @SerialName("deep")
    Deep,

    @SerialName("white")
    White,
}

/** One SVG path of a drawing, on a 100 x 100 grid. */
@Serializable
data class DrawingPiece(
    val d: String,
    val fill: Shade? = null,
    val stroke: Shade? = null,
    val width: Float = 0f,
    val opacity: Float = 1f,
    val evenOdd: Boolean = false,
)

@Serializable
private class Shades(val light: String, val deep: String)

/** The drawings and colours of services and products, from the two files that the website draws from. */
class PictureSet(items: String, colours: String) {
    val drawings: Map<String, List<DrawingPiece>> = Json.decodeFromString(items)
    val colours: List<PictureColors> = Json.decodeFromString<List<Shades>>(colours).map { PictureColors(color(it.light), color(it.deep)) }

    /** Null for a machine, which has a drawing of its own that moves. */
    fun drawing(picture: ItemPicture): List<DrawingPiece>? = plain[picture.kind]?.let { drawings[picture.icon] ?: drawings.getValue(it.icon) }

    fun colors(picture: ItemPicture): PictureColors = when (picture.kind) {
        ItemKind.Washer -> PictureColors.Washer
        ItemKind.Dryer -> PictureColors.Dryer
        else -> picture.colour?.let(colours::getOrNull) ?: colours[plain.getValue(picture.kind).colour]
    }

    companion object {
        private class Plain(val icon: String, val colour: Int)

        private val plain = mapOf(
            ItemKind.Service to Plain("stars", 12),
            ItemKind.Product to Plain("sachet", 0),
            ItemKind.Package to Plain("package", 7),
        )

        fun read(assets: AssetManager): PictureSet {
            fun text(name: String) = assets.open(name).bufferedReader().use { it.readText() }
            return PictureSet(text("items.json"), text("colours.json"))
        }

        /** "#b45cff" */
        private fun color(hex: String) = Color(0xFF000000 or hex.removePrefix("#").toLong(16))
    }
}

val LocalPictureSet = staticCompositionLocalOf<PictureSet> { error("AttendantTheme provides the pictures") }
