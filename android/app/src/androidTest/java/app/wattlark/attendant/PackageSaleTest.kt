package app.wattlark.attendant

import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.ui.home.HomeScreen
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Before
import org.junit.Test

/** Packages on Sell, with their picks (018 US2, US3). */
class PackageSaleTest : ScreenTest() {
    @Before
    fun hasPackages() = shop.answer("GET catalogue", CATALOGUE)

    @Test
    fun f018_as2_2_from_the_card_of_a_package_to_its_order() {
        shop.answer("POST records/sale", TestShop.SALE)
        showHome()

        tap(spoken("Full, package, ₱\u00A0180.00, Wash, Dry, Ariel, Downy"))
        see(spoken("Full, package, ₱\u00A0180.00, Wash, Dry, Ariel, Downy, 1 in the sale"))
        tap(button("Pay"))
        see("Wash, Dry")
        see(field("Name on the bag (optional)"))
        tap(button("Confirm ₱\u00A0180.00"))

        see("Write 27 on the bag")
        sent("POST records/sale")
        assertSentParts("wash", "dry", "ariel", "downy")
    }

    @Test
    fun f018_as2_1_a_shop_without_packages_has_no_chip_and_no_heading_for_them() {
        shop.answer("GET catalogue", TestShop.CATALOGUE)
        showHome()

        see(spoken("Regular wash"))

        compose.onAllNodes(hasText("Packages")).assertCountEquals(0)
    }

    @Test
    fun f018_as2_1_packages_come_after_washing_and_drying_two_in_a_row() {
        showAt(DpSize(360.dp, 720.dp)) { HomeScreen(shop.container) }

        val (wash, full, standard) = listOf("Wash, washing", "Full, package", "Standard, package").map { see(spoken(it)).fetchSemanticsNode().positionInRoot.y }

        assertEquals("side by side", full, standard)
        assertEquals("under the washing", true, wash < full)
        tap(button("Packages"))
        gone(spoken("Wash, washing"))
        see(spoken("Full, package"))
    }

    @Test
    fun f018_as2_1_one_in_a_row_from_150_percent_font_and_never_a_name_or_price_cut() {
        shop.answer("GET catalogue", CATALOGUE.replace("\"name\":\"Full\"", "\"name\":\"$LONG_NAME\""))
        showAt(DpSize(360.dp, 720.dp), fontScale = 1.5f) { HomeScreen(shop.container) }

        val long = see(spoken("$LONG_NAME, package")).fetchSemanticsNode()
        find(spoken("Wash, washing"))

        listOf(LONG_NAME, "₱\u00A0180.00").forEach { assertAllWritten(it) }
        assertEquals("the whole width", true, long.size.width > with(density) { 300.dp.toPx() })
    }

    @Test
    fun f018_as2_1_no_name_or_price_is_cut_beside_another_card() {
        shop.answer("GET catalogue", CATALOGUE.replace("\"name\":\"Full\"", "\"name\":\"$LONG_NAME\""))
        showAt(DpSize(360.dp, 720.dp)) { HomeScreen(shop.container) }
        see(spoken("$LONG_NAME, package"))

        listOf(LONG_NAME, "₱\u00A0180.00").forEach { assertAllWritten(it) }
    }

