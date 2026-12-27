package app.wattlark.attendant.queue

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.ItemPhoto
import app.wattlark.attendant.api.NoPhoto
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.PackageLine
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.SoldAddOn
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.api.SoldPhoto
import app.wattlark.attendant.photos.ServicePhoto
import app.wattlark.attendant.record
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.entry
import app.wattlark.attendant.sale.SoldOne
import app.wattlark.attendant.sale.SoldPlace
import app.wattlark.attendant.ui.queue.OrderPhotoProblem
import app.wattlark.attendant.ui.queue.OrderPhotoProblem.Why
import app.wattlark.attendant.ui.queue.QueueScreenState
import app.wattlark.attendant.ui.queue.QueueSheet
import app.wattlark.attendant.ui.queue.QueueViewModel
import app.wattlark.attendant.washAndDry
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.TestScope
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

/** The photos of an opened order, which can change until its work starts (021 AS4-13 to AS4-16). */
class OrderPhotosTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop
    private lateinit var queue: QueueViewModel

    private val left = ItemPhoto("p1", "left", PhotoState.Here)
    private val right = ItemPhoto("p2", "right", PhotoState.Here)
    private val helmets = SoldItem(ItemKind.Service, "Helmet cleaning", 2, tracked = true, photos = listOf(left, right), line = 1, asksPhoto = Asks.Required)
    private val order = Order("o28", number = 28, name = "Rico", soldMs = 1_000, items = listOf(helmets), machines = emptyList())

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
    }

    @After
    fun tearDown() = shop.close()

    @Test
    fun f021_as4_13_each_photo_taken_is_a_change_of_its_own() = offline {
        photos.take(shown(), one(1))
        listOf("third", "fourth").forEach { photos.taken(it.toByteArray()) }
        assertEquals("Helmet cleaning 1", camera().label)
        assertTrue("nothing until Done", kept().isEmpty())
        shop.tablet.elapsed += 3_000
        photos.goOn()
        settled()

        val made = kept().map { it as Entry.PhotoChanged }
        assertEquals(List(2) { Which(id = "o28") to SoldPlace(1, piece = 1) }, made.map { it.order to it.place })
        assertEquals(listOf(null, null), made.map { it.removes })
        assertEquals("before the change was made", listOf(3_000L, 3_000L), made.map { it.adds?.beforeMs })
        assertEquals(listOf("left", "right") + made.map { it.adds?.sha256 }, one(1).photos.map { it.sha256 })
    }

    @Test
    fun f021_as4_13_the_first_photo_taken_again_comes_in_the_place_of_the_old_one() = offline {
        photos.take(shown(), one(1), replacing = left)
        listOf("new left", "one more").forEach { photos.taken(it.toByteArray()) }
        photos.goOn()
        settled()

        val made = kept().map { it as Entry.PhotoChanged }
        assertEquals(listOf("left", null), made.map { it.removes })
        assertEquals(listOf(made[0].adds?.sha256, "right", made[1].adds?.sha256), one(1).photos.map { it.sha256 })
    }

    @Test
    fun f021_as4_13_one_is_removed_at_once_and_back_changes_nothing() = offline {
        photos.remove(shown(), one(1), right)
        settled()
        photos.take(shown(), one(1))
        photos.taken("never".toByteArray())
        photos.back()

        assertNull(photos.state.value.camera)
        assertEquals(listOf(Entry.PhotoChanged(Which(id = "o28"), SoldPlace(1, piece = 1), removes = "right")), kept())
        assertEquals(listOf(left), one(1).photos)
    }

    @Test
    fun f021_as4_13_an_item_has_five_photos_at_most() = offline(helmets.copy(photos = List(4) { ItemPhoto("p$it", "s$it", PhotoState.Here) })) {
        photos.take(shown(), one(1))
        photos.taken("fifth".toByteArray())
        assertFalse(camera().canTake)
        photos.taken("sixth".toByteArray())
        photos.goOn()
        settled()
        assertEquals(1, kept().size)
        assertTrue(one(1).areAll)

        photos.take(shown(), one(1), replacing = one(1).photos.first())
        assertTrue("one goes for it", camera().canTake)
    }

    @Test
    fun f021_as4_13_the_server_hears_which_photo_goes_and_which_comes() = online(order) {
        shop.answerRecords(ApiJson.encodeToString(order))
        photos.take(shown(), one(2))
        photos.taken("of the second".toByteArray())
        photos.goOn()
        settled()

        val sent = shop.taken("/records").record()
        val sha = sha256Of("of the second")
        assertEquals("photos", sent["kind"].toString().trim('"'))
        assertEquals(
            ApiJson.parseToJsonElement("""{"order":{"id":"o28"},"line":1,"piece":2,"adds":{"sha256":"$sha","before_ms":0}}"""),
            sent["data"],
        )
        assertEquals("its picture follows by itself", listOf(sha), shop.records.servicePhotos.first().map { it.photo.sha256 })
    }

    @Test
    fun f021_as4_14_the_only_photo_of_a_required_one_can_only_be_taken_again() = offline {
        assertFalse(one(1).needsItsPhoto)
        photos.remove(shown(), one(1), right)
        settled()
        assertTrue(one(1).needsItsPhoto)

        assertFalse("not required", one(1).copy(asksPhoto = Asks.Optional).needsItsPhoto)
    }

    @Test
    fun f021_as4_15_after_start_they_are_closed_until_undo() = offline {
        photos.remove(shown(), one(1), right)
        settled()
        assertTrue(isOpen(1))

        queue.show(QueueSheet.Steps(Which(id = "o28")))
        start()
        val done = queue.state.first { it.done != null && !it.busy }.done!!
        assertTrue("said after the start", done.closedPhotos)
        assertFalse("the start waits on this tablet", isOpen(1))
        assertEquals("the change before it stands", listOf(left), one(1).photos)

        queue.undo(done)
        queue.state.first { it.orders.single().now.stage == Stage.ToDo }
        assertTrue(isOpen(1))
    }

    @Test
    fun f021_as4_15_a_start_from_the_row_says_only_what_started() = offline {
        start()

        assertFalse(queue.state.first { it.done != null }.done!!.closedPhotos)
    }

    @Test
    fun f028_as3_6_only_the_photos_of_the_item_that_started_are_closed() = offline {
        shop.hasInQueue(shown().order.copy(items = listOf(pairs(2).copy(asksPhoto = Asks.Optional)), entries = listOf(moved("m1", 2_000, "todo", "cleaning", shoe(1)))), queues = ownQueues)
        queue.state.first { it.queues.isNotEmpty() }

        assertEquals(listOf(false, true), listOf(1, 2).map(::isOpen))
    }

    @Test
    fun f021_as4_15_laundry_is_open_until_the_first_load_is_in_a_machine() = offline(washAndDry(1, 0).single().copy(line = 1, asksPhoto = Asks.Optional), helmets.copy(line = 2)) {
        val (wash, helmet) = shown().order.items
        start()
        queue.state.first { it.done != null && !it.busy }

        assertEquals("each by its own part", listOf(true, false), listOf(wash, helmet).map { shown().canChangeAny(it) })
        assertFalse("it asks for none", shown().canChangeAny(wash.copy(asksPhoto = Asks.No)))
    }

    @Test
    fun f021_as4_16_without_a_connection_a_sale_not_sent_yet_changes_too() = online {
        shop.server.close()
        val line = Entry.SaleMade.Line(
            Ref("helmet", "Helmet cleaning"), ItemKind.Service, 1, 15_000, tracked = true, asksPhoto = Asks.Required, noPhoto = NoPhoto.Camera,
        )
        shop.container.record(Entry.SaleMade(Which(id = "shift1"), Paid.Cash, listOf(line), number = 30, name = null))
        queue.state.first { it.orders.isNotEmpty() }
        assertEquals(NoPhoto.Camera, one(1).noPhoto)

        photos.take(shown(), one(1))
        photos.taken("helmet".toByteArray())
        photos.goOn()
        settled()

        val (sale, change) = shop.records.records.first()
        assertEquals("sent after its sale", Which(key = sale.made.key), (change.entry() as Entry.PhotoChanged).order)
        assertEquals(PhotoState.Waiting, one(1).photos.single().state)
        assertNull("it has one now", one(1).noPhoto)
        assertEquals(listOf(change.made.key), shop.records.servicePhotos.first().map { it.photo.key })
    }

    @Test
    fun f021_as4_16_a_refused_one_is_taken_back_with_its_words() {
        val words = mapOf("photos_locked" to Why.Closed, "photo_changed" to Why.ChangedElsewhere, "photos_full" to Why.AreAll, "photo_needed" to Why.Needed)
        online(order) {
            words.forEach { (code, why) ->
                shop.answerRecords("""{"message":"Refused","code":"$code","order":${ApiJson.encodeToString(order)}}""", outcome = "refused")
                photos.take(shown(), one(2))
                listOf("one", "two").forEach { photos.taken(it.toByteArray()) }
                photos.goOn()

                assertEquals(OrderPhotoProblem(SoldPlace(1, piece = 2), why), photos.state.first { it.problem != null && !it.busy }.problem)
                assertTrue("nor the one after it", kept().isEmpty())
                assertTrue("nor its picture", shop.records.servicePhotos.first().isEmpty())
                assertTrue(one(2).photos.isEmpty())
            }
            queue.show(QueueSheet.Steps(Which(id = "o28")))
            assertNull(photos.state.value.problem)
        }
    }

    @Test
    fun f021_as4_16_one_that_the_server_holds_waits_for_the_owner() = online(order) {
        shop.answerRecords("""{"reason":"photos_locked"}""", outcome = "held")
        photos.remove(shown(), one(1), right)
        settled()

        val item = queue.state.first { it.orders.single().order.items.single().changeWaiting }.orders.single().order.items.single()
        assertEquals("as it was", listOf(left, right), item.photos)
        assertNull(photos.state.value.problem)
    }

    /** Two of one helmet and one of another line are three, each with its own place. */
    @Test
    fun f021_as4_13_single_items_are_numbered_through_all_their_lines() {
        val one = helmets.copy(line = 3, quantity = 1, photos = listOf(right.copy(piece = 1)))
        val both = order.copy(items = listOf(helmets.copy(photos = listOf(left.copy(piece = 2))), one))

        val ones = both.onesOf(both.items.boughtTogether.single().items.single())

        assertEquals(listOf("Helmet cleaning 1", "Helmet cleaning 2", "Helmet cleaning 3"), ones.map { it.label })
        assertEquals(listOf(SoldPlace(1, piece = 1), SoldPlace(1, piece = 2), SoldPlace(3, piece = 1)), ones.map { it.place })
        assertEquals(listOf(0, 1, 1), ones.map { it.photos.size })
    }

    /** Shoes that ask for nothing themselves, with an add-on on the second pair. */
    private fun shoes(asks: Asks = Asks.Required, noPhoto: NoPhoto? = null) = SoldItem(
        ItemKind.Service, "Shoe cleaning", 2, line = 1,
        addOns = listOf(SoldAddOn(2, "sole", "Sole Unyellowing", ItemKind.Service, 1, tracked = true, asksPhoto = asks, noPhoto = noPhoto)),
    )

    @Test
    fun f024_as2_10_only_the_single_item_whose_add_on_asks_can_get_a_photo() = offline(shoes(noPhoto = NoPhoto.Camera)) {
        val item = shown().order.items.single()

        assertEquals("the add-on is followed", listOf(false, true), listOf(1, 2).map(::isOpen))
        assertEquals(listOf(null, SoldPlace(1, piece = 2)), listOf(one(1), one(2)).map { it.place })
        assertEquals(listOf(Asks.No, Asks.Required), listOf(one(1), one(2)).map { it.asksPhoto })
        assertEquals(listOf(null, NoPhoto.Camera), listOf(one(1), one(2)).map { it.noPhoto })

        photos.take(shown(), one(2))
        photos.taken("sole".toByteArray())
        photos.goOn()
        settled()
        assertEquals(1, one(2).photos.size)
        assertNull("it has one now", one(2).noPhoto)
        assertNull("nor is there a reason with its add-on", shown().order.items.single().addOns.single().noPhoto)
        assertTrue(one(2).needsItsPhoto)

        start()
        queue.state.first { it.done != null && !it.busy }
        assertFalse("its work started", shown().canChangeAny(item))
    }

    @Test
    fun f024_as2_10_an_add_on_that_asks_nothing_opens_no_photos() = offline(shoes(Asks.No)) {
        assertFalse(shown().canChangeAnyPhotos)
    }

    @Test
    fun f024_as2_10_the_add_on_of_a_second_line_is_with_its_own_single_item() {
        val both = order.copy(items = listOf(shoes().copy(addOns = emptyList()), shoes().copy(line = 3)))
        val together = both.items.boughtTogether.single().items.single()

        assertEquals("numbered through all the lines", listOf(4), together.addOns.map { it.piece })
        assertEquals(listOf(null, null, null, SoldPlace(3, piece = 2)), both.onesOf(together).map { it.place })
        assertTrue(ShownOrder(both, both.now(emptyList()), emptyList(), after = null, unsent = emptySet()).canChangeAny(together))
    }

    @Test
    fun f024_as2_10_what_was_taken_with_a_package_asks_nothing_of_what_is_in_it() {
        val inFull = shoes().copy(inPackage = "Full", packageLine = PackageLine(1, "full", 2), part = 1)
        val full = order.copy(items = listOf(inFull))
        val shown = ShownOrder(full, full.now(emptyList()), emptyList(), after = null, unsent = emptySet())

        assertEquals("the order has work", Stage.ToDo, full.now(emptyList()).queues.single().stage)
        assertFalse("but not on this part", shown.canChangeAny(inFull))
        assertEquals(listOf(Asks.No, Asks.No), full.onesOf(inFull).map { it.asksPhoto })
    }

    private val photos get() = queue.photos

    private fun start() = queue.serve(shown(), ORIGINAL_QUEUE.id, ORIGINAL_QUEUE.firstStep)

    private fun isOpen(number: Int) = shown().canChangePhotos(shown().order.items.last(), one(number))

    private fun ShownOrder.canChangeAny(item: SoldItem) = order.onesOf(item).any { canChangePhotos(item, it) }

    private fun camera() = photos.state.value.camera.also { assertNotNull(it) }!!

    private fun shown(): ShownOrder = queue.state.value.orders.single()

    private fun one(number: Int): SoldOne = shown().order.let { it.onesOf(it.items.last())[number - 1] }

    private suspend fun kept(): List<Entry> = shop.records.records.first().mapNotNull { it.entry() }

    /** The orders come to the screen on their own way. */
    private suspend fun settled(): QueueScreenState {
        photos.state.first { !it.busy }
        val now = shop.container.queue.orders.first()
        return queue.state.first { it.orders == now.queue }
    }

    private fun offline(vararg items: SoldItem = arrayOf(helmets), body: suspend TestScope.() -> Unit) = online(order.copy(items = items.toList())) {
        shop.server.close()
        body()
    }

    private fun online(vararg orders: Order, body: suspend TestScope.() -> Unit) = runTest(timeout = 20.seconds) {
        shop.container.clock.heard(1_000_000)
        shop.hasInQueue(*orders)
        shop.hasReleased()
        queue = QueueViewModel(shop.container)
        queue.state.first { it.orders.size == orders.size }
        body()
    }

    private fun sha256Of(text: String) = ServicePhoto(text.toByteArray(), 0).sha256
}
