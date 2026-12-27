package app.wattlark.attendant.sale

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.ui.components.Status
import app.wattlark.attendant.ui.sale.ComesOff
import app.wattlark.attendant.ui.sale.SaleViewModel
import app.wattlark.attendant.ui.sale.VariantTile
import app.wattlark.attendant.ui.sale.variantSheet
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** Selling an item with variants (025 US2). */
class SaleVariantsTest {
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
    fun f025_as2_1_an_item_with_variants_is_one_card_with_its_lowest_and_highest_price() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)

        val cards = sale.state.value.sellCards

        assertEquals(listOf("Ironing", "Linen Spray", "Shoe Cleaning", "Full"), cards.map { it.item.name })
        assertEquals(listOf(5_000L..5_000L, 12_000L..35_000L, 19_900L..49_900L, 18_000L..18_000L), cards.map { it.prices })
        assertNull("the units are those of a variant", cards[1].item.onHand)
    }

    @Test
    fun f025_as2_1_the_card_counts_all_its_variants_in_the_sale() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        sale.add("spray", "s100")
        sale.add("spray", "s200")

        assertEquals(2, sale.state.value.run { inSale(sellCards[1]) })
    }

    @Test
    fun f025_as2_2_with_one_option_a_tap_adds_one_and_closes() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        sale.variants.open("spray")
        assertNotNull(sale.state.value.variantSheet)

        sale.pickValues("s200")

        assertEquals(listOf("Linen Spray, 200 ml" to 1L), sale.sold)
        assertEquals(20_000, sale.state.value.totalMinor)
        assertNull(sale.state.value.variantSheet)
        assertEquals("the names under each other on the line", "Linen Spray" to "200 ml", sale.state.value.lines.single().run { name to values })
    }

    @Test
    fun f025_as2_3_the_last_missing_value_adds_one_in_any_order() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)

        sale.add("shoes", "white", "basic")
        sale.variants.open("shoes")
        assertEquals("nothing is picked at first", listOf(null, null), sale.state.value.variantSheet!!.picked)
        sale.pickValues("basic", "deep")
        assertEquals("another value of the same option changes the pick", listOf("deep", null), sale.state.value.variantSheet!!.picked)
        sale.pickValues("white")

        assertEquals(listOf("Shoe Cleaning, Basic, White" to 1L, "Shoe Cleaning, Deep, White" to 1L), sale.sold)
    }

    @Test
    fun f025_as2_4_closing_without_a_full_pick_adds_nothing() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        sale.add("shoes", "deep")

        sale.variants.close()

        assertNull(sale.state.value.variantSheet)
        assertEquals(emptyList<Pair<String, Long>>(), sale.sold)
    }

    @Test
    fun f025_as2_5_the_same_variant_again_counts_one_more_and_another_has_its_own_line() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        sale.add("spray", "s200")
        sale.add("spray", "s200")
        sale.add("spray", "s100")

        assertEquals(listOf("Linen Spray, 200 ml" to 2L, "Linen Spray, 100 ml" to 1L), sale.sold)
        sale.oneMore(sale.line("spray100"))
        sale.oneLess(sale.line("spray200"))
        assertEquals("without asking", listOf("Linen Spray, 200 ml" to 1L, "Linen Spray, 100 ml" to 2L), sale.sold)
        assertNull(sale.state.value.variantSheet)
    }

    @Test
    fun f025_as2_6_another_value_changes_the_line_and_keeps_its_number() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        sale.add("spray", "s200")
        sale.oneMore(sale.line("spray200"))
        sale.variants.change(sale.line("spray200"))
        assertEquals("opens with the present pick", listOf("s200"), sale.state.value.variantSheet!!.picked)

        sale.pickValues("s100")

        assertEquals(listOf("Linen Spray, 100 ml" to 2L), sale.sold)
        assertEquals(24_000, sale.state.value.totalMinor)
        assertEquals("the attendant's own change", emptyList<PackageChange>(), sale.state.value.lines.single().changes)
        assertNull(sale.state.value.variantSheet)
    }

    @Test
    fun f025_as2_6_with_two_options_the_change_waits_for_done() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        sale.add("shoes", "basic", "white")
        sale.variants.change(sale.line("basicwhite"))
        sale.pickValues("deep", "colored")
        assertEquals("not yet", listOf("Shoe Cleaning, Basic, White" to 1L), sale.sold)
        assertEquals(34_900L, sale.state.value.variantSheet!!.pickedVariant?.priceMinor)
        sale.variants.close()
        assertEquals("closed without Done", listOf("Shoe Cleaning, Basic, White" to 1L), sale.sold)

        sale.variants.change(sale.line("basicwhite"))
        sale.pickValues("deep", "colored")
        sale.variants.done()

        assertEquals(listOf("Shoe Cleaning, Deep, Colored" to 1L), sale.sold)
        assertNull(sale.state.value.variantSheet)
    }

    @Test
    fun f025_as2_6_a_second_tap_lets_go_of_a_value() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        sale.add("shoes", "deep", "colored")
        sale.variants.change(sale.line("deepcolored"))
        sale.pickValues("premium")
        assertEquals("not with Colored", listOf("deep", "colored"), sale.state.value.variantSheet!!.picked)

        sale.pickValues("colored")
        sale.variants.done()
        assertEquals("no variant yet", listOf("deep", null), sale.state.value.variantSheet!!.picked)
        sale.pickValues("premium", "white")
        sale.variants.done()

        assertEquals(listOf("Shoe Cleaning, Premium, White" to 1L), sale.sold)
    }

    @Test
    fun f025_as2_6_changed_to_one_that_has_a_line_they_become_one() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        sale.add("spray", "s100")
        sale.add("spray", "s200")

        sale.variants.change(sale.line("spray200"))
        sale.pickValues("s100")

        assertEquals(listOf("Linen Spray, 100 ml" to 2L), sale.sold)
    }

    @Test
    fun f025_as2_6_a_line_with_an_add_on_stays_on_its_own() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        sale.add("shoes", "basic", "white")
        sale.add("shoes", "deep", "white")
        sale.takeOnTop("deepwhite", "sole")

        sale.change("deepwhite", "basic")
        assertEquals(listOf("Shoe Cleaning, Basic, White" to 1L, "Shoe Cleaning, Basic, White" to 1L), sale.sold)
        assertEquals(listOf(0, 1), sale.state.value.lines.map { it.addOns.rows })

        val (first, second) = sale.state.value.lines
        sale.oneMore(second)
        assertEquals("each has its own plus", listOf(1L, 2L), sale.state.value.lines.map { it.quantity })
        sale.remove(first)
        assertEquals(listOf(second.id), sale.state.value.lines.map { it.id })
    }

    @Test
    fun f025_as2_6_a_line_with_a_photo_stays_on_its_own_and_keeps_it() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.WITH_PHOTOS)
        sale.add("shoes", "deep", "white")
        sale.photos.taken(byteArrayOf(1))
        sale.photos.goOn()
        sale.add("shoes", "basic", "white")
        sale.photos.back()

        sale.change("deepwhite", "basic")

        assertEquals(listOf("Shoe Cleaning, Basic, White" to 1L, "Shoe Cleaning, Basic, White" to 1L), sale.sold)
        assertEquals(1, sale.state.value.lines.first().singleItems.single().photos.taken.size)
        assertNull("nothing is lost", sale.state.value.erasing)
    }

    @Test
    fun f025_as2_9_a_variant_that_has_run_out_is_named_and_cannot_be_picked() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        repeat(3) { sale.add("spray", "s200") }
        sale.variants.open("spray")

        assertEquals(listOf(false, true, false), sale.tiles.map { it.short })
        assertEquals(WhyNot.NoneOnHand, sale.tiles[2].of.why)
        sale.pickValues("s200", "s500")

        assertEquals(listOf("Linen Spray, 200 ml" to 3L), sale.sold)
        assertNotNull("it stays open", sale.state.value.variantSheet)
    }

    @Test
    fun f025_as2_9_a_line_changes_only_to_one_that_there_is_enough_of() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        repeat(4) { sale.add("spray", "s100") }
        sale.variants.change(sale.line("spray100"))

        assertEquals(listOf(false, true, false), sale.tiles.map { it.short })
        sale.pickValues("s200")

        assertEquals(listOf("Linen Spray, 100 ml" to 4L), sale.sold)
    }

    @Test
    fun f025_as2_11_a_new_price_is_shown_and_nothing_was_recorded() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        sale.add("spray", "s200")

        sale.refusedWith(VariantShop.DEARER)

        assertEquals(listOf(PackageChange.Price(22_000, 20_000)), sale.state.value.lines.single().changes)
        assertEquals(22_000, sale.state.value.totalMinor)
        assertTrue("a second Confirm agrees with it", sale.state.value.canConfirm)
        assertNull(sale.state.value.recorded)
    }

    @Test
    fun f025_as2_11_a_variant_that_is_no_longer_sold_must_go_or_change() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        sale.add("spray", "s200")

        sale.refusedWith(VariantShop.WITHOUT_200)

        val line = sale.state.value.lines.single()
        assertEquals(listOf(PackageChange.NoLongerSold), line.changes)
        assertFalse(sale.state.value.canConfirm)
        assertFalse(sale.state.value.hasOneMoreOf(line))
        sale.variants.change(line)
        sale.pickValues("s100")
        assertEquals(listOf("Linen Spray, 100 ml" to 1L), sale.sold)
        assertEquals(emptyList<PackageChange>(), sale.state.value.lines.single().changes)
        assertTrue(sale.state.value.canConfirm)
    }

    @Test
    fun f025_as2_11_an_item_that_is_no_longer_sold_must_be_taken_off() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.PLAIN)
        sale.tap("spray100")
        sale.tap("iron")

        shop.pricesAre(VariantShop.WITHOUT_200.replace("\"id\":\"iron\"", "\"id\":\"press\""))

        sale.state.first { it.lines.last().changes == listOf(PackageChange.NoLongerSold) }
        assertFalse(sale.state.value.canConfirm)
    }

    @Test
    fun f025_as2_11_an_item_that_now_comes_in_variants_asks_for_one() = runTest(timeout = 20.seconds) {
        for (before in listOf(VariantShop.PLAIN, VariantShop.PLAIN_THEN_DROPPED)) {
            val shop = TestShop(folder.newFolder())
            val sale = shop.selling(before)
            sale.tap(sale.state.value.items.first { it.name == "Linen Spray" })
            sale.oneMore(sale.state.value.lines.single())

            repeat(2) {
                shop.pricesAre(if (it == 0) VariantShop.CATALOGUE else VariantShop.DEARER)
                sale.state.first { state -> state.lines.single().changes == listOf(PackageChange.NowInVariants("spray")) }
            }

            val line = sale.state.value.lines.single()
            assertEquals("Linen Spray" to "", line.name to line.values)
            assertFalse(sale.state.value.canConfirm)
            sale.variants.change(line)
            assertEquals("nothing is picked", listOf(null), sale.state.value.variantSheet!!.picked)
            sale.pickValues("s200")
            assertEquals(listOf("Linen Spray, 200 ml" to 2L), sale.sold)
            assertEquals(44_000, sale.state.value.totalMinor)
            assertTrue(sale.state.value.canConfirm)
            shop.close()
        }
    }

    @Test
    fun f025_as2_11_a_tap_never_goes_to_a_line_that_waits_for_its_variant() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.PLAIN)
        sale.tap(sale.state.value.items.first { it.name == "Linen Spray" })
        shop.pricesAre(VariantShop.CATALOGUE)
        sale.state.first { state -> state.lines.single().changes == listOf(PackageChange.NowInVariants("spray")) }

        sale.add("spray", "s100")
        assertEquals(listOf("" to 1L, "100 ml" to 1L), sale.state.value.lines.map { it.values to it.quantity })
        sale.add("spray", "s200")
        sale.variants.change(sale.line("spray200"))
        sale.pickValues("s100")

        assertEquals(listOf("" to 1L, "100 ml" to 2L), sale.state.value.lines.map { it.values to it.quantity })
    }

    @Test
    fun f025_as2_13_only_what_goes_with_the_first_pick_can_be_tapped() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        sale.add("shoes", "premium")

        assertEquals(WhyNot.NotWith(listOf("Premium")), sale.state.value.variantSheet!!.options[1][1].of.why)
        sale.pickValues("colored")
        assertEquals(emptyList<Pair<String, Long>>(), sale.sold)
        sale.pickValues("white")
        assertEquals(listOf("Shoe Cleaning, Premium, White" to 1L), sale.sold)
    }

    @Test
    fun f025_as2_14_one_colored_and_two_white_pairs_are_two_lines() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)

        sale.add("shoes", "deep", "white")
        sale.add("shoes", "deep", "colored")
        sale.add("shoes", "deep", "white")

        assertEquals(listOf("Shoe Cleaning, Deep, White" to 2L, "Shoe Cleaning, Deep, Colored" to 1L), sale.sold)
        assertEquals(2 * 29_900L + 34_900, sale.state.value.totalMinor)
    }

    @Test
    fun f024_as2_18_an_add_on_that_is_not_for_the_variant_says_so() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        sale.add("shoes", "premium", "white")

        val addOns = sale.state.value.lines.single().addOns

        assertEquals(listOf("Sole Unyellowing"), addOns.offered.map { it.name })
        assertEquals(listOf("Water Repellent" to listOf("Premium")), addOns.refused.map { it.item.name to it.values })
    }

    @Test
    fun f024_as2_19_what_comes_off_is_named_before_it_does() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(VariantShop.CATALOGUE)
        sale.add("shoes", "deep", "white")
        sale.takeOnTop("deepwhite", "sole", "water")

        sale.change("deepwhite", "premium")
        assertEquals(listOf(ComesOff("Water Repellent", listOf("Premium"))), sale.state.value.erasing?.comingOff)
        assertEquals("not yet", listOf("Shoe Cleaning, Deep, White" to 1L), sale.sold)
        sale.keepPhotos()
        assertEquals(setOf("sole", "water"), sale.takenByEach.single().keys)
        assertEquals(listOf("Shoe Cleaning, Deep, White" to 1L), sale.sold)

        sale.change("deepwhite", "premium")
        sale.erasePhotos()

        assertEquals(listOf("Shoe Cleaning, Premium, White" to 1L), sale.sold)
        assertEquals(listOf(mapOf("sole" to 1L)), sale.takenByEach)
        assertEquals("said once is enough", emptyList<PackageChange>(), sale.state.value.lines.single().changes)
        assertNull(sale.state.value.erasing)
    }

    private val SaleViewModel.tiles: List<VariantTile> get() = state.value.variantSheet!!.options.single()

    private fun SaleViewModel.line(itemId: String) = state.value.lines.first { it.item.id == itemId }

    private fun SaleViewModel.takeOnTop(itemId: String, vararg ids: String) {
        addOns.open(PhotoPlace(line(itemId).id))
        ids.forEach(addOns::tap)
        addOns.close()
    }

    private fun SaleViewModel.change(itemId: String, valueId: String) {
        variants.change(line(itemId))
        pickValues(valueId)
        variants.done()
    }

    private suspend fun SaleViewModel.refusedWith(catalogue: String) {
        shop.answerRecords("""{"message":"Prices changed.","code":"price_changed"}""", outcome = "refused")
        shop.server.enqueue(apiResponse(200, catalogue))
        confirm()
        state.first { it.banner == Status.PricesChanged && !it.busy }
    }
}