    @Test
    fun f018_as3_5_two_taps_pick_another_detergent() {
        shop.answer("POST records/sale", TestShop.SALE)
        showHome()
        tap(spoken("Full, package"))
        tap(button("Pay"))

        tap(hasContentDescription("Detergent: Ariel, change"))
        see("In Full")
        see(spoken("Ariel, 9 on hand, sachet")).assertIsSelected()
        see(spoken("Surf, 5 on hand")).assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.RadioButton))
        see(spoken("Tide, None on hand")).assertIsNotEnabled()
        tap(spoken("Surf, 5 on hand"))

        gone(spoken("Tide, None on hand"))
        see(hasContentDescription("Detergent: Surf, change"))
        tap(button("Confirm ₱\u00A0180.00"))
        sent("POST records/sale")
        assertSentParts("wash", "dry", "surf", "downy")
    }

    @Test
    fun f018_as2_10_a_changed_package_says_what_is_new_and_asks_for_a_pick_that_is_gone() {
        shop.answer("GET payment-methods", TestShop.METHODS)
        showHome()
        tap(spoken("Full, package"))
        shop.answer("GET catalogue", CHANGED)
        pullDown()
        see(spoken("Full, package, ₱\u00A0190.00"))
        tap(button("Pay"))

        CHANGES.forEach { see(it) }
        see(button("Confirm ₱\u00A0190.00")).assertIsNotEnabled()
        tap(button("GCash"))
        see("go back and choose detergent")
        CHANGES.forEach { see("Full: $it") }
        see(button("Record ₱\u00A0190.00")).assertIsNotEnabled()

        tap(spoken("Back to the sale"))
        tap(hasContentDescription("Choose detergent"))
        tap(spoken("Surf, 5 on hand"))
        see(button("Confirm ₱\u00A0190.00")).assertIsEnabled()
    }

    /** Every letter within its text: its layout may be made wider than what it took. */
    private fun assertAllWritten(text: String) = layoutOf(hasText(text)).let { layout ->
        val isCut = (0 until layout.lineCount).any { layout.isLineEllipsized(it) || layout.getLineRight(it) > layout.size.width + 1 }
        assertFalse("$text is cut", isCut || layout.didOverflowHeight)
    }

    private fun assertSentParts(vararg items: String) {
        val line = shop.sent("POST records/sale")["lines"]!!.jsonArray.single().jsonObject
        val parts = items.joinToString(",", "[", "]") {
            val asked = if (it == "wash" || it == "dry") ""","asks_name":"optional"""" else ""
            """{"item_id":"$it","quantity":1$asked}"""
        }
        assertEquals(ApiJson.decodeFromString<JsonElement>(parts), line["parts"])
    }

    companion object {
        private const val LONG_NAME = "Everything washed, dried and folded"
        private const val WASH = """{"quantity":1,"items":["wash"],"usual":"wash"}"""
        private const val DRY = """{"quantity":1,"items":["dry"],"usual":"dry"}"""
        private const val FULL = """{"id":"full","name":"Full","kind":"package","price_minor":18000,"parts":[$WASH,$DRY,
            {"quantity":1,"name":"Detergent","items":["ariel","surf","tide"],"usual":"ariel"},
            {"quantity":1,"name":"Fabcon","items":["downy","soft"],"usual":"downy"}]}"""
        const val CATALOGUE = """{"items":[$FULL,
            {"id":"standard","name":"Standard","kind":"package","price_minor":13000,"parts":[$WASH,$DRY]},
            {"id":"wash","name":"Wash","kind":"washer","price_minor":7000,"asks_name":"optional"},
            {"id":"dry","name":"Dry","kind":"dryer","price_minor":7000,"asks_name":"optional"},
            {"id":"fold","name":"Folding","kind":"service","price_minor":3000},
            {"id":"ariel","name":"Ariel","kind":"product","price_minor":1200,"unit":"sachet","on_hand":9,"low":false,"below_zero":false},
            {"id":"downy","name":"Downy","kind":"product","price_minor":1000,"unit":"sachet","on_hand":4,"low":false,"below_zero":false},
            {"id":"soft","name":"Softener","kind":"product","price_minor":1000,"unit":"sachet","on_hand":3,"low":false,"below_zero":false},
            {"id":"surf","name":"Surf","kind":"product","price_minor":1100,"unit":"sachet","on_hand":5,"low":false,"below_zero":false},
            {"id":"tide","name":"Tide","kind":"product","price_minor":1300,"unit":"sachet","on_hand":0,"low":true,"below_zero":false}
        ],"machines":[{"id":"w1","name":"Washer 1","kind":"washer"},{"id":"d2","name":"Dryer 2","kind":"dryer"}]}"""

        /** Folding instead of the dry, two washes, another price, and no Ariel to pick. */
        val CHANGED = CATALOGUE.replace(
            "18000,\"parts\":[$WASH,$DRY",
            """19000,"parts":[{"quantity":2,"items":["wash"],"usual":"wash"},{"quantity":1,"items":["fold"],"usual":"fold"}""",
        )
            .replace("""["ariel","surf","tide"],"usual":"ariel"""", """["surf","tide"],"usual":"surf"""")
        private val CHANGES = listOf("Now ₱\u00A0190.00, was ₱\u00A0180.00", "Now with Folding", "No longer with Dry", "Now 2 × Wash")
    }
}
