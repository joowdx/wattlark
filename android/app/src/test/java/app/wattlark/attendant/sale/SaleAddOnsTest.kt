package app.wattlark.attendant.sale

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.ui.components.Status
import app.wattlark.attendant.ui.sale.SaleProblem
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** Selling a service with something on top (024 US2). */
class SaleAddOnsTest {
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
    fun f024_as2_1_an_item_with_add_ons_is_added_at_once_with_none() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)

        sale.tap("deep")

        val state = sale.state.value
        assertEquals(29_900, state.totalMinor)
        assertEquals(listOf("Sole Unyellowing", "New laces", "Water Repellent", "Rush Service"), state.lines.single().addOns.offered.map { it.name })
        assertEquals("one row, with nothing taken", listOf(emptyMap<String, Long>()), sale.takenByEach)
        assertNull(state.photographing)
        assertTrue(state.canConfirm)
        assertNull(state.lack)
    }

    @Test
    fun f024_as2_3_one_only_goes_off_with_a_second_tap_and_others_have_more_and_less() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)
        sale.tap("deep")
        sale.openAddOns()

        sale.addOns.tap("sole")
        sale.addOns.tap("laces")
        sale.addOns.more("laces")
        assertEquals(listOf(mapOf("sole" to 1L, "laces" to 2L)), sale.takenByEach)
        assertEquals(29_900L + 15_000 + 2 * 8_000, sale.state.value.totalMinor)

        sale.addOns.tap("sole")
        sale.addOns.tap("laces")
        assertEquals("a tap leaves what can be more", listOf(mapOf("laces" to 2L)), sale.takenByEach)
        repeat(2) { sale.addOns.less("laces") }
        assertEquals(listOf(emptyMap<String, Long>()), sale.takenByEach)
    }

    @Test
    fun f024_as2_5_only_the_single_item_that_is_open_gets_it() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)
        repeat(2) { sale.tap("deep") }

        sale.openAddOns(piece = 2)
        sale.addOns.tap("sole")
        assertEquals(listOf(emptyMap(), mapOf("sole" to 1L)), sale.takenByEach)

        sale.addOns.lookAt(null)
        sale.addOns.tap("sole")
        assertEquals("all have it", listOf(mapOf("sole" to 1L), mapOf("sole" to 1L)), sale.takenByEach)
    }

    @Test
    fun f024_as2_6_a_removed_one_takes_its_add_ons_and_photos_and_undo_brings_them_back() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)
        repeat(3) { sale.tap("deep") }
        sale.openAddOns(piece = 2)
        sale.addOns.tap("water")
        sale.addOns.lookAt(3)
        sale.addOns.tap("sole")
        sale.photograph(piece = 2)
        val before = sale.takenByEach to sale.photosOfEach

        sale.takeOff(PhotoPlace(sale.state.value.lines.single().id, piece = 2))
        assertEquals(listOf(emptyMap(), mapOf("sole" to 1L)) to listOf(emptyList<Any>(), emptyList()), sale.takenByEach to sale.photosOfEach)
        assertEquals("Deep Cleaning 2", sale.state.value.removed?.name)

        sale.undoRemove()
        assertEquals(before, sale.takenByEach to sale.photosOfEach)
    }

    @Test
    fun f024_as2_6_less_takes_the_last_one_with_its_add_ons() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)
        repeat(3) { sale.tap("deep") }
        sale.oneLess(sale.state.value.lines.single())
        assertNull("it had nothing to bring back", sale.state.value.removed)
        sale.openAddOns(piece = 2)
        sale.addOns.tap("sole")

        sale.oneLess(sale.state.value.lines.single())
        assertEquals(29_900, sale.state.value.totalMinor)
        assertEquals("Deep Cleaning 2", sale.state.value.removed?.name)

        sale.undoRemove()
        assertEquals(listOf(emptyMap(), mapOf("sole" to 1L)), sale.takenByEach)
    }

    @Test
    fun f024_as2_7_the_add_on_of_a_package_is_on_top_of_its_price_and_parts() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)
        sale.tap("care")
        val parts = sale.state.value.lines.single().parts

        sale.openAddOns()
        sale.addOns.tap("sole")

        val line = sale.state.value.lines.single()
        assertEquals(40_000L to 55_000L, line.ownMinor to line.totalMinor)
        assertEquals(parts, line.parts)
    }

    @Test
    fun f024_as2_9_no_more_than_there_are_on_hand() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)
        repeat(2) { sale.tap("deep") }
        sale.openAddOns()
        sale.addOns.tap("laces")
        repeat(4) { sale.addOns.more("laces") }
        assertEquals("three on hand", listOf(mapOf("laces" to 3L), emptyMap()), sale.takenByEach)
        assertEquals(0L, sale.state.value.roomFor(sale.state.value.item("laces")).units)

        sale.addOns.lookAt(null)
        sale.addOns.tap("laces")
        assertEquals("none for the other", listOf(mapOf("laces" to 3L), emptyMap()), sale.takenByEach)
        assertTrue("another Deep Cleaning needs no laces", sale.state.value.hasOneMoreOf(sale.state.value.lines.single()))

        shop.pricesAre(AddOnShop.NO_LACES)
        val short = sale.state.first { it.shortage != null }
        assertEquals(SaleProblem.NotEnough(Shortage("New laces", 0)), short.lack)
    }

    @Test
    fun f024_as2_10_an_add_on_asks_for_its_photo_and_name_as_if_it_were_sold_alone() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)
        repeat(2) { sale.tap("deep") }
        sale.openAddOns(piece = 2)
        assertEquals(Asks.No to false, sale.state.value.run { asksName to makesOrder })

        sale.addOns.tap("water")
        sale.addOns.tap("rush")

        assertEquals(Asks.Required to true, sale.state.value.run { asksName to makesOrder })
        val lack = sale.state.value.lack as SaleProblem.PhotoNeeded
        assertEquals("only the second needs one", "Deep Cleaning 2" to 2, lack.item to lack.place.piece)
        sale.photograph(piece = 2)
        assertTrue(sale.state.value.lack is SaleProblem.NameNeeded)
        sale.nameChanged("Rica")
        assertNull(sale.state.value.lack)
    }

    @Test
    fun f024_a_photo_that_nothing_asks_for_any_more_goes_only_after_a_yes() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)
        sale.tap("deep")
        sale.openAddOns()
        sale.addOns.tap("water")
        sale.photograph()

        sale.addOns.less("water")
        assertEquals(listOf("Deep Cleaning"), sale.state.value.erasing?.items)
        sale.keepPhotos()
        assertEquals(listOf(mapOf("water" to 1L)) to 1, sale.takenByEach to sale.state.value.servicePhotos.size)

        sale.addOns.less("water")
        sale.erasePhotos()
        assertNull(sale.state.value.erasing)
        assertEquals(listOf(emptyMap<String, Long>()), sale.takenByEach)
        sale.addOns.tap("water")
        assertTrue("the photo is gone for good", sale.photosOfEach.single().isEmpty())
    }

    @Test
    fun f024_as2_12_what_the_owner_changed_is_seen_before_the_sale_is_recorded() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)
        sale.tap("deep")
        sale.openAddOns()
        listOf("sole", "laces", "water").forEach(sale.addOns::tap)
        sale.addOns.more("laces")
        sale.photograph()
        shop.answerRecords("""{"message":"Prices changed.","code":"price_changed"}""", outcome = "refused")
        shop.server.enqueue(apiResponse(200, AddOnShop.CHANGED))

        sale.confirm()
        val state = sale.state.first { !it.busy && it.banner == Status.PricesChanged }

        assertNull(state.recorded)
        assertEquals(listOf(mapOf("sole" to 1L, "laces" to 1L)), sale.takenByEach)
        assertEquals(29_900L + 16_000 + 8_000, state.totalMinor)
        assertEquals(
            listOf(PackageChange.AddOnPrice("Sole Unyellowing", 16_000, 15_000), PackageChange.AddOnOnlyOne("New laces"), PackageChange.AddOnGone("Water Repellent")),
            state.lines.single().changes,
        )
        assertTrue("nothing asks for the photo now", state.servicePhotos.isEmpty())
        assertTrue("and it can be recorded again", state.canConfirm && state.lack == null)
    }

    @Test
    fun f024_as2_12_a_change_that_is_taken_back_is_no_longer_said() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)
        sale.tap("deep")
        sale.openAddOns()
        sale.addOns.tap("water")
        shop.pricesAre(AddOnShop.CHANGED)
        assertFalse(sale.state.first { it.banner == Status.PricesChanged }.lines.single().changes.isEmpty())

        shop.pricesAre(AddOnShop.CATALOGUE)
        val state = sale.state.first { it.banner == null }

        assertEquals(emptyList<PackageChange>() to listOf(mapOf("water" to 1L)), state.lines.single().changes to sale.takenByEach)
    }
}
