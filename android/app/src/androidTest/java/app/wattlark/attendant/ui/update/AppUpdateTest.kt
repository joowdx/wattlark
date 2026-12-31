package app.wattlark.attendant.ui.update

import android.view.accessibility.AccessibilityNodeInfo
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import app.wattlark.attendant.AttendantApp
import app.wattlark.attendant.ScreenTest
import app.wattlark.attendant.lock.ChosenPin
import app.wattlark.attendant.update.ReadPackage
import app.wattlark.attendant.update.UpdateState
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith

/** The page App update, and the ways to it (031 US1 and US2). */
@RunWith(AndroidJUnit4::class)
class AppUpdateTest : ScreenTest() {
    private val update get() = shop.container.update

    @Before
    fun choosePin() = runBlocking { assertEquals(ChosenPin.Kept, shop.container.pins.choose("u1", PIN)) }

    @Test
    fun f031_as1_1_from_settings_it_shows_both_versions_what_is_new_and_install() {
        shop.hasApp("0.4.1", newest = "0.5.0")
        showSell()
        tap(spoken("Account, Ana"))
        tap(sheetButton("Settings"))
        tap(button("App update"))

        see("Version 0.4.1 is available")
        see("You have 0.4.0 · 3 MB")
        see("Update the app from Settings")
        see("You stay signed in.")
        see("Version 0.5.0 is out too. It needs a newer server.")
        see(button("Install"))
        goBackFrom(hasText("Version 0.4.1 is available"))
        see("Server version")
    }

    @Test
    fun f031_as1_3_the_newest_app_is_up_to_date_and_nothing_is_offered() {
        shop.hasApp(version = null, server = "0.4.0")
        openPage()
        see("The app is up to date")
        see("Version 0.4.0 · checked today")
        tap(button("Check for updates"))
        see("The app is up to date")
        gone(button("Install"))
    }

    @Test
    fun f031_as1_4_too_old_at_sign_in_and_on_the_lock_opens_it() {
        shop.hasApp("0.4.1")
        shop.answer("POST sessions", OUTDATED, 426)
        showSell()
        shop.container.lock.now()
        tap(button("Use password"))
        type("Password", "a-test-password")
        tap(button("Unlock"))
        openFromMessage()

        shop.signOut()
        type("Username", "ana")
        type("Password", "a-test-password")
        tap(button("Sign in"))
        openFromMessage()
    }

    @Test
    fun f031_as1_4_the_version_at_the_bottom_of_sign_in_opens_it() {
        shop.hasApp("0.4.1")
        shop.signOut()
        show { AttendantApp(shop.container) }
        tap(button("Version 0.4.0"))
        see("Version 0.4.1 is available")
        goBackFrom(hasText("Version 0.4.1 is available"))
        see(button("Version 0.4.0 · Update available"))
    }

    @Test
    fun f031_as1_5_with_a_sale_open_it_leads_back_to_the_sale() {
        shop.hasApp("0.4.1")
        showSell()
        tap(spoken("Detergent"))
        openPage()
        tap(button("Install"))
        see("This sale would be lost")
        gone(button("Install"))
        tap(button("Back to the sale"))
        see(button("Pay"))
        assertEquals(0, shop.count("GET app/0.4.1"))
    }

    @Test
    fun f031_as1_6_it_says_what_to_allow_and_opens_the_setting() {
        shop.hasApp("0.4.1")
        shop.installer.may = false
        openPage()
        tap(button("Install"))
        see("Turn on “Allow from this source” for Wattlark")
        tap(button("Open Android's setting"))
        assertEquals(1, shop.installer.settings)

        shop.installer.may = true
        compose.runOnIdle { update.cameBack() }
        see("Ready to install")
        assertEquals(1, shop.installer.handed.size)

        compose.runOnIdle { update.cameBack() }
        see("The app was not updated")
        see(button("Install"))
    }

    @Test
    fun f031_as1_7_the_banner_offers_later_and_update_and_the_dot_stays() {
        shop.hasApp("0.4.1")
        runBlocking { update.checkNow() }
        showSell()
        see("Version 0.4.1 of the app")
        see(hasContentDescription("Account, Ana") and hasContentDescription("Update ready"))

        find(spoken("Detergent"))
        tap(spoken("Detergent"))
        gone(button("Later"))
        tap(button("Pay"))
        tap(hasContentDescription("One less Detergent"))
        see(button("Later"))

        tap(button("Update"))
        see(button("Install"))
        goBackFrom(button("Install"))
        tap(button("Later"))
        gone(button("Later"))
        tap(hasContentDescription("Account, Ana") and hasContentDescription("Update ready"))
        see(hasText("Settings") and hasContentDescription("Update ready"))
        tap(sheetButton("Settings"))
        see(hasText("0.4.1 is available") and hasContentDescription("Update ready"))
    }

