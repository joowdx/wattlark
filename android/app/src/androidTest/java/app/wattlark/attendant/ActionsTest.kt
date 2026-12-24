package app.wattlark.attendant

import android.Manifest
import androidx.activity.compose.LocalActivityResultRegistryOwner
import androidx.activity.result.ActivityResultRegistry
import androidx.activity.result.ActivityResultRegistryOwner
import androidx.activity.result.contract.ActivityResultContract
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.performImeAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeLeft
import androidx.core.app.ActivityOptionsCompat
import androidx.test.ext.junit.runners.AndroidJUnit4
import app.wattlark.attendant.ui.enrol.EnrolScreen
import app.wattlark.attendant.ui.enrol.EnrolViewModel
import app.wattlark.attendant.ui.signin.SignInScreen
import app.wattlark.attendant.ui.signin.SignInViewModel
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith

/** Every row of contracts/app-ui.md "Actions that must stay", for the counter's own screens (AS8-12). */
@RunWith(AndroidJUnit4::class)
class ActionsTest : ScreenTest() {
    @Test
    fun as8_12_home_actions() {
        shop.drop("GET me")
        showHome()
        see("Can't reach the shop server")
        shop.answer("GET me", TestShop.ME)
        tap(button("Try again"))

        listOf("Sell" to "GET catalogue", "Shift" to "GET shifts/current", "Stock" to "GET stock").forEach { (tab, read) ->
            openTab(tab)
            see(tab(tab)).assertIsSelected()
            compose.waitForIdle()
            val before = shop.count(read)
            pullDown()
            sent(read, before + 1)
        }
    }

    @Test
    fun as8_12_open_shift_actions() {
        shop.answer("GET shifts/current", TestShop.refusal("not_found"), 404)
        shop.answer("POST records/shift_open", TestShop.SHIFT)
        showHome()
        type("Cash in the drawer (₱)", "500")
        tap(button("Open shift"))
        see(tab("Sell"))
        assertEquals("50000", shop.sent("POST records/shift_open")["opening_float_minor"]!!.jsonPrimitive.content)
    }

    @Test
    fun as8_12_sell_actions() {
        shop.drop("GET catalogue")
        showHome()
        see("Can't reach the shop server")
        shop.answer("GET catalogue", TestShop.CATALOGUE)
        tap(button("Try again"))

        see(spoken("Regular wash"))
        tap(button("Products"))
        gone(spoken("Regular wash"))
        tap(button("All"))

        tap(spoken("Regular wash"))
        goBackFrom(hasText("Choose a washer"))
        compose.onNode(button("Pay")).assertDoesNotExist()

        tap(spoken("Regular wash"))
        tap(spoken("Washer 1"))
        tap(spoken("Detergent"))
        tap(spoken("Shoe cleaning"))
        see("3 items")
        tap(button("Pay"))
        see(button("Confirm"))
        tap(spoken("Back to items"))
        tap(button("3 items"))
        see(button("Confirm"))
    }

    @Test
    fun as8_12_sale_actions() {
        shop.answer("POST records/sale", TestShop.SALE)
        showHome()
        tap(spoken("Detergent"))
        tap(spoken("Softener"))
        tap(button("Pay"))
        tap(spoken("One more Detergent"))
        tap(spoken("One more Detergent"))
        tap(spoken("One less Detergent"))
        tap(spoken("One less Softener"))
        see("Softener removed")
        tap(button("Undo"))
        see(spoken("Softener, ")).performTouchInput { swipeLeft() }
        see("Softener removed")
        tap(button("Undo"))
        see(spoken("Softener, "))

        tap(button("GCash"))
        type("Reference number", "G770077")
        tap(spoken("Back to the sale"))
        tap(button("GCash"))
        see(hasText("G770077"))
        tap(button("Record"))
        see("Sale recorded")

        val sale = shop.sent("POST records/sale")
        assertEquals("gcash-1", sale["version_id"]!!.jsonPrimitive.content)
        assertEquals("G770077", sale["reference"]!!.jsonObject["number"]!!.jsonPrimitive.content)
        assertEquals(listOf("2", "1"), sale["lines"]!!.jsonArray.map { it.jsonObject["quantity"]!!.jsonPrimitive.content })
        tap(spoken("Detergent"))
        tap(button("Pay"))
        see(button("Cash")).assertIsSelected()
    }

    @Test
    fun as8_12_shift_actions() {
        shop.answer("POST records/void_request", TestShop.VOID)
        showHome()
        openTab("Shift")
        see("Void requested")
        see("Void rejected")
        assertEquals("a sale whose void is waiting has no menu", 2, compose.onAllNodes(spoken("More for the sale")).fetchSemanticsNodes().size)

        tap(spoken("More for the sale"))
        tap(button("Request void"))
        type("Reason", "Wrong item")
        tap(button("Send request"))
        sent("POST records/void_request")
        gone(button("Send request"))

        tap(button("Sign out"))
        see("The shift stays open")
        tap(button("Cancel"))
        gone(hasText("The shift stays open", substring = true))

        shop.answer("POST records/shift_close", TestShop.CLOSING)
        tap(button("Close shift"))
        type("Counted cash", "655")
        tap(sheetButton("Close shift"))
        see("Shift closed")
        assertEquals("65500", shop.sent("POST records/shift_close")["counted_minor"]!!.jsonPrimitive.content)
        listOf("Difference", "Expected cash", "Counted cash", "GCash", "Voids waiting").forEach { see(it) }
        tap(button("Done"))
        compose.waitUntil(WAIT_MS) { shop.container.session.token == null }
    }

