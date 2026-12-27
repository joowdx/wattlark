package app.wattlark.attendant.sale

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.ui.sale.SaleProblem
import app.wattlark.attendant.ui.sale.SaleViewModel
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

/** A choice between services in a package (024 US4). */
class ServicePicksTest {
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
    fun f024_as4_2_the_usual_service_is_picked_and_one_tap_changes_it_at_the_same_price() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)

        sale.tap("care")
        assertEquals("Fold", sale.finish.item?.name)
        assertEquals(listOf("Fold", "Press"), sale.finish.options.map { it.name })

        sale.finishWith("press")

        assertEquals("Press", sale.finish.item?.name)
        assertEquals(40_000, sale.state.value.totalMinor)
        assertEquals(emptyList<PackageChange>(), sale.line.changes)
    }

    @Test
    fun f024_as4_3_the_picked_service_asks_as_a_fixed_part_does() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)
        sale.tap("care")
        sale.photos.back()

        val fold = sale.state.value
        assertEquals(Asks.Required, fold.asksName)
        assertTrue("it is tracked", fold.makesOrder)
        assertTrue(fold.lack is SaleProblem.PhotoNeeded)
        sale.photograph(part = FINISH)
        assertTrue(sale.state.value.lack is SaleProblem.NameNeeded)

        sale.finishWith("press")
        sale.erasePhotos()

        val press = sale.state.value
        assertEquals(Asks.No, press.asksName)
        assertFalse(press.makesOrder)
        assertNull(press.lack)
    }

    @Test
    fun f024_as4_3_picking_a_service_that_needs_a_photo_asks_for_it() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE.replace("\"usual\":\"fold\"", "\"usual\":\"press\""))
        sale.tap("care")
        sale.photos.back()
        assertNull(sale.state.value.lack)

        sale.finishWith("fold")

        assertTrue(sale.state.value.lack is SaleProblem.PhotoNeeded)
        assertTrue(sale.state.value.makesOrder)
    }

    @Test
    fun f024_as4_4_a_pick_that_asks_for_no_photo_erases_one_only_after_a_yes() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)
        sale.tap("care")
        sale.photograph(part = FINISH)

        sale.finishWith("press")
        assertEquals(listOf("Fold, Shoe care"), sale.state.value.erasing?.items)
        assertEquals("Fold", sale.finish.item?.name)

        sale.keepPhotos()
        assertNull(sale.state.value.erasing)
        assertEquals("Fold", sale.finish.item?.name)
        assertEquals(1, sale.finish.photos[1].taken.size)

        sale.finishWith("press")
        sale.erasePhotos()
        assertEquals("Press", sale.finish.item?.name)
        assertEquals(0, sale.finish.photos[1].taken.size)
        assertTrue(sale.state.value.servicePhotos.isEmpty())
    }

    /** They belong to the number of the single item, which is still the same pair of shoes. */
    @Test
    fun f024_as4_4_the_photos_stay_with_a_pick_that_asks_for_one_too() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE.replace("\"name\":\"Press\",", "\"name\":\"Press\",\"asks_photo\":\"optional\","))
        sale.tap("care")
        sale.photograph(part = FINISH)

        sale.finishWith("press")

        assertNull(sale.state.value.erasing)
        assertEquals("Press", sale.finish.item?.name)
        assertEquals(1, sale.finish.photos[1].taken.size)
    }

    @Test
    fun f024_as4_4_photos_of_a_picked_service_that_is_gone_are_erased_only_after_a_yes_too() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)
        sale.tap("care")
        sale.photograph(part = FINISH)
        shop.pricesAre(AddOnShop.CATALOGUE.replace("""["fold","press"],"usual":"fold"""", """["press"],"usual":"press""""))
        sale.state.first { it.lines.single().missingPick == "Finish" }

        sale.finishWith("press")
        assertEquals(listOf("Finish, Shoe care"), sale.state.value.erasing?.items)
        sale.keepPhotos()
        assertEquals(1, sale.finish.photos[1].taken.size)

        sale.finishWith("press")
        sale.erasePhotos()
        assertEquals("Press" to 0, sale.finish.run { item?.name to photos[1].taken.size })
    }

    @Test
    fun f024_as4_4_the_reason_for_no_photo_goes_with_the_service_that_needed_one() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(AddOnShop.CATALOGUE)
        sale.tap("care")
        sale.photos.open(PhotoPlace(sale.line.id, FINISH))
        sale.photos.cameraDoesNotWork()

        sale.finishWith("press")

        assertNull("no photo, so no question", sale.state.value.erasing)
        assertNull(sale.finish.photos.noPhoto)
    }

    private val SaleViewModel.line get() = state.value.lines.single()

    private val SaleViewModel.finish get() = line.parts[FINISH]

    private fun SaleViewModel.finishWith(itemId: String) = pick(line, FINISH, itemId)

    private companion object {
        /** Its place among the parts of Shoe care. */
        const val FINISH = 1
    }
}
