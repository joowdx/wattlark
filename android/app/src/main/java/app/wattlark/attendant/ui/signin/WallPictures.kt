package app.wattlark.attendant.ui.signin

import android.content.res.AssetManager
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.ui.theme.DrawingPiece
import app.wattlark.attendant.ui.theme.ItemPicture
import app.wattlark.attendant.ui.theme.PictureColors
import app.wattlark.attendant.ui.theme.PictureSet
import app.wattlark.attendant.ui.theme.color
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

/** A picture that never moves. */
class StillPicture(val pieces: List<DrawingPiece>, val colors: PictureColors)

/** One of the website's Setup pages. */
@Serializable
private class PagePicture(val light: String, val deep: String, val pieces: List<DrawingPiece>)

/** A Setup page's picture, or a product's. */
@Serializable
private class Tile(val page: String? = null, val icon: String? = null, val colour: Int? = null)

/** The pictures of the sign-in wall in their order, from the files that the website's wall is made of. */
fun wallPictures(tiles: String, pages: String, items: PictureSet): List<StillPicture> {
    val setup = Json.decodeFromString<Map<String, PagePicture>>(pages)
    return Json.decodeFromString<List<Tile>>(tiles).map { tile ->
        if (tile.page != null) {
            val page = setup.getValue(tile.page)
            StillPicture(page.pieces, PictureColors(color(page.light), color(page.deep)))
        } else {
            val item = ItemPicture(ItemKind.Product, tile.icon, tile.colour)
            StillPicture(items.drawings.getValue(checkNotNull(tile.icon)), items.colors(item))
        }
    }
}

internal fun wallPictures(assets: AssetManager, items: PictureSet): List<StillPicture> {
    fun text(name: String) = assets.open(name).bufferedReader().use { it.readText() }
    return wallPictures(text("wall.json"), text("setup.json"), items)
}
