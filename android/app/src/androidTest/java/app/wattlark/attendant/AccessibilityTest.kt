package app.wattlark.attendant

import android.Manifest
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.layout.findRootCoordinates
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.isEnabled
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.unit.dp
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.session.Gate
import app.wattlark.attendant.ui.enrol.EnrolScreen
import app.wattlark.attendant.ui.enrol.EnrolViewModel
import app.wattlark.attendant.ui.home.HomeScreen
import app.wattlark.attendant.ui.lock.ChoosePinScreen
import app.wattlark.attendant.ui.lock.ChoosePinViewModel
import app.wattlark.attendant.ui.lock.LockScreen
import app.wattlark.attendant.ui.pay.ReceiptCamera
import app.wattlark.attendant.ui.signin.SignInScreen
import app.wattlark.attendant.ui.signin.SignInViewModel
import app.wattlark.attendant.ui.theme.Highlight
import app.wattlark.attendant.ui.update.AppUpdateScreen
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * FR-021, SC-009 / contracts/app-ui.md "Motion and accessibility": at 200 % font on a 360 dp portrait
 * screen, in both highlights, every control is at least 48 dp, has a label, and nothing runs off the
 * side; cards and rows read as one TalkBack item. ThemeContrastTest checks the colours.
 */
@RunWith(AndroidJUnit4::class)
class AccessibilityTest : ScreenTest() {
    @Test
    fun sc009_sell() {
        home()
        find(spoken("Detergent"))
        see(spoken("Detergent, product, ₱\u00A015.00, 22 on hand, sachet, low stock"))
        check()
    }

    @Test
    fun sc009_the_sale() {
        home()
        tap(spoken("Regular wash"))
        find(spoken("Detergent"))
        tap(spoken("Detergent"))
        check()
        tap(button("Pay"))
        see(button("GCash"))
        check()
        tap(button("GCash"))
        see("Pay with GCash")
        check()
    }

    @Test
    fun f018_sc009_a_package_and_its_picks() {
        shop.answer("GET catalogue", PackageSaleTest.CATALOGUE)
        home()
        find(spoken("Full, package, ₱\u00A0180.00, Wash, Dry, Ariel, Downy"))
        check()
        tap(spoken("Full, package"))
        shop.answer("GET catalogue", PackageSaleTest.CHANGED)
        find(button("Packages"))
        pullDown()
        find(spoken("Full, package, ₱\u00A0190.00"))
        tap(button("Pay"))
        find(hasContentDescription("Choose detergent"))
        check()
        tap(hasContentDescription("Fabcon: Downy, change"))
        see(spoken("Softener, 3 on hand"))
        check()
        goBackFrom(spoken("Softener, 3 on hand"))
        find(button("GCash"))
        tap(button("GCash"))
        see("go back and choose detergent")
        check()
    }

    @Test
    fun sc009_the_account_sheet() {
        home()
        shop.hasApp("0.4.1")
        runBlocking { shop.container.update.checkWhenDue() }
        see(button("Later"))
        see(spoken("Update ready"))
        check()
        tap(spoken("Account, Ana"))
        check()
        tap(sheetButton("Settings"))
        see("Server version")
        check()
        tap(button("Highlight"))
        see(sheetButton("Amber"))
        check()
    }

    @Test
    fun sc009_app_update() {
        large { AppUpdateScreen(shop.container) }
        shop.hasApp("0.4.1", newest = "0.5.0", slowly = true)
        shop.container.update.check()
        seeAll("Version 0.4.1 is available")
        shop.installer.may = false
        tap(button("Install"))
        see("Android has to allow the update")
        check()
        shop.installer.may = true
        tap(button("Not now"))
        tap(button("Install"))
        see("1 of 3 MB")
        check()
        tap(button("Cancel"))
        seeAll("Version 0.4.1 is available")

        shop.hasApp(null, newest = "0.5.0")
        shop.container.update.check()
        seeAll("Update the server first")
        shop.hasApp(null, server = "0.4.0")
        shop.container.update.check()
        seeAll("The app is up to date")
    }

    private fun seeAll(title: String) {
        see(title)
        check()
    }

    @Test
    fun sc009_the_shift() {
        home()
        openTab("Shift")
        see("Your shift")
        check()
        tap(button("Close shift"))
        see("Counted cash")
        check()
    }

    @Test
    fun sc009_a_void_request() {
        home()
        openTab("Shift")
        tap(spoken("More for the sale"))
        check()
        tap(button("Request void"))
        see("still counts until the owner approves")
        check()
    }