    @Test
    fun f011_as1_6_and_as1_7_an_owner_sale_is_marked_and_has_no_menu() {
        shop.answer("GET shifts/current", TestShop.SHIFT.replace(""""id":"sale3",""", """"id":"sale3","recorded_by":"jude","by_owner":true,"""))
        showHome()
        openTab("Shift")
        see("jude · Owner")
        assertEquals("the owner's sale has no menu", 1, compose.onAllNodes(spoken("More for the sale")).fetchSemanticsNodes().size)
    }

    @Test
    fun f013_as4_8_whoever_may_not_open_a_shift_can_sign_out() {
        shop.answer("GET shifts/current", TestShop.refusal("not_found"), 404)
        shop.answer("DELETE sessions/current", "", 204)
        showHome()
        see("Open your shift")
        tap(button("Sign out"))
        see("needs their own password")
        gone(hasText("The shift stays open", substring = true))
        tap(sheetButton("Sign out"))
        compose.waitUntil(WAIT_MS) { shop.container.session.token == null }
    }

    @Test
    fun as8_12_sign_out_from_the_shift_and_from_the_account_sheet() {
        shop.answer("DELETE sessions/current", "", 204)
        showHome()
        openTab("Stock")
        tap(spoken("Account, Ana"))
        tap(sheetButton("Sign out"))
        see("The shift stays open")
        tap(sheetButton("Sign out"))
        sent("DELETE sessions/current")
        compose.waitUntil(WAIT_MS) { shop.container.session.token == null }
    }

    @Test
    fun as8_12_sign_in_actions() {
        shop.answer("POST sessions", """{"session_token":"t2","user":{"id":"u1","name":"Ana"},"idle_limit_ms":900000,"sign_in_id":"si1","sign_in_key":"k1"}""", 201)
        shop.signOut()
        val signIn = SignInViewModel(shop.container)
        show { SignInScreen(signIn, reason = null) }
        type("Username", "attendant1")
        type("Password", "a-test-password")
        see(field("Password")).performImeAction()
        sent("POST sessions")
        compose.waitUntil(WAIT_MS) { shop.container.session.token == "t2" }

        type("Password", "a-test-password")
        tap(button("Sign in"))
        sent("POST sessions", times = 2)
        assertEquals("attendant1", shop.sent("POST sessions")["username"]!!.jsonPrimitive.content)
    }

    @Test
    fun f013_as2_1_selling_goes_on_while_the_server_does_not_record() {
        shop.keepContact()
        shop.answer("POST contact", TestShop.NOT_RECORDING)
        shop.answer("POST records/sale", TestShop.refusal("audit_broken"), 503)
        show { AttendantApp(shop.container) }
        see("The server is not recording")

        tap(spoken("Detergent"))
        tap(button("Pay"))
        tap(button("Confirm"))
        see("Saved on this tablet")
        see("The server is not recording · 1 waiting")
    }
}

@RunWith(AndroidJUnit4::class)
class EnrolActionsTest : ScreenTest(enrolled = false) {
    private val asked = mutableListOf<Any?>()

    @Test
    fun as8_12_enrol_actions() {
        shop.answer("POST enrolments", """{"phone_id":"p1","phone_token":"t","phone_name":"Counter 1","shop":{"id":"s1","name":"Main St"}}""", 201)
        val enrol = EnrolViewModel(shop.container)
        show {
            CompositionLocalProvider(LocalActivityResultRegistryOwner provides Recording(asked)) { EnrolScreen(enrol, reason = null) }
        }
        see("Scan the code")
        compose.waitForIdle()
        assertEquals(listOf<Any?>(Manifest.permission.CAMERA), asked)

        compose.runOnIdle { enrol.scanned("not a code") }
        see("isn't a Wattlark enrolment code")
        tap(button("Scan again"))
        gone(hasText("isn't a Wattlark enrolment code", substring = true))

        tap(button("Type the address instead"))
        tap(button("Scan the code instead"))
        tap(button("Type the address instead"))
        type("Server address", shop.address)
        type("Enrolment code", "abcdefgh")
        tap(button("Next"))
        see("Check the fingerprint")
        tap(button("It doesn't match"))
        see("Not enrolled.")
        tap(button("Next"))
        tap(button("It matches"))
        sent("POST enrolments")
        assertEquals("ABCD-EFGH", shop.sent("POST enrolments")["code"]!!.jsonPrimitive.content)
    }

    /** Notes what the screen asks the phone for, and never answers. */
    private class Recording(private val asked: MutableList<Any?>) : ActivityResultRegistryOwner {
        override val activityResultRegistry = object : ActivityResultRegistry() {
            override fun <I, O> onLaunch(requestCode: Int, contract: ActivityResultContract<I, O>, input: I, options: ActivityOptionsCompat?) {
                asked += input
            }
        }
    }
}
