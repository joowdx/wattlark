package app.wattlark.attendant.ui.settings

import androidx.compose.ui.test.hasText
import androidx.test.ext.junit.runners.AndroidJUnit4
import app.wattlark.attendant.ScreenTest
import app.wattlark.attendant.session.Gate
import app.wattlark.attendant.ui.theme.Highlight
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith

/** The page from the account sheet (031 AS1-8). */
@RunWith(AndroidJUnit4::class)
class SettingsTest : ScreenTest() {
    @Test
    fun f031_as1_8_highlight_change_pin_and_the_versions_are_in_settings() {
        openSettings()
        see(row("App version", "0.4.0"))
        see(row("Server version", "Not known"))

        tap(row("Highlight", "Green"))
        tap(sheetButton("Sky"))
        assertEquals(Highlight.Sky, runBlocking { shop.container.displayStore.highlight.first { it != Highlight.Green } })
        goBackFrom(sheetButton("Sky"))
        see(row("Highlight", "Sky"))

        tap(button("Change PIN"))
        assertEquals(Gate.ChangingPin, shop.container.session.active?.gate)
    }

    @Test
    fun f031_as1_8_about_says_whether_the_app_is_the_one_of_its_server() {
        shop.hasApp(version = null, server = "0.4.0")
        runBlocking { shop.container.update.checkNow() }
        openSettings()
        see(row("App update", "Up to date"))
        see(row("Server version", "0.4.0"))
    }

    @Test
    fun f031_as1_8_back_leads_to_the_tab_again() {
        openSettings()
        goBackFrom(hasText("Server version", substring = true))
        see(spoken("Detergent"))
    }

    private fun openSettings() {
        showHome()
        tap(spoken("Account, Ana"))
        tap(sheetButton("Settings"))
        see("Server version")
    }

    private fun row(label: String, value: String) = hasText(label) and hasText(value)
}
