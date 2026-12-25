package app.wattlark.attendant.ui.signin

import androidx.compose.ui.graphics.vector.PathNode
import androidx.compose.ui.graphics.vector.PathParser
import app.wattlark.attendant.ui.theme.readPictures
import app.wattlark.attendant.ui.theme.websitePictures
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class WallPicturesTest {
    @Test
    fun f011_as4_8_the_sign_in_wall_has_the_websites_nineteen_pictures() {
        val pictures = wallPictures(readPictures("wall.json"), readPictures("setup.json"), websitePictures)

        assertEquals(26, pictures.size)
        assertEquals("seven Setup pages and twelve products", 19, pictures.map { it.pieces }.distinct().size)
        pictures.flatMap { it.pieces }.forEach { assertTrue(it.d, PathParser().parsePathString(it.d).toNodes().first() is PathNode.MoveTo) }
    }
}
