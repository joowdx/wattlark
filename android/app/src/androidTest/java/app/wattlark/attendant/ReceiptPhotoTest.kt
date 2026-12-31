package app.wattlark.attendant

import android.Manifest
import android.graphics.Bitmap
import android.graphics.Color
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.activity.compose.LocalActivityResultRegistryOwner
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.isImeVisible
import androidx.compose.material3.Text
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.StateRestorationTester
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pinch
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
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
import app.wattlark.attendant.ui.components.Enlarged
import app.wattlark.attendant.ui.home.HomeScreen
import app.wattlark.attendant.ui.pay.ReceiptCamera
import app.wattlark.attendant.ui.pay.TakePhoto
import java.io.ByteArrayOutputStream
import kotlinx.coroutines.runBlocking
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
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

    @Test
    fun f015_as8_1_the_number_of_a_photo_is_compared_then_recorded_with_its_photo() {
        shop.answer("POST records/sale", TestShop.SALE)
        shop.answer("POST receipt-photos", "{}", 201)
        shop.keepContact()
        payByGCash(madeUpReceipt("Amount PHP 15.00", "Ref No. $NUMBER"))

        tap(button("Take photo"))
        see("Check the number")
        see(PHOTO)
        see("Compare it with the customer's phone.")
        see(field("Reference number")).assertTextEquals(NUMBER)
        gone(hasText("The receipt says", substring = true))
        gone(button("Record"))

        tap(button("Use this number"))
        see(button("Record")).assertIsNotEnabled()
        see(field("Reference number")).assertTextEquals(NUMBER)
        see(PHOTO)
        see(button("Take again"))
        assertEquals("nothing is recorded before the attendant confirms", 0, shop.count("POST records/sale"))

        tap(readyButton("Record ₱\u00A015.00"))
        sent("POST receipt-photos")
        val sale = shop.sent("POST records/sale")
        assertEquals("""{"number":"$NUMBER","source":"read"}""", sale["reference"].toString())
        assertEquals("1500", sale["photo"]!!.jsonObject["amount_minor"].toString())
    }

    @Test
    fun f015_as8_2_each_number_stands_with_its_words_and_one_is_picked() {
        payByGCash(madeUpReceipt("Trace No. 111222", "Ref No. $NUMBER"))
        tap(button("Take photo"))

        see(button("Use this number")).assertIsNotEnabled()
        see(hasText("Trace No.") and hasText("111222"))
        tap(hasText("Ref No.") and hasText(NUMBER) and hasClickAction())

        see(field("Reference number")).assertTextEquals(NUMBER)
        see(button("Use this number")).assertIsEnabled()
    }

    @Test
    fun f015_as8_3_without_a_number_another_photo_is_taken() {
        payByGCash(madeUpReceipt("Thank you"), madeUpReceipt("Ref No. $NUMBER"))
        tap(button("Take photo"))
        see("No number found.")

        tap(button("Take again"))

        see("Compare it with the customer's phone.")
        see(field("Reference number")).assertTextEquals(NUMBER)
    }

    @Test
    fun f015_as8_3_without_a_number_it_is_typed() {
        payByGCash(madeUpReceipt("Thank you"))
        tap(button("Take photo"))
        see("No number found.")
        see(PHOTO)
        see(button("Use this number")).assertIsNotEnabled()

        type("Reference number", NUMBER)
        tap(button("Use this number"))

        see(readyButton("Record"))
        see(PHOTO)
    }

    @Test
    fun f015_as8_5_another_amount_is_warned_of_until_the_sale_is_recorded() {
        payByGCash(madeUpReceipt("Amount PHP 104.00", "Ref No. $NUMBER"))
        tap(button("Take photo"))
        see("The receipt says ₱\u00A0104.00. The payment is ₱\u00A015.00.")

        tap(button("Use this number"))
        see("The receipt says ₱\u00A0104.00. The payment is ₱\u00A015.00.")
        see(readyButton("Record"))
    }

    @Test
    fun f015_as8_7_offline_a_photo_is_read_and_sent_after_the_sale_later() {
        payByGCash(madeUpReceipt("Ref No. $NUMBER"))
        shop.cutOff()

        tap(button("Take photo"))
        see(field("Reference number")).assertTextEquals(NUMBER)
        tap(button("Use this number"))
        tap(readyButton("Record"))
        see("Saved on this tablet")
        assertEquals(0, shop.count("POST receipt-photos"))

        shop.answer("POST records/sale", TestShop.SALE)
        shop.answer("POST receipt-photos", "{}", 201)
        shop.comeBack()
        sent("POST records/sale")
        sent("POST receipt-photos")
    }

    @Test
    fun f015_as8_11_without_the_camera_the_number_is_typed() {
        val asked = mutableListOf<Any?>()
        show {
            CompositionLocalProvider(LocalActivityResultRegistryOwner provides AskedOf(asked, answer = false)) { HomeScreen(shop.container) }
        }
        payByGCash()
        assertEquals("only the button asks", emptyList<Any?>(), asked)

        tap(button("Take photo"))
        see("Type the number instead.")
        assertEquals(listOf<Any?>(Manifest.permission.CAMERA), asked)
        type("Reference number", NUMBER)
        tap(button("Record ₱\u00A015.00"))

        sent("POST records/sale")
        assertEquals("typed", shop.sent("POST records/sale")["reference"]!!.jsonObject["source"]!!.jsonPrimitive.content)
    }

    @Test
    fun f015_a_screen_made_anew_does_not_ask_for_the_camera_again() {
        val asked = mutableListOf<Any?>()
        val registry = AskedOf(asked)
        val screen = StateRestorationTester(compose)
        screen.setContent {
            CompositionLocalProvider(LocalActivityResultRegistryOwner provides registry) { ReceiptCamera(onTaken = {}, onRefused = {}, onBack = {}) }
        }
        compose.waitForIdle()

        screen.emulateSavedInstanceStateRestore()
        compose.waitForIdle()

        assertEquals(listOf<Any?>(Manifest.permission.CAMERA), asked)
    }

    @Test
    fun f015_as8_4_the_number_can_be_corrected_on_a_short_screen() {
        showInWindow(DpSize(360.dp, 640.dp), madeUpReceipt("Ref No. $NUMBER"))
        payByGCash()
        tap(button("Take photo"))
        see("Check the number")

        keyboardStaysFor(field("Reference number"))
    }

    @Test
    fun f015_the_number_can_be_typed_on_the_shops_tablet() {
        showInWindow(SHOPS_TABLET)
        payByGCash()

        keyboardStaysFor(field("Reference number"))
        type("Reference number", NUMBER)
        see(field("Reference number")).assertTextEquals(NUMBER)
    }

    @Test
    fun f015_a_number_that_was_not_compared_is_not_kept() {
        payByGCash(madeUpReceipt("Ref No. $NUMBER"))
        tap(button("Take photo"))

        goBackFrom(hasText("Check the number"))

        see("Pay with GCash")
        see(field("Reference number")).assertTextEquals("")
        see(button("Take photo"))
        gone(PHOTO)
    }

    @Test
    fun f015_going_back_from_the_camera_keeps_the_photo_before() {
        payByGCash(madeUpReceipt("Ref No. $NUMBER"))
        tap(button("Take photo"))
        tap(button("Use this number"))

        tap(button("Take again"))
        goBackFrom(hasText(NO_MORE))

        see(field("Reference number")).assertTextEquals(NUMBER)
        see(PHOTO)
    }

    @Test
    fun f015_the_photo_is_enlarged_with_two_fingers() {
        payByGCash(madeUpReceipt("Ref No. $NUMBER"))
        tap(button("Take photo"))
        val before = see(PHOTO).fetchSemanticsNode().config[Enlarged]

        see(PHOTO).performTouchInput { pinch(center - Offset(20f, 0f), center - Offset(200f, 0f), center + Offset(20f, 0f), center + Offset(200f, 0f)) }
        compose.waitForIdle()

        assertEquals(1f, before)
        assertTrue(see(PHOTO).fetchSemanticsNode().config[Enlarged] > 1.5f)
    }

    @Test
    fun f015_as8_1_money_for_an_order_takes_a_photo_too() {
        val now = System.currentTimeMillis()
        shop.container.clock.heard(now)
        shop.hasInQueue(PayLaterTest.washing(now))
        shop.answer("POST records/payment", """{"id":"p1"}""")
        shop.answer("POST receipt-photos", "{}", 201)
        shop.keepContact()
        showWith(madeUpReceipt("Amount PHP 100.00", "Ref No. $NUMBER"))
        openTab("Queue")
        tap(spoken("Order 28"))
        tap(button("Take payment"))
        tap(button("GCash"))

        tap(button("Take photo"))
        see("The receipt says ₱\u00A0100.00. The payment is ₱\u00A0140.00.")
        tap(button("Use this number"))
        tap(readyButton("Take ₱\u00A0140.00"))

        sent("POST receipt-photos")
        val payment = shop.sent("POST records/payment")
        assertEquals("""{"number":"$NUMBER","source":"read"}""", payment["reference"].toString())
        assertEquals("10000", payment["photo"]!!.jsonObject["amount_minor"].toString())
    }

    @Test
    fun f015_checking_the_number_can_be_reached_with_the_largest_text() {
        showSmallest { HomeScreen(shop.container, inTurn(madeUpReceipt("Amount PHP 104.00", "Trace No. 111222", "Ref No. $NUMBER"))) }
        payByGCash()
        tap(button("Take photo"))
        see(button("Use this number")).assertIsDisplayed()

        listOf("The receipt says", "Compare it with", "Trace No.", "Ref No.").forEach {
            see(hasText(it, substring = true)).performScrollTo().assertIsDisplayed()
        }
        tap(hasText(NUMBER) and hasClickAction())
        see(field("Reference number")).performScrollTo().assertIsDisplayed()
        see(button("Take again")).performScrollTo().assertIsDisplayed()
        tap(button("Use this number"))

        see(PHOTO).performScrollTo().assertIsDisplayed()
        see(button("Take again")).performScrollTo().assertIsDisplayed()
        see(readyButton("Record")).assertIsDisplayed()
    }

    private fun payByGCash(vararg receipts: Bitmap) {
        shop.answer("POST records/sale", TestShop.SALE)
        if (receipts.isNotEmpty()) showWith(*receipts)
        find(spoken("Detergent"))
        tap(spoken("Detergent"))
        tap(button("Pay"))
        tap(button("GCash"))
    }

    private fun showWith(vararg receipts: Bitmap) = show { HomeScreen(shop.container, inTurn(*receipts)) }

    private var keyboard = false

    /** In a window as the app's own, which the keyboard covers instead of making it smaller. */
    @OptIn(ExperimentalLayoutApi::class)
    private fun showInWindow(size: DpSize, vararg receipts: Bitmap) = showAt(size) {
        val activity = LocalActivity.current as ComponentActivity
        LaunchedEffect(Unit) { activity.enableEdgeToEdge() }
        keyboard = WindowInsets.isImeVisible
        HomeScreen(shop.container, inTurn(*receipts))
    }

    private fun keyboardStaysFor(field: SemanticsMatcher) {
        tap(field)
        compose.waitUntil(WAIT_MS) { keyboard }
        // The keyboard moves in real time.
        Thread.sleep(1_000)
        compose.waitForIdle()
        see(field).assertIsFocused()
        assertTrue("the keyboard stays", keyboard)
    }

    private fun sellWithPhoto() = runBlocking {
        val photo = ReceiptPhoto(receiptPicture())
        val paid = Paid.By(Ref("gcash", "GCash"), "gcash-1", PaymentReference("7012345678901", ReferenceSource.Read), PhotoNote(photo.sha256))
        val soap = Entry.SaleMade.Line(Ref("soap", "Detergent"), ItemKind.Product, quantity = 1, priceMinor = 1_500)
        shop.container.record(Entry.SaleMade(Which(id = "shift1"), paid, listOf(soap)), photo)
    }

    private companion object {
        const val NUMBER = "7012345678901"
        /** About that of a Samsung SM-X133 held upright. */
        val SHOPS_TABLET = DpSize(601.dp, 1007.dp)
        val PHOTO = hasContentDescription("Photo of the receipt")
        val PHOTOGRAPHED = TestShop.SHIFT
            .replace(""""reference":"G1"""", """"reference":"G1","photo":"here"""")
            .replace(""""state":"void_pending"""", """"state":"void_pending","photo":"here"""")
    }
}

private const val NO_MORE = "No more receipts"

/** In place of the camera: takes one of [receipts] at each visit, then only says that there is none. */
fun inTurn(vararg receipts: Bitmap): TakePhoto {
    val left = ArrayDeque(receipts.toList())
    return { onTaken, _, onBack ->
        BackHandler(onBack = onBack)
        Text(NO_MORE)
        LaunchedEffect(Unit) { left.removeFirstOrNull()?.let(onTaken) }
    }
}

/** A picture as tall as a phone's screen, with nothing real on it. */
fun receiptPicture(): ByteArray = ByteArrayOutputStream().also { out ->
    Bitmap.createBitmap(900, 1600, Bitmap.Config.ARGB_8888).apply { eraseColor(Color.LTGRAY) }.compress(Bitmap.CompressFormat.JPEG, 80, out)
}.toByteArray()
