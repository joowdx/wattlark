package app.wattlark.attendant.ui.components

import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.ui.theme.PictureColors
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.util.UUID

class PictureTest {
    @Test
    fun as8_1_a_products_colour_comes_from_its_id() {
        val ids = List(60) { UUID(0, it.toLong()).toString() }
        val colours = ids.map { pictureColors(ItemKind.Product, it) }

        assertEquals(colours, ids.map { pictureColors(ItemKind.Product, it) })
        assertEquals(setOf(PictureColors.Product0, PictureColors.Product1, PictureColors.Product2), colours.toSet())
    }

    @Test
    fun as8_1_the_other_kinds_have_one_colour_each() {
        assertEquals(PictureColors.Washer, pictureColors(ItemKind.Washer, "a"))
        assertEquals(PictureColors.Dryer, pictureColors(ItemKind.Dryer, "b"))
        assertEquals(PictureColors.Service, pictureColors(ItemKind.Service, "c"))
    }

    @Test
    fun as8_7_a_running_picture_does_not_move_when_motion_is_not_allowed() {
        assertTrue(pictureMoves(running = true, motionAllowed = true))
        assertFalse(pictureMoves(running = true, motionAllowed = false))
        assertFalse(pictureMoves(running = false, motionAllowed = true))
    }
}
