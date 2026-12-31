package app.wattlark.attendant

import android.Manifest
import android.content.Context
import android.content.ContextWrapper
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Color
import android.provider.MediaStore
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.test.core.app.ApplicationProvider
import androidx.test.ext.junit.runners.AndroidJUnit4
import app.wattlark.attendant.photos.PhotoFiles
import app.wattlark.attendant.ui.camera.PhotoFinder
import app.wattlark.attendant.ui.home.HomeScreen
import java.util.Random
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

/** The photos of what is sold, from the tap on the item to the record (021 US2). */
@RunWith(AndroidJUnit4::class)
class ServicePhotoTest : ScreenTest() {
    @Before
    fun asksForPhotos() {
        shop.answer("GET catalogue", CATALOGUE)
        shop.answer("POST records/sale", TestShop.SALE)
        shop.answer("POST service-photos", "{}", 201)
    }

    @Test
    fun f021_as2_1_a_sale_with_two_photos_from_the_tap_to_the_record() {
        shop.keepContact()
        sell("Shoe cleaning")
        see(hasText("Shoe cleaning")).assertIsDisplayed()
        see(button("The camera does not work"))

        tap(button(TAKE))
        see(photo(1, of = 1))
        gone(button("The camera does not work"))
        tap(button(TAKE))
        see(photo(2, of = 2))
        tap(button("Done"))
        tap(button("Pay"))
        see(photo(1, of = 2))
        see(photo(2, of = 2))
        assertEquals("nothing is kept before Confirm", emptyList<String>(), kept.keys)
        tap(button("Confirm ₱\u00A0250.00"))

        sent("POST service-photos", times = 2)
        val photos = soldLine()["photos"]!!.jsonArray.map { it.jsonObject }
        assertEquals(2, photos.map { it["sha256"]!!.jsonPrimitive.content }.toSet().size)
        assertEquals(listOf(1, 1), pieces())
        assertTrue(photos.all { it["before_ms"]!!.jsonPrimitive.content.toLong() in 0..86_400_000 })
        assertNull(soldLine()["no_photo"])
        compose.waitUntil(WAIT_MS) { kept.keys.isEmpty() }
    }

