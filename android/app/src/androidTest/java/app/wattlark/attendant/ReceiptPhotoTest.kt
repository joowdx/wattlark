package app.wattlark.attendant

import android.graphics.Bitmap
import android.graphics.Color
import androidx.compose.ui.test.hasContentDescription
import androidx.test.ext.junit.runners.AndroidJUnit4
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.PaymentReference
import app.wattlark.attendant.api.PhotoNote
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.ReferenceSource
import app.wattlark.attendant.photos.ReceiptPhoto
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.Which
import java.io.ByteArrayOutputStream
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith

/** The photos of receipts on the counter's screens (015 US8). */
@RunWith(AndroidJUnit4::class)
class ReceiptPhotoTest : ScreenTest() {
    @Test
    fun f015_as8_9_the_attendant_sees_a_sales_reference_and_photo_in_the_open_shift() {
        shop.answer("GET shifts/current", PHOTOGRAPHED)
        shop.answerPicture("GET sales/sale3/receipt-photo", receiptPicture())
        showHome()
        openTab("Shift")
        see("GCash · G1")
        assertEquals("the photo alone gives a menu too", 3, compose.onAllNodes(spoken("More for the sale")).fetchSemanticsNodes().size)

        tap(spoken("More for the sale"))
        tap(button("Photo"))

        see(hasContentDescription("Photo of the receipt"))
    }

    @Test
    fun f015_as8_9_offline_only_a_photo_on_this_tablet_is_shown() {
        shop.answer("GET shifts/current", PHOTOGRAPHED)
        showHome()
        openTab("Shift")
        see("GCash · G1")
        shop.cutOff()
        sellWithPhoto()

        see("1 photo not sent yet")
        tap(spoken("More for the sale"))
        tap(button("Photo"))
        see(hasContentDescription("Photo of the receipt"))
        goBackFrom(hasContentDescription("Photo of the receipt"))
    }

    @Test
    fun f015_as8_9_a_photo_that_only_the_server_has_is_not_available_offline() {
        shop.answer("GET shifts/current", PHOTOGRAPHED)
        showHome()
        openTab("Shift")
        see("GCash · G1")
        shop.cutOff()

        tap(spoken("More for the sale"))
        tap(button("Photo"))

        see("Not available while offline.")
    }

    private fun sellWithPhoto() = runBlocking {
        val photo = ReceiptPhoto(receiptPicture())
        val paid = Paid.By(Ref("gcash", "GCash"), "gcash-1", PaymentReference("7012345678901", ReferenceSource.Read), PhotoNote(photo.sha256))
        val soap = Entry.SaleMade.Line(Ref("soap", "Detergent"), ItemKind.Product, machine = null, quantity = 1, priceMinor = 1_500)
        shop.container.record(Entry.SaleMade(Which(id = "shift1"), paid, listOf(soap)), photo)
    }

    private companion object {
        val PHOTOGRAPHED = TestShop.SHIFT
            .replace(""""reference":"G1"""", """"reference":"G1","photo":"here"""")
            .replace(""""state":"void_pending"""", """"state":"void_pending","photo":"here"""")
    }
}

/** A picture as tall as a phone's screen, with nothing real on it. */
fun receiptPicture(): ByteArray = ByteArrayOutputStream().also { out ->
    Bitmap.createBitmap(900, 1600, Bitmap.Config.ARGB_8888).apply { eraseColor(Color.LTGRAY) }.compress(Bitmap.CompressFormat.JPEG, 80, out)
}.toByteArray()
