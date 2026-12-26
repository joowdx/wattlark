package app.wattlark.attendant.sale

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** Variants in packages, and those that are not sold on their own (025 US5). */
class VariantsWithOthersTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
    }

    @After
    fun tearDown() = shop.close()

    @Test
    fun f025_as5_2_the_picks_of_one_item_are_named_by_their_variant() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        sale.tap("full")
        sale.pick(sale.state.value.lines.single(), "Fabcon", "pink")

        val line = sale.state.value.lines.single()
        val choice = line.parts[1]

        assertEquals(listOf("Blue", "Pink"), choice.options.map(choice::nameOf))
        assertEquals("the price of the package stays", 18_000, line.totalMinor)
        assertEquals("the record has the full name", "Softener, Pink", line.sold(nowMs = 0).parts[1].item.name)
        assertEquals("only its units go", mapOf("blue" to 5L, "pink" to 3L), sale.state.value.run { catalogue!!.leftToSell(lines) }.filterKeys { it in setOf("blue", "pink") })
    }

    @Test
    fun f025_as5_2_picks_of_different_items_keep_their_full_names() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE.replace(""""items":["blue","pink"]""", """"items":["blue","pink","spray100"]"""))
        sale.tap("full")

        val choice = sale.state.value.lines.single().parts[1]

        assertEquals(listOf("Softener, Blue", "Softener, Pink", "Linen Spray, 100 ml"), choice.options.map(choice::nameOf))
    }

    @Test
    fun f025_as5_5_an_item_that_is_only_a_choice_or_an_add_on_has_no_card() = runTest(timeout = 20.seconds) {
        val cards = shop.selling(VariantShop.CATALOGUE).state.value.sellCards

        assertTrue(cards.any { it.familyId == "spray" })
        assertFalse(cards.any { it.familyId == "softener" || it.familyId == "laces" })
    }
}
