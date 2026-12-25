package app.wattlark.attendant.sale

import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.record
import app.wattlark.attendant.ui.components.Status
import app.wattlark.attendant.ui.sale.SaleProblem
import app.wattlark.attendant.ui.sale.SaleViewModel
import java.io.File
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.jsonObject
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

/** Photos of services in the sale on screen, from the tap on an item to Confirm (021 US2). */
@OptIn(ExperimentalCoroutinesApi::class)
class SalePhotosTest {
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
    fun f021_as2_1_confirm_says_which_item_needs_a_photo_and_leads_to_it() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("ironing")
        sale.tap("shoes")
        assertEquals("the camera is for it", "Shoe cleaning", sale.camera?.label)
        sale.photos.back()
        assertNull(sale.camera)
        val place = sale.items().single().place

        repeat(2) {
            sale.confirm()

            val problem = sale.state.value.problem as SaleProblem.PhotoNeeded
            assertEquals("Shoe cleaning" to place, problem.item to problem.place)
            assertFalse(sale.state.value.busy)
        }
        assertTrue(shop.records.records.first().isEmpty())

        sale.photos.open(place)
        sale.take("shoe")
        assertNull("it is no longer missing", sale.state.value.problem)
        sale.photos.goOn()
        assertNull(sale.state.value.lack)
    }

    @Test
    fun f021_as2_1_confirm_says_the_number_of_the_item_and_leads_to_it() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.sell("shoes", "Ana's")
        repeat(2) {
            sale.tap("shoes")
            sale.photos.back()
        }

        sale.confirm()

        val problem = sale.state.value.problem as SaleProblem.PhotoNeeded
        assertEquals("Shoe cleaning 2" to 2, problem.item to problem.place.piece)
        sale.photos.open(problem.place)
        sale.take("Ben's")
        sale.photos.goOn()
        sale.confirm()
        assertEquals("Shoe cleaning 3", sale.state.value.photoNeeded?.item)
    }

    @Test
    fun f021_as2_1_what_a_removed_line_lacked_is_not_said_of_the_next() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("shoes")
        sale.photos.back()
        sale.confirm()
        assertTrue(sale.state.value.problem is SaleProblem.PhotoNeeded)

        sale.remove(sale.state.value.lines.single())
        sale.tap("shoes")
        sale.photos.back()

        assertNull(sale.state.value.photoNeeded)
    }

    @Test
    fun f021_as2_1_the_photo_comes_before_the_name() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("suit")
        sale.photos.back()

        sale.confirm()
        assertTrue(sale.state.value.problem is SaleProblem.PhotoNeeded)

        sale.photos.open(sale.items().single().place)
        sale.take("suit")
        sale.photos.goOn()
        sale.confirm()
        assertTrue(sale.state.value.problem is SaleProblem.NameNeeded)
    }

    @Test
    fun f021_as2_1_a_required_photo_is_taken_before_the_customer_pays_by_a_method() = runTest(timeout = 20.seconds) {
        shop.methods = METHODS
        val sale = shop.selling(SERVICES)
        sale.state.first { it.payment.hasChoice }
        sale.tap("shoes")
        sale.photos.back()

        sale.payBy("card")

        assertTrue(sale.state.value.problem is SaleProblem.PhotoNeeded)
        assertTrue(sale.state.value.payment.isCash)
    }

    @Test
    fun f021_as2_1_a_required_photo_is_not_skipped() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("shoes")

        sale.photos.goOn()

        assertNotNull("only Back or the reason lead out", sale.camera)
    }

    @Test
    fun f021_as2_1_a_package_asks_for_each_item_in_it_that_needs_one() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("care")

        assertEquals("Shoe cleaning, Full care" to 1, sale.camera?.run { label to place.part })
        assertTrue("the bag follows", sale.state.value.photographing!!.next.isNotEmpty())
        sale.take("shoe")
        sale.photos.goOn()
        assertEquals("Bag cleaning, Full care" to 2, sale.camera?.run { label to place.part })
        assertTrue("it is the last", sale.state.value.photographing!!.next.isEmpty())
        sale.photos.goOn()
        assertNull(sale.camera)

        assertEquals(listOf(listOf("shoe"), emptyList()), sale.items().map { it.pictures })
        assertNull("the bag's photo is optional", sale.state.value.lack)
    }

    @Test
    fun f021_as2_1_what_is_missing_in_a_package_leads_to_that_item() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("care")
        sale.photos.back()
        assertNull("Back leaves the rest too", sale.camera)

        sale.confirm()

        val problem = sale.state.value.problem as SaleProblem.PhotoNeeded
        assertEquals("Shoe cleaning, Full care" to 1, problem.item to problem.place.part)
    }

    @Test
    fun f021_as2_2_one_tap_skips_and_the_next_tap_on_the_item_joins_that_line() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("bag")
        sale.photos.goOn()
        assertNull(sale.camera)

        sale.tap("bag")
        assertNotNull("it is asked again", sale.camera)
        sale.photos.goOn()

        assertEquals(2L, sale.state.value.lines.single().quantity)
        assertNull(sale.state.value.lack)
    }

    @Test
    fun f021_as2_3_an_item_that_asks_nothing_takes_no_more_taps() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)

        repeat(2) { sale.tap("ironing") }

        assertNull(sale.camera)
        assertEquals(2L, sale.state.value.lines.single().quantity)
        assertTrue(sale.state.value.canConfirm)
    }

    @Test
    fun f021_as2_4_take_look_remove_and_take_again() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("shoes")
        val place = sale.camera!!.place
        listOf("left", "right", "sole").forEach { sale.take(it) }
        assertEquals(listOf("left", "right", "sole"), sale.camera!!.pictures)
        sale.photos.goOn()

        sale.photos.remove(place, sale.photo("sole"))
        assertEquals(listOf("left", "right"), sale.pictures())

        sale.photos.again(place, sale.photo("left"))
        assertEquals("it stays until the new one is there", listOf("left", "right"), sale.camera!!.pictures)
        sale.take("left, sharper")
        sale.photos.goOn()
        assertEquals(listOf("left, sharper", "right"), sale.pictures())
    }

    @Test
    fun f021_as2_4_five_photos_of_an_item_at_most() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("shoes")

        repeat(5) {
            assertTrue(sale.state.value.canTakePhoto)
            sale.take("$it")
        }
        assertFalse(sale.state.value.canTakePhoto)
        sale.take("one more")
        assertEquals(5, sale.camera!!.photos.taken.size)

        sale.photos.again(sale.camera!!.place, sale.photo("4"))
        assertTrue("one of them can still be taken again", sale.state.value.canTakePhoto)
    }

    @Test
    fun f021_as2_4_a_sale_has_no_limit_of_its_own() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)

        repeat(6) { item -> sale.sell("shoes", *Array(5) { "$it of $item" }) }

        assertEquals(30, sale.state.value.servicePhotos.size)
        assertEquals(List(6) { 5 }, sale.items().map { it.photos.taken.size })
        assertNull(sale.state.value.lack)
    }

    @Test
    fun f021_as2_5_a_tap_on_the_item_and_more_on_its_line_do_the_same() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.sell("shoes", "Ana's")

        sale.tap("shoes")
        assertEquals("Shoe cleaning 2", sale.camera?.label)
        sale.take("Ben's")
        sale.photos.goOn()
        sale.oneMore(sale.line())
        assertEquals("Shoe cleaning 3", sale.camera?.label)
        sale.take("Carl's")
        sale.photos.goOn()

        assertEquals(3L, sale.line().quantity)
        assertEquals(listOf(listOf("Ana's"), listOf("Ben's"), listOf("Carl's")), sale.items().map { it.pictures })
    }

    @Test
    fun f021_as2_5_more_under_the_open_camera_counts_nothing() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.sell("shoes", "Ana's")

        repeat(2) { sale.oneMore(sale.line()) }

        assertEquals("one touch, one more", 2L, sale.line().quantity)
    }

    @Test
    fun f021_as2_10_two_quick_taps_take_off_no_more_than_there_is() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.sell("shoes", "left")
        sale.sell("shoes", "right")
        val before = sale.line()
        val second = sale.items().last().place

        repeat(2) { sale.takeOff(second) }
        assertEquals(listOf(listOf("left")), sale.items().map { it.pictures })

        sale.sell("shoes", "sole")
        repeat(2) { sale.oneLess(before) }
        assertEquals("both taps count", emptyList<DraftLine>(), sale.state.value.lines)
    }

    @Test
    fun f021_as2_10_the_second_goes_and_comes_back_with_its_photos() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        listOf("Ana's", "Ben's", "Carl's").forEach { sale.sell("shoes", it) }

        sale.takeOff(sale.items()[1].place)

        assertEquals(2L, sale.line().quantity)
        assertEquals("the gap is closed", listOf("Shoe cleaning 1" to listOf("Ana's"), "Shoe cleaning 2" to listOf("Carl's")), sale.items().map { it.label to it.pictures })
        assertEquals("Shoe cleaning 2", sale.state.value.removed?.name)

        sale.undoRemove()
        assertEquals(listOf(listOf("Ana's"), listOf("Ben's"), listOf("Carl's")), sale.items().map { it.pictures })
        assertNull(sale.state.value.removed)
    }

    @Test
    fun f021_as2_10_one_less_takes_the_last() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        listOf("Ana's", "Ben's").forEach { sale.sell("shoes", it) }

        sale.oneLess(sale.line())
        assertEquals("Shoe cleaning 2", sale.state.value.removed?.name)
        assertEquals(listOf("Shoe cleaning" to listOf("Ana's")), sale.items().map { it.label to it.pictures })

        sale.undoRemove()
        assertEquals(listOf("Ana's", "Ben's"), sale.pictures())

        repeat(2) { sale.oneLess(sale.line()) }
        assertEquals("the line itself", "Shoe cleaning", sale.state.value.removed?.name)
        assertEquals(emptyList<Any>(), sale.state.value.lines)
        sale.undoRemove()
        assertEquals(listOf("Ana's"), sale.pictures())
    }

    @Test
    fun f021_as2_10_undo_never_takes_a_newer_photo_with_it() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        listOf("Ana's", "Ben's").forEach { sale.sell("shoes", it) }
        sale.oneLess(sale.line())

        sale.photos.open(sale.items().single().place)
        assertNull(sale.state.value.removed)
        sale.take("Ana's, the sole")
        sale.photos.goOn()
        sale.undoRemove()

        assertEquals(listOf("Ana's", "Ana's, the sole"), sale.pictures())
    }

    @Test
    fun f021_as2_10_less_of_an_item_that_asks_nothing_says_nothing() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        repeat(2) { sale.tap("ironing") }

        sale.oneLess(sale.line())

        assertEquals(1L, sale.line().quantity)
        assertNull(sale.state.value.removed)
    }

    @Test
    fun f021_as2_11_a_package_asks_for_one_after_the_other_and_the_next_goes_on_counting() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.sell("riders", "one")
        assertEquals("Helmet cleaning 2, Rider set", sale.camera?.label)
        sale.take("two")
        sale.photos.goOn()
        assertNull(sale.camera)

        sale.oneMore(sale.line())
        assertEquals("Helmet cleaning 3, Rider set", sale.camera?.label)
        sale.take("three")
        sale.photos.goOn()
        sale.photos.back()

        sale.confirm()
        assertEquals("Helmet cleaning 4, Rider set", sale.state.value.photoNeeded?.item)
        assertEquals(2L, sale.line().quantity)
        assertEquals(listOf("one", "two", "three"), sale.pictures())
    }

    @Test
    fun f021_as2_11_one_package_less_takes_all_of_its_items() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        repeat(2) { set ->
            sale.sell("riders", "first of $set")
            sale.take("second of $set")
            sale.photos.goOn()
        }

        sale.oneLess(sale.line())

        assertEquals("Rider set", sale.state.value.removed?.name)
        assertEquals(listOf("first of 0", "second of 0"), sale.pictures())
        sale.undoRemove()
        assertEquals(4, sale.items().count { it.photos.taken.size == 1 })
    }

    @Test
    fun f021_as2_11_fewer_in_the_package_leave_no_photo_without_an_item() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.sell("riders", "one")
        sale.take("two")
        sale.photos.goOn()

        shop.pricesAre(SERVICES.replace(""""quantity":2""", """"quantity":1"""))
        sale.state.first { it.item("riders").parts.single().quantity == 1L }

        assertEquals(listOf("one"), sale.pictures())
    }

    @Test
    fun f021_as2_5_other_prices_change_nothing_under_the_camera_and_keep_the_photos() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("care")
        sale.take("shoe")

        shop.pricesAre(SERVICES.replace("30000", "31000"))
        sale.state.first { it.item("care").priceMinor == 31_000L }
        assertEquals(30_000L, sale.state.value.totalMinor)
        sale.photos.goOn()
        sale.photos.goOn()

        assertEquals(31_000L, sale.state.value.totalMinor)
        assertEquals(Status.PricesChanged, sale.state.value.banner)
        assertEquals(listOf("shoe"), sale.pictures())
    }

    @Test
    fun f021_as2_5_another_product_of_a_choice_has_other_photos() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("choice")
        sale.take("shoe")
        sale.photos.goOn()

        sale.pick(sale.line(), "Cleaning", "bag")

        assertEquals(emptyList<String>(), sale.pictures())
    }

    @Test
    fun f021_as2_6_nothing_is_left_after_removing_the_line() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("shoes")
        sale.take("shoe")
        sale.photos.goOn()

        sale.remove(sale.state.value.lines.single())
        assertEquals(emptyList<Any>(), sale.state.value.servicePhotos)
        sale.undoRemove()
        assertEquals("Undo brings them back", listOf("shoe"), sale.pictures())

        sale.remove(sale.state.value.lines.single())
        sale.forgetRemoved()
        assertNull(sale.state.value.removed)
        assertEquals("only Confirm writes files", emptyList<String>(), files())
        assertEquals(0, shop.container.photosWaiting.first())
    }

    @Test
    fun f021_as2_8_the_sale_goes_on_without_a_camera_and_says_why() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("shoes")

        sale.photos.cameraDoesNotWork()

        assertNull(sale.camera)
        assertNull(sale.state.value.lack)
        assertSends(sale, """[{"item_id":"shoes","quantity":1,"shown_minor":25000,"asks_photo":"required","no_photo":"camera"}]""")
    }

    @Test
    fun f021_as2_8_the_reason_goes_when_a_photo_is_taken_after_all() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("shoes")
        val place = sale.camera!!.place
        sale.photos.cameraDoesNotWork()

        sale.photos.open(place)
        sale.take("shoe")
        sale.photos.goOn()

        assertNull(sale.items().single().noPhoto)
    }

    @Test
    fun f021_as2_8_the_reason_is_said_once_for_all_of_the_item() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("riders")
        sale.take("one")
        sale.photos.goOn()
        sale.photos.cameraDoesNotWork()
        sale.oneMore(sale.line())

        sale.photos.cameraDoesNotWork()

        assertNull("not asked again for the fourth", sale.camera)
        assertNull(sale.state.value.lack)
        val photo = sale.state.value.servicePhotos.single().sha256
        assertSends(
            sale,
            """[{"item_id":"riders","quantity":2,"shown_minor":24300,"parts":[{"item_id":"helmet","quantity":2,"asks_photo":"required",
                "photos":[{"piece":1,"sha256":"$photo","before_ms":0}],"no_photo":"camera"}]}]""",
        )
    }

    @Test
    fun f021_as2_8_the_reason_is_not_sent_when_each_that_is_left_has_a_photo() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.sell("shoes", "shoe")
        sale.tap("shoes")
        sale.photos.cameraDoesNotWork()

        sale.takeOff(sale.items().last().place)

        val photo = sale.state.value.servicePhotos.single().sha256
        assertSends(
            sale,
            """[{"item_id":"shoes","quantity":1,"shown_minor":25000,"asks_photo":"required","photos":[{"piece":1,"sha256":"$photo","before_ms":0}]}]""",
        )
    }

    @Test
    fun f021_as2_8_an_optional_photo_needs_no_reason() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("bag")

        sale.photos.cameraDoesNotWork()

        assertNull(sale.items().single().noPhoto)
    }

    @Test
    fun f021_as2_7_the_record_names_the_photos_on_the_line_or_on_the_part_of_a_package() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        sale.tap("shoes")
        sale.take("shoe")
        shop.tablet.elapsed += 3_000
        sale.photos.goOn()
        sale.tap("care")
        sale.take("another shoe")
        shop.tablet.elapsed += 2_000
        repeat(2) { sale.photos.goOn() }
        val (shoe, another) = sale.state.value.servicePhotos.map { it.sha256 }

        assertSends(
            sale,
            """[{"item_id":"shoes","quantity":1,"shown_minor":25000,"asks_photo":"required","photos":[{"piece":1,"sha256":"$shoe","before_ms":5000}]},
                {"item_id":"care","quantity":1,"shown_minor":30000,"parts":[{"item_id":"ironing","quantity":1},
                    {"item_id":"shoes","quantity":1,"asks_photo":"required","photos":[{"piece":1,"sha256":"$another","before_ms":2000}]},
                    {"item_id":"bag","quantity":1,"asks_photo":"optional"}]}]""",
        )
        assertEquals("written before the record", 2, files().size)
    }

    @Test
    fun f021_as2_7_a_full_tablet_says_that_the_photos_are_not_there() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        shop.server.close()
        File(folder.root, "service-photos").writeText("in the way")
        sale.tap("shoes")
        sale.take("shoe")
        sale.photos.goOn()

        sale.confirm()

        assertTrue(sale.state.first { it.recorded != null }.recorded!!.servicePhotosLost)
    }

    @Test
    fun f021_as2_6_the_next_sale_starts_without_photos() = runTest(timeout = 20.seconds) {
        val sale = shop.selling(SERVICES)
        shop.server.close()
        sale.tap("shoes")
        sale.take("shoe")
        sale.photos.goOn()
        sale.confirm()
        sale.state.first { it.recorded != null }

        sale.tap("shoes")

        assertEquals(emptyList<Any>(), sale.state.value.servicePhotos)
    }

    private suspend fun assertSends(sale: SaleViewModel, lines: String) {
        shop.answerRecords("""{"id":"sale1","ts_ms":1765800000000,"payment":"cash","total_minor":1,"state":"recorded","lines":[],"on_hand":{}}""")
        sale.confirm()
        sale.state.first { it.recorded != null }
        assertEquals(ApiJson.decodeFromString<JsonElement>(lines), shop.taken("/records").record()["data"]!!.jsonObject["lines"])
    }

    private fun files() = File(folder.root, "service-photos").list().orEmpty().toList()

    private val SaleViewModel.camera: SingleItem? get() = state.value.photographed

    private fun SaleViewModel.line() = state.value.lines.single()

    private fun SaleViewModel.items() = state.value.lines.flatMap { it.singleItems }

    /** One more, with these photos. */
    private fun SaleViewModel.sell(id: String, vararg pictures: String) {
        tap(id)
        pictures.forEach { take(it) }
        photos.goOn()
    }

    private fun SaleViewModel.take(what: String) = photos.taken(what.toByteArray())

    private fun SaleViewModel.photo(what: String) = state.value.servicePhotos.first { it.jpeg.decodeToString() == what }

    private fun SaleViewModel.pictures() = state.value.servicePhotos.map { it.jpeg.decodeToString() }

    private val SingleItem.pictures get() = photos.taken.map { it.jpeg.decodeToString() }

    private companion object {
        const val METHODS = """{"revision":2,"methods":[{"id":"card","version_id":"v2","name":"Card","asks_reference":false}]}"""
        const val SERVICES = """{"items":[
            {"id":"care","name":"Full care","kind":"package","price_minor":30000,"parts":[
                {"quantity":1,"name":null,"items":["ironing"],"usual":"ironing"},
                {"quantity":1,"name":null,"items":["shoes"],"usual":"shoes"},
                {"quantity":1,"name":null,"items":["bag"],"usual":"bag"}]},
            {"id":"choice","name":"Any cleaning","kind":"package","price_minor":20000,"parts":[
                {"quantity":1,"name":"Cleaning","items":["shoes","bag"],"usual":"shoes"}]},
            {"id":"shoes","name":"Shoe cleaning","kind":"service","price_minor":25000,"asks_photo":"required"},
            {"id":"bag","name":"Bag cleaning","kind":"service","price_minor":15000,"asks_photo":"optional"},
            {"id":"riders","name":"Rider set","kind":"package","price_minor":24300,"parts":[
                {"quantity":2,"name":null,"items":["helmet"],"usual":"helmet"}]},
            {"id":"helmet","name":"Helmet cleaning","kind":"service","price_minor":13500,"asks_photo":"required"},
            {"id":"suit","name":"Suit","kind":"service","price_minor":35000,"asks_photo":"required","asks_name":"required"},
            {"id":"ironing","name":"Ironing","kind":"service","price_minor":5000}
        ],"machines":[]}"""
    }
}
