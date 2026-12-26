package app.wattlark.attendant

import android.Manifest
import android.graphics.Bitmap
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.isEnabled
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import app.wattlark.attendant.ui.camera.BackCamera
import app.wattlark.attendant.ui.pay.ReceiptCamera
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

/** The tablet's own camera (015 T095). It is allowed only while a test runs: others see how it is asked for. */
@RunWith(AndroidJUnit4::class)
class ReceiptCameraTest : ScreenTest() {
    private val device = InstrumentationRegistry.getInstrumentation().uiAutomation

    @Before
    fun allow() = device.adoptShellPermissionIdentity(Manifest.permission.CAMERA)

    @After
    fun forbid() = device.dropShellPermissionIdentity()

    @Test
    fun f015_the_camera_takes_one_upright_photo() {
        val taken = mutableListOf<Bitmap>()
        var refused = 0
        show { ReceiptCamera(onTaken = { taken += it }, onRefused = { refused++ }, onBack = {}) }
        see("Photograph the receipt on the customer's phone").assertIsDisplayed()

        tap(hasContentDescription("Take photo") and isEnabled())

        compose.waitUntil(WAIT_MS) { taken.isNotEmpty() || refused > 0 }
        assertEquals(0, refused)
        val photo = taken.single()
        assertTrue("${photo.width} x ${photo.height}", photo.height > photo.width)
        assertTrue("${photo.width} x ${photo.height}", photo.width * photo.height in 300_000..8_000_000)
    }

    @Test
    fun f021_as2_4_the_camera_takes_one_photo_after_the_other() {
        val taken = mutableListOf<Bitmap>()
        var refused = 0
        show { BackCamera(enabled = true, onTaking = {}, onTaken = { taken += it }, onRefused = { refused++ }) }

        repeat(2) { before ->
            tap(hasContentDescription("Take photo") and isEnabled())
            compose.waitUntil(WAIT_MS) { taken.size > before || refused > 0 }
        }

        assertEquals(0, refused)
        assertEquals(2, taken.size)
    }

    @Test
    fun f015_back_leaves_the_camera_without_a_photo() {
        var back = 0
        show { ReceiptCamera(onTaken = { error("no photo was asked for") }, onRefused = {}, onBack = { back++ }) }
        tap(hasContentDescription("Back to the payment"))
        assertEquals(1, back)
    }
}