    @Test
    fun sc009_a_receipts_photo() {
        shop.answer("GET shifts/current", TestShop.SHIFT.replace(""""reference":"G1"""", """"reference":"7012345678901","photo":"here""""))
        shop.answerPicture("GET sales/sale3/receipt-photo", receiptPicture())
        home()
        openTab("Shift")
        see("7012345678901")
        check()
        tap(spoken("More for the sale"))
        tap(button("Photo"))
        see(hasContentDescription("Photo of the receipt"))
        check()
    }

    @Test
    fun f015_photographing_a_receipt_and_checking_its_number() {
        large { HomeScreen(shop.container, camera = { onTaken, _, _ -> LaunchedEffect(Unit) { onTaken(madeUpReceipt("Amount PHP 104.00", "Trace No. 111222", "Ref No. 7012345678901")) } }) }
        find(spoken("Detergent"))
        tap(spoken("Detergent"))
        tap(button("Pay"))
        tap(button("GCash"))
        see(button("Take photo"))
        check()
        tap(button("Take photo"))
        see("Check the number")
        check()
        tap(hasText("7012345678901") and hasClickAction())
        tap(button("Use this number"))
        see(button("Take again"))
        check()
    }

    @Test
    fun f015_the_camera() {
        val device = InstrumentationRegistry.getInstrumentation().uiAutomation
        device.adoptShellPermissionIdentity(Manifest.permission.CAMERA)
        try {
            large { ReceiptCamera(onTaken = {}, onRefused = {}, onBack = {}) }
            see(hasContentDescription("Take photo") and isEnabled())
            check()
        } finally {
            device.dropShellPermissionIdentity()
        }
    }

    @Test
    fun sc009_open_shift_and_shift_closed() {
        shop.answer("GET shifts/current", TestShop.refusal("not_found"), 404)
        home()
        openTab("Sell")
        see("Open your shift")
        check()

        shop.answer("POST records/shift_open", TestShop.SHIFT)
        shop.answer("GET shifts/current", TestShop.SHIFT)
        shop.answer("POST records/shift_close", TestShop.CLOSING)
        openShift(float = "12345.50")
        openTab("Shift")
        tap(button("Close shift"))
        type("Counted cash", "655")
        tap(sheetButton("Close shift"))
        see("Shift closed")
        check()
    }

    @Test
    fun sc009_stock_and_its_sheets() {
        home()
        openTab("Stock")
        see(spoken("Detergent, 22 on hand, sachet, low stock"))
        see(spoken("Bleach, -2 on hand, bottle, below zero"))
        check()
        tap(spoken("Detergent"))
        see(sheetButton("Stock in"))
        see(sheetButton("Count"))
        check()
        tap(sheetButton("Write off"))
        tap(button("Other"))
        see(field("What happened"))
        check()
    }

    @Test
    fun sc009_the_count() {
        home()
        openTab("Stock")
        tap(button("Count the shelf"))
        see("Leave a product blank")
        check()
    }

    @Test
    fun sc009_sign_in() {
        shop.signOut()
        val signIn = SignInViewModel(shop.container)
        large { SignInScreen(signIn, reason = null) }
        check()
    }

    @Test
    fun f013_the_lock_screen_and_both_ways_past_the_pin() {
        runBlocking { shop.container.pins.choose("u1", "4826") }
        shop.container.lock.now()
        large { LockScreen(shop.container, Ref("u1", "Ana")) }
        see("Type your PIN")
        check()
        tap(button("Use password"))
        see(field("Password"))
        check()
        tap(spoken("Back to the PIN"))
        tap(button("Someone else"))
        see(field("Username"))
        check()
    }

    @Test
    fun f013_choosing_a_pin() {
        shop.container.session.move(to = Gate.ChangingPin)
        val choosing = ChoosePinViewModel(shop.container, "u1")
        large { ChoosePinScreen(choosing) }
        see("Type your current PIN")
        check()
        see(hasContentDescription("0 of 4 typed"))
    }

    @Test
    fun sc009_enrolment() {
        val enrol = EnrolViewModel(shop.container).apply { typeInstead(cameraUnavailable = true) }
        large { EnrolScreen(enrol, reason = null) }
        check()
        type("Server address", shop.address)
        type("Enrolment code", "ABCD-EFGH")
        tap(button("Next"))
        see("Check the fingerprint")
        check()
    }

    @Test
    fun f014_sc009_the_number_of_a_new_order() {
        shop.answer("POST records/sale", TestShop.SALE)
        home()
        tap(spoken("Regular wash"))
        tap(button("Pay"))
        find(button("Pay later"))
        check()
        tap(button("Pay later"))
        tap(button("Record, not paid"))
        see("Write 27 on the bag")
        check()
    }

    @Test
    fun f014_sc009_the_queue_says_each_stage_in_words() {
        queue()
        see(spoken("Washing, 1"))
        see(spoken("Order 28, Ben, washing, Wash in Washer 2, finished 12 minutes ago, Not paid ₱\u00A0140.00"))
        check()
        type("Number or name", "99")
        see("No order found.")
        check()
    }

    @Test
    fun f021_as4_3_the_two_lists_an_order_with_both_and_the_released_ones() {
        val now = System.currentTimeMillis()
        shop.answerPicture("GET service-photos/p1/small", receiptPicture())
        shop.answerPicture("GET service-photos/p1", receiptPicture())
        shop.hasReleased(ServiceQueueTest.released(now))
        queue(ServiceQueueTest.shoes(now), ServiceQueueTest.washAndShoes(now))
        see(spoken("Laundry, 2"))
        check()
        tap(spoken("Services, 2"))
        find(hasContentDescription("Start, order 41"))
        check()
        find(button("Show earlier"))
        tap(button("Show earlier"))
        check()
        find(spoken("Order 42"))
        tap(spoken("Order 42"))
        see(spoken("Start, Shoe cleaning"))
        check()
        tap(sheetButton("Release some"))
        see("Order 42: what goes home now?")
        check()
        tap(sheetButton("Services"))
        tap(sheetButton("Release 1 of 2"))
        see("Not ready: Shoe cleaning (To do)")
        check()
        goBackFrom(field("Why is it released now?"))
        goBackFrom(isDialog())
        find(spoken("Order 41"))
        tap(spoken("Order 41"))
        see(hasContentDescription("Take one more photo of Shoe cleaning")).performScrollTo()
        check()
        tap(hasContentDescription("Photo 1 of 1, Shoe cleaning"))
        see(button("Take again"))
        check()
    }

    @Test
    fun f014_sc009_an_order_its_machines_and_its_early_release() {
        queue()
        tap(spoken("Order 28"))
        check()
        see(button("Request void")).performScrollTo()
        check()
        tap(sheetButton("Release"))
        see("Why is it released now?")
        check()
        goBackFrom(field("Why is it released now?"))
        tap(button("Wrong washer"))
        see(spoken("Washer 1"))
        check()
    }

    @Test
    fun f017_the_machines_that_run_and_the_question_about_one() {
        queue(Order("o27", number = 27, name = "Ana", soldMs = System.currentTimeMillis() - 25 * 60_000, items = washAndDry(1, 0), machines = emptyList()))
        tap(spoken("Order 27"))
        tap(button("Put in a washer"))
        see(spoken("Washer 2, Running, 28 Ben"))
        check()
        tap(spoken("Washer 2, Running, 28 Ben"))
        see("Washer 2 is running with 28 Ben.")
        see(button("It has stopped, Ben's were taken out"))
        see(sheetButton("Back"))
        check()
    }

    @Test
    fun f014_sc009_taking_a_payment() {
        queue()
        tap(spoken("Order 28"))
        tap(button("Take payment"))
        see(button("Take ₱\u00A0140.00"))
        check()
        tap(button("GCash"))
        see("Pay with GCash")
        check()
    }

    @Test
    fun f014_sc009_the_orders_on_the_shift() {
        shop.answer("GET shifts/current", PayLaterTest.SHIFT)
        home()
        openTab("Shift")
        find(spoken("Order 12, "))
        check()
        find(spoken("Order 15, ₱\u00A070.00"))
        find(spoken("More for order 12"))
        tap(spoken("More for order 12"))
        check()
        tap(button("Undo payment"))
        see("still counts until the request is approved")
        check()
    }

    @Test
    fun f021_as2_4_the_camera_of_a_photo_and_the_photos_on_the_line() {
        shop.answer("GET catalogue", ServicePhotoTest.CATALOGUE)
        large { HomeScreen(shop.container, finder = ServicePhotoTest.inPlaceOfCamera()) }
        find(spoken("Shoe cleaning"))
        tap(spoken("Shoe cleaning"))
        see(hasText("Shoe cleaning"))
        check()
        tap(button("The camera does not work"))
        see("Record without a photo?")
        check()
        tap(sheetButton("Cancel"))
        tap(hasContentDescription("Back to the sale"))
        tap(button("Pay"))
        find(hasContentDescription("Take a photo of Shoe cleaning"))
        check()
        tap(hasContentDescription("Take a photo of Shoe cleaning"))
        repeat(2) { tap(button(ServicePhotoTest.TAKE)) }
        see(hasContentDescription("Photo 2 of 2, Shoe cleaning"))
        check()
        tap(button("Done"))
        find(hasContentDescription("Photo 1 of 2, Shoe cleaning"))
        check()
        tap(hasContentDescription("Photo 1 of 2, Shoe cleaning"))
        see(button("Take again"))
        check()
    }

    @Test
    fun f021_as2_5_the_numbered_items_of_a_line_and_of_a_package() {
        shop.answer("GET catalogue", ServicePhotoTest.CATALOGUE)
        large { HomeScreen(shop.container, finder = ServicePhotoTest.inPlaceOfCamera()) }
        find(spoken("Shoe cleaning"))
        tap(spoken("Shoe cleaning"))
        repeat(5) {
            tap(button(ServicePhotoTest.TAKE))
            see(hasContentDescription("Photo ${it + 1} of ${it + 1}, Shoe cleaning"))
        }
        see("There is no room for more photos of this item.")
        check()
        tap(button("Done"))
        tap(button("Pay"))
        find(hasContentDescription("One more Shoe cleaning"))
        tap(hasContentDescription("One more Shoe cleaning"))
        tap(hasContentDescription("Back to the sale"))
        find(hasContentDescription("Remove Shoe cleaning 1"))
        see(spoken("Photo 1 of 5, Shoe cleaning 1"))
        check()
        find(hasContentDescription("Take a photo of Shoe cleaning 2"))
        see(hasContentDescription("Remove Shoe cleaning 2"))
        check()
        tap(hasContentDescription("Back to items"))

        find(spoken("Rider set"))
        tap(spoken("Rider set"))
        tap(button(ServicePhotoTest.TAKE))
        see(button("Next"))
        check()
        tap(button("Next"))
        tap(hasContentDescription("Back to the sale"))
        tap(button("Pay"))
        find(hasContentDescription("Take a photo of Helmet cleaning 2, Rider set"))
        see(hasContentDescription("Photo 1 of 1, Helmet cleaning 1, Rider set"))
        check()
    }

    @Test
    fun sc009_the_bar_and_what_waits() {
        shop.keepContact()
        shop.answer("POST contact", TestShop.NOT_RECORDING)
        home()
        tap(button("The server is not recording"))
        see("Everything is sent by itself.")
        check()
    }

    private fun queue(vararg others: Order) {
        val now = System.currentTimeMillis()
        shop.container.clock.heard(now)
        shop.hasInQueue(PayLaterTest.washing(now), *others)
        home()
        openTab("Queue")
    }

    private fun home() = large { HomeScreen(shop.container) }

    private fun large(screen: @Composable () -> Unit) = showSmallest(SCREEN, screen)

    private fun check() = Highlight.entries.forEach {
        runBlocking { shop.container.displayStore.choose(it) }
        compose.waitForIdle()
        checkControls()
        checkNothingRunsOff()
    }

    private fun checkControls() {
        val nodes = compose.onAllNodes(hasClickAction()).fetchSemanticsNodes()
        assertTrue("no controls on screen", nodes.isNotEmpty())
        val minimum = with(density) { 48.dp.toPx() } - 1f
        nodes.filterNot { it.boundsInRoot.isEmpty || it.isCutOff() }.forEach { node ->
            val touch = node.touchBoundsInRoot
            assertTrue("${node.label()} is ${touch.width} x ${touch.height} px, not $minimum", touch.width >= minimum && touch.height >= minimum)
            assertTrue("control ${node.id} has no label", node.label().isNotBlank())
        }
    }

    /** A control scrolled partly out of a list is measured when it is all in view. */
    private fun SemanticsNode.isCutOff() = boundsInRoot.height < size.height - 1f

    private fun checkNothingRunsOff() {
        val screen = compose.onNode(hasTestTag(SCREEN)).fetchSemanticsNode()
        val screenRoot = screen.layoutInfo.coordinates.findRootCoordinates()
        compose.onAllNodes(SemanticsMatcher("any") { true }, useUnmergedTree = true).fetchSemanticsNodes().forEach { node ->
            val root = node.layoutInfo.coordinates.findRootCoordinates()
            val room = if (root == screenRoot) screen.boundsInRoot else Rect(0f, 0f, root.size.width.toFloat(), root.size.height.toFloat())
            assertTrue("${node.label()} runs off the side", node.boundsInRoot.right <= room.right + 1f)
        }
    }

    private fun SemanticsNode.label(): String {
        val texts = config.getOrNull(SemanticsProperties.Text).orEmpty().map { it.text }
        return (config.getOrNull(SemanticsProperties.ContentDescription).orEmpty() + texts).joinToString(" ")
    }

    private companion object {
        const val SCREEN = "screen"
    }
}