    @Test
    fun f021_as2_1_back_keeps_the_line_and_confirm_leads_to_what_it_needs() {
        sell("Shoe cleaning")
        tap(hasContentDescription("Back to the sale"))
        tap(button("Pay"))
        see(NEEDED).assert(IS_BUTTON).assert(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Needs a photo"))

        tap(button("Confirm ₱\u00A0250.00"))
        see(hasText("Shoe cleaning needs a photo")).assertIsDisplayed()
        assertEquals(0, shop.count("POST records/sale"))

        tap(NEEDED)
        tap(button(TAKE))
        tap(button("Done"))
        see(photo(1, of = 1)).assert(IS_BUTTON)
        tap(button("Confirm ₱\u00A0250.00"))
        sent("POST records/sale")
    }

    @Test
    fun f021_as2_2_one_tap_skips_an_optional_photo() {
        sell("Curtains")
        tap(button("Skip"))
        tap(button("Pay"))
        see(hasContentDescription("Take a photo of Curtains")).assert(IS_BUTTON)
        tap(button("Confirm ₱\u00A090.00"))

        sent("POST records/sale")
        assertNull(soldLine()["photos"])
        assertNull(soldLine()["no_photo"])
    }

    @Test
    fun f021_as2_4_a_photo_is_looked_at_taken_again_and_removed() {
        sell("Shoe cleaning")
        repeat(2) { tap(button(TAKE)) }
        see(photo(2, of = 2))
        tap(button("Done"))
        tap(button("Pay"))
        see(hasContentDescription("Take one more photo of Shoe cleaning")).assert(IS_BUTTON)

        tap(photo(2, of = 2))
        tap(button("Take again"))
        tap(button(TAKE))
        tap(button("Done"))
        see(photo(2, of = 2))
        tap(photo(1, of = 2))
        tap(button("Remove"))

        see(photo(1, of = 1))
        gone(button("Take again"))
    }

    @Test
    fun f021_as2_5_three_items_by_one_tap_and_two_more_have_their_own_photos() {
        shop.keepContact()
        sell("Shoe cleaning")
        photograph(item = "Shoe cleaning")
        tap(button("Pay"))
        tap(MORE_SHOES)
        see(hasText("Shoe cleaning 2")).assertIsDisplayed()
        photograph(times = 2, item = "Shoe cleaning 2")
        tap(MORE_SHOES)
        tap(hasContentDescription("Back to the sale"))

        tap(button("Confirm ₱\u00A0750.00"))
        see(hasText("Shoe cleaning 3 needs a photo")).assertIsDisplayed()
        tap(hasContentDescription("Take a photo of Shoe cleaning 3"))
        photograph(item = "Shoe cleaning 3")
        see(photo(1, of = 1, "Shoe cleaning 1"))
        see(photo(2, of = 2, "Shoe cleaning 2"))
        tap(button("Confirm ₱\u00A0750.00"))

        // The camera of the tests takes two pictures in turn, and a picture that is on two items is sent once.
        sent("POST service-photos", times = 2)
        assertEquals(3, soldLine()["quantity"]!!.jsonPrimitive.int)
        assertEquals(listOf(1, 2, 2, 3), pieces())
    }

    @Test
    fun f021_as2_10_a_removed_item_comes_back_with_its_photos() {
        sell("Shoe cleaning")
        photograph(item = "Shoe cleaning")
        tap(button("Pay"))
        gone(spoken("Remove Shoe cleaning"))
        tap(MORE_SHOES)
        photograph(times = 2, item = "Shoe cleaning 2")
        tap(MORE_SHOES)
        photograph(times = 3, item = "Shoe cleaning 3")

        tap(hasContentDescription("Remove Shoe cleaning 2"))
        see("Shoe cleaning 2 removed")
        see(photo(1, of = 3, "Shoe cleaning 2"))
        gone(photo(1, of = 3, "Shoe cleaning 3"))
        tap(button("Undo"))
        see(photo(2, of = 2, "Shoe cleaning 2"))
        see(photo(1, of = 3, "Shoe cleaning 3"))

        tap(hasContentDescription("One less Shoe cleaning"))
        see("Shoe cleaning 3 removed")
        gone(photo(1, of = 3, "Shoe cleaning 3"))
        see(photo(2, of = 2, "Shoe cleaning 2"))
    }

    @Test
    fun f021_as2_11_the_items_of_two_packages_are_photographed_one_after_the_other() {
        sell("Rider set")
        see(hasText("Helmet cleaning 1, Rider set")).assertIsDisplayed()
        photograph(item = "Helmet cleaning 1, Rider set", then = "Next")
        photograph(item = "Helmet cleaning 2, Rider set")
        tap(button("Pay"))
        see("× 2")
        gone(spoken("Remove Helmet cleaning"))

        tap(hasContentDescription("One more Rider set"))
        photograph(item = "Helmet cleaning 3, Rider set", then = "Next")
        tap(hasContentDescription("Back to the sale"))
        see("× 4")
        tap(button("Confirm ₱\u00A0560.00"))
        see(hasText("Helmet cleaning 4, Rider set needs a photo")).assertIsDisplayed()
        tap(hasContentDescription("Take a photo of Helmet cleaning 4, Rider set"))
        photograph(item = "Helmet cleaning 4, Rider set")
        tap(button("Confirm ₱\u00A0560.00"))

        sent("POST records/sale")
        val part = soldLine()["parts"]!!.jsonArray.single().jsonObject
        assertEquals(listOf(1, 2, 3, 4), part["photos"]!!.jsonArray.map { it.jsonObject["piece"]!!.jsonPrimitive.int })
    }

    @Test
    fun f021_as2_12_what_does_not_fit_is_counted_and_seen_in_the_large_view() {
        showAt(DpSize(400.dp, 800.dp)) { HomeScreen(shop.container, finder = inPlaceOfCamera()) }
        find(spoken("Shoe cleaning"))
        tap(spoken("Shoe cleaning"))
        photograph(item = "Shoe cleaning")
        tap(button("Pay"))
        tap(MORE_SHOES)
        photograph(times = 5, item = "Shoe cleaning 2")

        see(hasText("+2"))
        see(photo(3, of = 5, "Shoe cleaning 2"))
        gone(photo(4, of = 5, "Shoe cleaning 2"))
        gone(hasContentDescription("Take one more photo of Shoe cleaning 2"))
        tap(photo(3, of = 5, "Shoe cleaning 2"))
        see(hasText("Shoe cleaning 2")).assertIsDisplayed()
        see(hasText("Photo 3 of 5")).assertIsDisplayed()
        tap(photo(5, of = 5, "Shoe cleaning 2"))
        see(hasText("Photo 5 of 5")).assertIsDisplayed()
        gone(photo(1, of = 1, "Shoe cleaning 1"))

        tap(button("Remove"))
        see(photo(1, of = 4, "Shoe cleaning 2"))
    }

    @Test
    fun f021_as2_8_a_refused_camera_says_why_and_the_sale_is_recorded_without_a_photo() {
        sell("Shoe cleaning") { _, _, _, onRefused -> LaunchedEffect(Unit) { onRefused() } }
        see("This app may not use the camera. Allow it in the settings of the device.")
        gone(button(TAKE))

        tap(button("The camera does not work"))
        see("Record without a photo?")
        see("The owner sees this.")
        tap(sheetButton("Without a photo"))
        tap(button("Pay"))
        see("Without a photo")
        tap(button("Confirm ₱\u00A0250.00"))

        sent("POST records/sale")
        assertEquals("camera", soldLine()["no_photo"]!!.jsonPrimitive.content)
        assertNull(soldLine()["photos"])
    }

    @Test
    fun f021_as2_8_the_camera_opens_once_it_is_allowed_in_the_settings() {
        val device = AskedDevice(ApplicationProvider.getApplicationContext())
        val owner = Owner()
        show {
            CompositionLocalProvider(LocalContext provides device, LocalLifecycleOwner provides owner) {
                HomeScreen(shop.container) { _, _, _, onRefused ->
                    if (device.allows) Text(TAKE) else LaunchedEffect(Unit) { onRefused() }
                }
            }
        }
        find(spoken("Shoe cleaning"))
        tap(spoken("Shoe cleaning"))
        see("This app may not use the camera. Allow it in the settings of the device.")

        owner.moveTo(Lifecycle.State.STARTED)
        device.allows = true
        owner.moveTo(Lifecycle.State.RESUMED)

        see(TAKE)
        gone(hasText("This app may not use the camera.", substring = true))
    }

    @Test
    fun f021_as2_4_nothing_goes_on_while_the_camera_takes_the_picture() {
        sell("Curtains") { _, onTaking, onTaken, _ ->
            Text("Press", modifier = Modifier.clickable { onTaking(true) })
            Text("Arrive", modifier = Modifier.padding(top = 80.dp).clickable {
                onTaken(plain(0))
                onTaking(false)
            })
        }
        see(button("Skip")).assertIsEnabled()
        tap(button("Press"))
        see(button("Skip")).assertIsNotEnabled()
        tap(hasContentDescription("Back to the sale"))

        tap(button("Arrive"))
        see(hasContentDescription("Photo 1 of 1, Curtains"))
        see(button("Done")).assertIsEnabled()
    }

    @Test
    fun f021_as2_9_only_a_small_copy_is_kept_and_it_says_nothing_of_the_place() {
        val before = picturesInGallery()
        shop.drop("POST service-photos")
        sell("Shoe cleaning", inPlaceOfCamera { noise() })
        tap(button(TAKE))
        tap(button("Done"))
        tap(button("Pay"))
        tap(button("Confirm ₱\u00A0250.00"))
        compose.waitUntil(WAIT_MS) { kept.keys.isNotEmpty() }

        val jpeg = checkNotNull(kept.read(kept.keys.single()))
        assertTrue("${jpeg.size} bytes", jpeg.size <= 300 * 1024)
        val picture = BitmapFactory.decodeByteArray(jpeg, 0, jpeg.size)
        assertTrue("${picture.width} x ${picture.height}", maxOf(picture.width, picture.height) <= 1600)
        val text = jpeg.toString(Charsets.ISO_8859_1)
        assertTrue(listOf("Exif", "ns.adobe.com").none { it in text })
        assertEquals(before, picturesInGallery())
    }

    private val kept get() = PhotoFiles(shop.servicePhotos, PlainCipher)

    private fun sell(item: String, finder: PhotoFinder = inPlaceOfCamera()) {
        show { HomeScreen(shop.container, finder = finder) }
        find(spoken(item))
        tap(spoken(item))
    }

    private fun photo(at: Int, of: Int, item: String = "Shoe cleaning") = hasContentDescription("Photo $at of $of, $item")

    /** With so many photos for the item that the camera is open for. */
    private fun photograph(times: Int = 1, item: String, then: String = "Done") {
        repeat(times) {
            tap(button(TAKE))
            see(photo(it + 1, of = it + 1, item))
        }
        tap(button(then))
    }

    /** The number of the single item of each photo that was sent. */
    private fun pieces() = soldLine()["photos"]!!.jsonArray.map { it.jsonObject["piece"]!!.jsonPrimitive.int }

    private fun soldLine(): JsonObject = shop.sent("POST records/sale")["lines"]!!.jsonArray.single().jsonObject

    private fun picturesInGallery() = ApplicationProvider.getApplicationContext<Context>().contentResolver
        .query(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, null, null, null, null)!!.use { it.count }

    private fun noise(): Bitmap {
        val random = Random(1)
        return Bitmap.createBitmap(IntArray(2400 * 1800) { random.nextInt() or (0xFF shl 24) }, 2400, 1800, Bitmap.Config.ARGB_8888)
    }

    /** A device whose owner has not allowed the camera yet. */
    private class AskedDevice(base: Context) : ContextWrapper(base) {
        var allows by mutableStateOf(false)

        override fun checkPermission(permission: String, pid: Int, uid: Int) = when {
            permission != Manifest.permission.CAMERA -> super.checkPermission(permission, pid, uid)
            allows -> PackageManager.PERMISSION_GRANTED
            else -> PackageManager.PERMISSION_DENIED
        }
    }

    private inner class Owner : LifecycleOwner {
        override val lifecycle = LifecycleRegistry.createUnsafe(this).apply { currentState = Lifecycle.State.RESUMED }

        fun moveTo(state: Lifecycle.State) = compose.runOnIdle { lifecycle.currentState = state }
    }

    companion object {
        const val TAKE = "Take one"
        private val NEEDED = hasContentDescription("Take a photo of Shoe cleaning")
        private val MORE_SHOES = hasContentDescription("One more Shoe cleaning")
        private val IS_BUTTON = SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button)

        val CATALOGUE = TestShop.CATALOGUE.replace(
            """"kind":"service","price_minor":25000}""",
            """"kind":"service","price_minor":25000,"asks_photo":"required"},
            {"id":"curtain","name":"Curtains","kind":"service","price_minor":9000,"asks_photo":"optional"},
            {"id":"helmet","name":"Helmet cleaning","kind":"service","price_minor":15000,"asks_photo":"required"},
            {"id":"riders","name":"Rider set","kind":"package","price_minor":28000,"parts":[
                {"quantity":2,"name":null,"items":["helmet"],"usual":"helmet"}]}""",
        )

        /** Gives another picture at each tap. */
        fun inPlaceOfCamera(picture: (Int) -> Bitmap = ::plain): PhotoFinder = { enabled, _, onTaken, _ ->
            val taken = remember { mutableIntStateOf(0) }
            Text(TAKE, modifier = Modifier.heightIn(min = 48.dp).clickable(enabled) { onTaken(picture(taken.intValue++)) })
        }

        private fun plain(at: Int) = Bitmap.createBitmap(900, 1200, Bitmap.Config.ARGB_8888).apply { eraseColor(Color.rgb(40 * at, 90, 200)) }
    }
}
