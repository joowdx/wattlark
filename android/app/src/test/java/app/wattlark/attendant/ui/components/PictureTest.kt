package app.wattlark.attendant.ui.components

import androidx.compose.ui.graphics.vector.PathNode
import androidx.compose.ui.graphics.vector.PathParser
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.ui.theme.ItemPicture
import app.wattlark.attendant.ui.theme.PictureColors
import app.wattlark.attendant.ui.theme.PriceListPictures
import app.wattlark.attendant.ui.theme.websitePictures
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PictureTest {
    private val set = websitePictures
    private val kinds = listOf(ItemKind.Service, ItemKind.Product, ItemKind.Package)

    @Test
    fun f016_as5_1_every_icon_is_drawn_in_each_of_the_colours() {
        assertEquals(27, set.drawings.size)
        assertEquals(13, set.colours.size)
        for ((icon, pieces) in set.drawings) {
            pieces.forEach { assertTrue("$icon: ${it.d}", PathParser().parsePathString(it.d).toNodes().first() is PathNode.MoveTo) }
            pieces.forEach { assertTrue("$icon: a fill or a stroke with a width", (it.fill != null) != (it.stroke != null && it.width > 0)) }
            for (colour in set.colours.indices) for (kind in kinds) {
                assertEquals(pieces, set.drawing(ItemPicture(kind, icon, colour)))
                assertEquals(set.colours[colour], set.colors(ItemPicture(kind, icon, colour)))
            }
        }
    }

    @Test
    fun f016_as5_1_a_sale_line_has_the_picture_of_its_item_in_the_price_list() {
        val shoes = CatalogueItem("shoes", "Shoe cleaning", ItemKind.Service, 25_000, icon = "shoe", colour = 1)
        val pictures = PriceListPictures(Catalogue(listOf(shoes), emptyList()))

        assertEquals(ItemPicture(ItemKind.Service, "shoe", 1), pictures.of("shoes", ItemKind.Service))
        assertEquals(ItemPicture(ItemKind.Product), pictures.of("no longer sold", ItemKind.Product))
    }

    @Test
    fun f016_as5_4_an_unknown_or_missing_icon_is_the_plain_one_in_the_chosen_colour() {
        for ((kind, plain) in mapOf(ItemKind.Service to "stars", ItemKind.Product to "sachet", ItemKind.Package to "package")) for (icon in listOf("from-a-newer-server", null)) {
            assertEquals(set.drawings[plain], set.drawing(ItemPicture(kind, icon, colour = 4)))
            assertEquals(set.colours[4], set.colors(ItemPicture(kind, icon, colour = 4)))
        }
    }

    @Test
    fun f016_as5_4_an_unknown_or_missing_colour_is_the_plain_one_of_the_kind() {
        for ((kind, plain) in mapOf(ItemKind.Service to 12, ItemKind.Product to 0, ItemKind.Package to 7)) for (colour in listOf(13, -1, null)) {
            assertEquals(set.colours[plain], set.colors(ItemPicture(kind, "shoe", colour)))
        }
    }

    @Test
    fun as8_1_machines_keep_their_own_drawing_and_colour() {
        assertEquals(PictureColors.Washer, set.colors(ItemPicture(ItemKind.Washer)))
        assertEquals(PictureColors.Dryer, set.colors(ItemPicture(ItemKind.Dryer)))
        assertNull(set.drawing(ItemPicture(ItemKind.Washer)))
        assertNull(set.drawing(ItemPicture(ItemKind.Dryer)))
    }

    @Test
    fun as8_7_a_running_picture_does_not_move_when_motion_is_not_allowed() {
        assertTrue(pictureMoves(running = true, motionAllowed = true))
        assertFalse(pictureMoves(running = true, motionAllowed = false))
        assertFalse(pictureMoves(running = false, motionAllowed = true))
    }
}
