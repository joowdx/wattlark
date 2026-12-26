package app.wattlark.attendant.photos

import app.wattlark.attendant.api.NoPhoto
import app.wattlark.attendant.api.SoldPhoto
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The photos of the single items of a line while its sale is on screen (021 AS2-4, AS2-8, AS2-10). */
class DraftPhotosTest {
    private val left = photo("left")
    private val right = photo("right")

    @Test
    fun f021_as2_4_photos_stay_in_the_order_taken_and_one_can_be_removed() {
        val both = DraftPhotos().with(left).with(right)

        assertEquals(listOf(left, right), both.taken)
        assertEquals(listOf(right), both.without(left).taken)
    }

    @Test
    fun f021_as2_4_a_photo_taken_again_is_in_the_place_of_the_first() {
        val sharper = photo("left, sharper")

        assertEquals(listOf(sharper, right), DraftPhotos().with(left).with(right).with(sharper, inPlaceOf = left).taken)
    }

    @Test
    fun f021_as2_4_five_are_all_and_one_of_them_can_still_be_taken_again() {
        val five = (1..5).fold(DraftPhotos()) { photos, n ->
            assertFalse(photos.areAll)
            photos.with(photo("$n"))
        }
        assertTrue(five.areAll)
        assertEquals("a sixth is not taken", five, five.with(left))

        assertEquals(left, five.with(left, inPlaceOf = five.taken[2]).taken[2])
    }

    @Test
    fun f021_as2_4_the_same_picture_counts_once() {
        val same = photo("left")

        assertEquals(listOf(left), DraftPhotos().with(left).with(same).taken)
        assertEquals("not in the place of another either", listOf(left, right), DraftPhotos().with(left).with(right).with(same, inPlaceOf = right).taken)
    }

    @Test
    fun f021_as2_8_the_reason_goes_when_a_photo_is_taken_after_all() {
        val without = NumberedPhotos().withoutCamera()

        assertEquals(NoPhoto.Camera, without.noPhoto)
        assertNull("the camera works", without.with(1, left).noPhoto)
    }

    @Test
    fun f021_as2_7_the_record_says_how_long_before_the_sale_each_was_taken() {
        val photos = NumberedPhotos().with(1, photo("left", takenMs = 1_000)).with(3, photo("right", takenMs = 4_000))

        assertEquals(listOf(SoldPhoto(1, left.sha256, 4_000), SoldPhoto(3, right.sha256, 1_000)), photos.sold(nowMs = 5_000))
        assertEquals("a day at most", listOf(86_400_000L, 86_400_000L), photos.sold(nowMs = 90_000_000).map { it.beforeMs })
    }

    @Test
    fun f021_as2_4_the_same_picture_may_be_of_two_items() {
        val photos = NumberedPhotos().with(1, left).with(2, left)

        assertEquals(listOf(listOf(left), listOf(left)), photos.taken(2))
        assertEquals(listOf(emptyList(), listOf(left)), photos.without(1, left).taken(2))
    }

    @Test
    fun f021_as2_10_the_photos_stay_with_their_item_when_another_goes() {
        val three = NumberedPhotos().with(1, left).with(3, right)

        assertEquals("the gap is closed", listOf(listOf(left), listOf(right)), three.withoutItems(2..2).taken(2))
        assertEquals(listOf(emptyList(), listOf(right)), three.withoutItems(1..1).taken(2))
        assertEquals("the last ones go", listOf(listOf(left), emptyList(), emptyList()), three.ofFirst(2).taken(3))
    }

    @Test
    fun f021_as2_11_the_items_of_another_line_come_after_all_of_this_one() {
        val both = NumberedPhotos().with(1, left).followedBy(NumberedPhotos().with(1, right), after = 2)

        assertEquals(listOf(listOf(left), emptyList(), listOf(right)), both.taken(3))
    }

    @Test
    fun f021_as2_8_the_reason_is_only_for_an_item_without_a_photo() {
        val stopped = NumberedPhotos().with(1, left).withoutCamera()

        assertEquals(NoPhoto.Camera, stopped.reasonFor(items = 2))
        assertNull(stopped.reasonFor(items = 1))
    }

    private fun NumberedPhotos.taken(items: Int) = (1..items).map { this[it].taken }

    private fun photo(what: String, takenMs: Long = 0) = ServicePhoto(what.toByteArray(), takenMs)
}