    @Test
    fun f031_as2_1_a_newer_release_says_to_update_the_server_first() {
        shop.hasApp(version = null, newest = "0.5.0", server = "0.4.0")
        openPage()
        see("Update the server first")
        see("Version 0.5.0 of the app does not work with this shop's server yet.")
        listOf("New app" to "0.5.0", "Server" to "0.4.0", "This device" to "0.4.0").forEach { (what, version) -> see(hasText(what) and hasText(version)) }
        gone(button("Install"))
        see(button("Check again"))
    }

    @Test
    fun f031_as2_3_a_server_that_changed_before_install_shows_the_warning() {
        shop.hasApp("0.4.1")
        openPage()
        see(button("Install"))
        shop.hasApp("0.4.1", supported = false, server = "0.4.0")
        tap(button("Install"))
        see("Update the server first")
        gone(button("Install"))
        assertTrue(shop.installer.handed.isEmpty())
    }

    @Test
    fun f031_as2_4_a_server_that_cannot_say_offers_nothing() {
        openPage()
        see("The shop server is too old to say which app it supports.")
        shop.cutOff()
        tap(button("Check again"))
        see("The shop server cannot be reached.")
        gone(button("Install"))
    }

    @Test
    fun f031_as2_5_a_server_that_was_put_back_has_to_be_updated() {
        shop.hasApp("0.3.0", server = "0.3.0")
        openPage()
        see("This app is 0.4.0 and the server is 0.3.0.")
        gone(button("Install"))
    }

    @Test
    fun f031_an_app_signed_by_someone_else_needs_help_and_has_no_button() {
        shop.packages.installed = shop.packages.installed.copy(certificates = setOf("b".repeat(64)))
        shop.hasApp("0.4.1")
        openPage()
        see("This device needs help from whoever installs Wattlark")
        see("Waiting records stay on it.")
        gone(button("Install") or button("Check again"))
    }

    @Test
    fun f031_a_download_is_shown_and_spoken_and_can_be_cancelled() {
        shop.hasApp("0.4.1", slowly = true)
        openPage()
        tap(button("Install"))
        see("Downloading 0.4.1")
        see("You can go on selling.")
        see("1 of 3 MB")
        see(hasContentDescription("50% downloaded") and isLive)
        tap(button("Cancel"))
        see("Version 0.4.1 is available")
    }

    @Test
    fun f031_a_file_that_is_not_good_says_why_and_can_be_tried_again() {
        shop.hasApp("0.4.1")
        shop.packages.read = ReadPackage("com.example.other", 401, setOf("a".repeat(64)))
        openPage()
        tap(button("Install"))
        see("The download was not the Wattlark app, so it was deleted.")
        shop.packages.read = shop.packages.installed.copy(code = 401)
        tap(button("Try again"))
        see("Ready to install")
    }

    /** Android leaves out what lies under something else, so what is spoken by itself must not lie over the page. */
    @Test
    fun f031_a_screen_reader_reaches_the_whole_page() {
        shop.hasApp("0.4.1")
        openPage()
        see(button("Install"))
        val screen = InstrumentationRegistry.getInstrumentation().uiAutomation
        listOf("Back from App update", "You have 0.4.0", "Install").forEach {
            compose.waitUntil("a screen reader finds $it", WAIT_MS) { words(screen.rootInActiveWindow).any { words -> words.startsWith(it) } }
        }
    }

    @Test
    fun f031_nothing_opens_by_itself() {
        shop.hasApp("0.4.1")
        showSell()
        runBlocking { update.checkNow() }
        see(button("Later"))
        assertEquals(UpdateState.Idle, update.state.value)
        assertEquals(false, runBlocking { update.isOpen.first() })
    }

    private fun words(node: AccessibilityNodeInfo?): List<String> = if (node == null) emptyList() else
        listOfNotNull(node.text, node.contentDescription).map { "$it" } + (0 until node.childCount).flatMap { words(node.getChild(it)) }

    private val isLive = SemanticsMatcher.expectValue(SemanticsProperties.LiveRegion, LiveRegionMode.Polite)

    private fun openFromMessage() {
        tap(button("This app is too old for the shop server."))
        see(button("Install"))
        goBackFrom(button("Install"))
    }

    private fun openPage() {
        if (update.state.value == UpdateState.Idle && !isShown) showSell()
        compose.runOnIdle { update.open() }
    }

    private var isShown = false

    private fun showSell() {
        isShown = true
        show { AttendantApp(shop.container) }
        see(spoken("Account, Ana"))
    }

    private companion object {
        const val PIN = "4826"
        const val OUTDATED = """{"message":"Old","code":"app_outdated"}"""
    }
}
