package app.wattlark.attendant

import androidx.compose.runtime.Composable
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.test.ext.junit.runners.AndroidJUnit4
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.ItemPhoto
import app.wattlark.attendant.api.NoPhoto
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.ShopQueue
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.api.StepOfQueue
import app.wattlark.attendant.ui.home.HomeScreen
import kotlinx.serialization.encodeToString
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/** Services on their way through the shop, on the Queue tab (021 US4). */
@RunWith(AndroidJUnit4::class)
class ServiceQueueTest : ScreenTest() {
    private val now = System.currentTimeMillis()

    @Test
    fun f021_as4_1_a_sold_service_gets_a_number_and_waits_under_services_with_its_photo() {
        shop.answer("GET catalogue", CATALOGUE)
        show { HomeScreen(shop.container, finder = ServicePhotoTest.inPlaceOfCamera()) }
        find(spoken("Shoe cleaning"))
        shop.cutOff()
        tap(spoken("Shoe cleaning"))
        tap(button(ServicePhotoTest.TAKE))
        tap(button("Done"))
        tap(button("Pay"))
        type("Name on the bag", "Dina")
        tap(button("Confirm ₱\u00A0250.00"))
        see("Write 27 on the bag")
        gone(button("Put in a machine"))
        tap(button("Leave it waiting"))

        openTab("Queue")
        see(spoken("Laundry, 0")).assertIsSelected()
        see("No laundry waiting.")
        tap(spoken("Services, 1"))
        see(spoken("Order 27, Dina, To do, Shoe cleaning, Since"))
        see("1 photo")
        tap(spoken("Order 27"))
        see(hasContentDescription("Photo 1 of 1, Shoe cleaning"))
    }

    @Test
    fun f021_as4_2_another_tablet_starts_finishes_and_releases_it() {
        shop.hasPrices(CATALOGUE)
        shop.answerPicture("GET service-photos/p1/small", receiptPicture())
        openServices(shoes(now))
        see(spoken("To do, 1"))
        see(spoken("Order 41, Ben, To do, Shoe cleaning, Since"))
        sent("GET service-photos/p1/small")
        shop.cutOff()

        tap(hasContentDescription("Start, order 41"))
        see("Order 41: Shoe cleaning is in In progress")
        see(spoken("Order 41, Ben, In progress, Shoe cleaning, Since"))
        tap(hasContentDescription("Done, order 41"))
        see("Order 41: Shoe cleaning is ready")
        see(spoken("Order 41, Ben, Ready, Shoe cleaning, Since"))
        tap(hasContentDescription("Release, order 41"))
        see("Order 41: released")

        see("Nothing is waiting in Services.")
        see(spoken("Released today, 1"))
        see(spoken("Order 41, Ben, Released today"))
    }

    @Test
    fun f021_as4_2_undo_in_the_message_takes_the_step_back() {
        openServices(shoes(now))
        shop.cutOff()
        tap(hasContentDescription("Start, order 41"))
        see(hasContentDescription("Done, order 41"))
        tap(button("Undo"))

        see(hasContentDescription("Start, order 41"))
        see(spoken("Order 41, Ben, To do"))
    }

    @Test
    fun f021_as4_5_the_photo_of_a_wash_is_in_its_row_under_laundry() {
        val photo = ItemPhoto("p7", sha256 = "p7".padEnd(64, '0'), PhotoState.Here)
        open(Order("o43", number = 43, name = "Dan", soldMs = now, items = washAndDry(1, 0).map { it.copy(photos = listOf(photo)) }, machines = emptyList()))
        see(spoken("Order 43, Dan, to wash")).assert(hasContentDescription("1 photo", substring = true))
    }

    @Test
    fun f021_as2_8_the_opened_order_says_why_there_is_no_photo() {
        val order = shoes(now)
        openServices(order.copy(items = order.items.map { it.copy(photos = emptyList(), noPhoto = NoPhoto.Skipped) }))
        tap(spoken("Order 41"))
        see("No photo: skipped")
    }

    @Test
    fun f021_as4_15_a_photo_is_taken_again_until_start_and_after_undo() {
        shop.answerPicture("GET service-photos/p1/small", receiptPicture())
        openServices(shoes(now)) { HomeScreen(shop.container, finder = ServicePhotoTest.inPlaceOfCamera()) }
        shop.cutOff()
        tap(spoken("Order 41"))
        see("Up to 5 photos each. They can be changed until you press Start.")
        tap(hasContentDescription("Photo 1 of 1, Shoe cleaning"))
        see("This item needs a photo. Take it again to replace this one.")
        see(button("Remove")).assertIsNotEnabled()

        tap(button("Take again"))
        see(hasContentDescription("Back to the order"))
        tap(button(ServicePhotoTest.TAKE))
        tap(button("Done"))
        see(hasContentDescription("Photo 1 of 1, Shoe cleaning"))
        see(TAKE_MORE)

        tap(spoken("Start, Shoe cleaning"))
        see(spoken("Undo In progress, Shoe cleaning"))
        gone(TAKE_MORE)
        tap(hasContentDescription("Photo 1 of 1, Shoe cleaning"))
        see(hasContentDescription("Close the photo"))
        gone(button("Take again"))
        tap(hasContentDescription("Close the photo"))

        tap(spoken("Undo In progress, Shoe cleaning"))
        see(TAKE_MORE)
    }

    /** The row of an item with no photo stays, so that its reason can be read. */
    @Test
    fun f021_as4_16_a_refused_first_photo_says_why_when_the_work_has_started() {
        val order = shoes(now).let { it.copy(items = it.items.map { item -> item.copy(photos = emptyList(), asksPhoto = Asks.Optional) }) }
        val started = order.copy(entries = listOf(OrderEntry("s1", "k1", QueueStep.Started, tsMs = now)))
        openServices(order) { HomeScreen(shop.container, finder = ServicePhotoTest.inPlaceOfCamera()) }
        shop.answer("POST records/photos", """{"message":"Refused","code":"photos_locked","order":${ApiJson.encodeToString(started)}}""", code = 409)
        tap(spoken("Order 41"))
        tap(TAKE_FIRST)
        tap(button(ServicePhotoTest.TAKE))
        tap(button("Done"))

        see("The photos can no longer be changed. The work has started.")
        gone(TAKE_FIRST)
    }

    @Test
    fun f021_as4_13_the_release_stays_in_sight_below_ten_items_with_five_photos_each() {
        val photos = (1..10).flatMap { piece -> (1..5).map { ItemPhoto("p$piece-$it", "$piece$it".padEnd(64, '0'), PhotoState.Here, piece = piece) } }
        val order = shoes(now)
        openServices(order.copy(items = order.items.map { it.copy(quantity = 10, photos = photos) }))
        tap(spoken("Order 41"))

        see(sheetButton("Release")).assertIsDisplayed()
        see(hasContentDescription("Photo 1 of 5, Shoe cleaning 10")).performScrollTo().assertIsDisplayed()
        see(sheetButton("Release")).assertIsDisplayed()
        gone(hasContentDescription("Take one more photo of Shoe cleaning 10"))
    }

    @Test
    fun f021_as4_4_an_order_with_both_is_in_each_list_and_says_what_is_not_ready() {
        openServices(washAndShoes(now))
        shop.cutOff()
        see(spoken("Order 42, Carla, To do, Shoe cleaning, Since"))
        see("Laundry · To wash")
        tap(hasContentDescription("Start, order 42"))
        tap(hasContentDescription("Done, order 42"))
        see(hasContentDescription("Release, order 42"))

        tap(spoken("Laundry, 1"))
        see(spoken("Order 42, Carla, to wash, Wash"))
        see("Services · Ready")
        tap(spoken("Order 42"))
        see("Laundry: to wash")
        tap(sheetButton("Release"))
        see(sheetButton("Release 1 of 2"))
        tap(sheetButton("Laundry"))
        tap(sheetButton("Release all"))
        see("Not ready: Load (To wash)")
        type("Why is it released now?", "Customer in a hurry")
        tap(button("Release anyway"))
        see("Order 42: released")
    }

    @Test
    fun f021_as4_10_the_released_ones_are_below_and_the_earlier_ones_are_asked_for() {
        shop.hasReleased(released(now))
        openServices(shoes(now))
        see("Nothing released today")
        gone(spoken("Order 39"))

        tap(button("Show earlier"))
        find(spoken("Order 39, Ella, Released"))
        see(", by Carla")
        gone(button("Show earlier"))
        tap(spoken("Order 39"))
        see(button("Not released"))
    }

    @Test
    fun f021_as4_9_a_shop_that_follows_no_service_has_no_choice() {
        open(Order("o27", number = 27, name = "Ana", soldMs = now, items = washAndDry(1, 0), machines = emptyList()))

        see(spoken("Order 27, Ana, to wash, Wash"))
        gone(spoken("Services, "))
    }

    /** The list stays quick when every order has a photo: only those near the screen are asked for. */
    @Test
    fun f021_as4_5_fifty_orders_with_photos() {
        val orders = (1..50).map { no -> shoes(now, number = 100L + no, photo = "p$no") }
        orders.indices.forEach { shop.answerPicture("GET service-photos/p${it + 1}/small", receiptPicture()) }
        openServices(*orders.toTypedArray())
        see(spoken("To do, 50"))
        sent("GET service-photos/p1/small")
        assertEquals("the last one is not in sight", 0, shop.count("GET service-photos/p50/small"))

        find(spoken("Order 150"))
        sent("GET service-photos/p50/small")
    }

    @Test
    fun f021_as4_2_on_a_narrow_screen_the_button_is_below_the_text() {
        shop.container.clock.heard(now)
        shop.hasInQueue(shoes(now))
        showAt(DpSize(360.dp, 720.dp)) { HomeScreen(shop.container) }
        openTab("Queue")
        tap(spoken("Services, 1"))

        val row = see(spoken("Order 41, ")).fetchSemanticsNode().boundsInRoot
        val button = see(hasContentDescription("Start, order 41")).fetchSemanticsNode()
        assertTrue("${button.boundsInRoot} is not below $row", button.boundsInRoot.top >= row.bottom - 1f)
        assertTrue(button.touchBoundsInRoot.height >= with(density) { 48.dp.toPx() } - 1f)
    }

    @Test
    fun f028_as3_5_one_of_three_goes_on_and_the_order_is_at_both_steps() {
        openShoes()
        tap(hasContentDescription("Start, order 22"))
        see("Which one goes to Cleaning?")
        see(sheetButton("All 3"))
        tap(sheetButton("Shoe Cleaning 2"))

        see("Order 22: Shoe Cleaning 2 is in Cleaning")
        see(spoken("Order 22, Fe, To do, 2 of 3: Shoe Cleaning 1, 3"))
        see(spoken("Order 22, Fe, Cleaning, 1 of 3: Shoe Cleaning 2"))
        see(hasContentDescription("Drying, order 22"))
    }

    @Test
    fun f028_as3_9_the_opened_order_moves_each_item_and_takes_it_back() {
        openShoes()
        tap(spoken("Order 22"))
        tap(spoken("Start, Shoe Cleaning 2"))
        tap(spoken("Drying, Shoe Cleaning 2"))
        see(spoken("Undo Drying, Shoe Cleaning 2"))
        tap(spoken("Undo Drying, Shoe Cleaning 2"))

        see(spoken("Undo Cleaning, Shoe Cleaning 2"))
        see(spoken("Start, Shoe Cleaning 1"))
    }

    @Test
    fun f028_as4_4_one_pair_goes_home_and_can_be_put_back() {
        openShoes()
        tap(spoken("Order 22"))
        tap(sheetButton("Release some"))
        see("Order 22: what goes home now?")
        tap(sheetButton("Shoe Cleaning 1"))
        tap(sheetButton("Release 1 of 3"))
        see("Not ready: Shoe Cleaning 1 (To do)")
        type("Why is it released now?", "Customer in a hurry")
        tap(button("Release anyway"))

        see("Order 22: 1 released")
        see("1 of 3 released")
        tap(spoken("Order 22"))
        tap(button("Not released"))
        see("Why is it back?")
    }

    private fun openShoes() {
        shop.container.clock.heard(now)
        val pairs = SoldItem(ItemKind.Service, "Shoe Cleaning", 3, tracked = true, line = 1, queueId = SHOES.id)
        shop.hasInQueue(Order("o22", number = 22, name = "Fe", soldMs = now - 10 * MINUTE, items = listOf(pairs), machines = emptyList()), queues = listOf(SHOES))
        showHome()
        openTab("Queue")
        tap(spoken("Shoes, 1"))
        shop.cutOff()
    }

    private fun open(vararg orders: Order, home: @Composable () -> Unit = { HomeScreen(shop.container) }) {
        shop.container.clock.heard(now)
        shop.hasInQueue(*orders)
        show(home)
        openTab("Queue")
    }

    private fun openServices(vararg orders: Order, home: @Composable () -> Unit = { HomeScreen(shop.container) }) {
        open(*orders, home = home)
        tap(spoken("Services, ${orders.size}"))
    }

    companion object {
        private const val MINUTE = 60_000L
        private const val DAY = 24 * 60 * MINUTE
        private val SHOES = ShopQueue(
            "shoes", "Shoes", place = 2, hasServices = true,
            steps = listOf(StepOfQueue("todo", "To do", 0), StepOfQueue("cleaning", "Cleaning", 1), StepOfQueue("drying", "Drying", 2)),
        )
        private val TAKE_FIRST = hasContentDescription("Take a photo of Shoe cleaning")
        private val TAKE_MORE = hasContentDescription("Take one more photo of Shoe cleaning")

        private val CATALOGUE = TestShop.CATALOGUE.replace(
            """"kind":"service","price_minor":25000}""",
            """"kind":"service","price_minor":25000,"asks_photo":"required","asks_name":"required","tracked":true}""",
        )

        private fun cleaning(photo: String?) = SoldItem(
            ItemKind.Service, "Shoe cleaning", 1, tracked = true,
            photos = listOfNotNull(photo?.let { ItemPhoto(it, sha256 = it.padEnd(64, '0'), PhotoState.Here) }),
            line = 1, asksPhoto = Asks.Required,
        )

        fun shoes(now: Long, number: Long = 41, photo: String = "p1") =
            Order("o$number", number = number, name = "Ben", soldMs = now - 10 * MINUTE, items = listOf(cleaning(photo)), machines = emptyList())

        fun washAndShoes(now: Long) =
            Order("o42", number = 42, name = "Carla", soldMs = now - 5 * MINUTE, items = washAndDry(1, 0).map { it.copy(line = 1) } + cleaning(photo = null).copy(line = 2), machines = emptyList())

        /** Three days ago. */
        fun released(now: Long) = Order(
            "o39", number = 39, name = "Ella", soldMs = now - 4 * DAY, items = listOf(cleaning(photo = null)),
            entries = listOf(
                OrderEntry("r1", "k1", QueueStep.Started, tsMs = now - 4 * DAY + MINUTE),
                OrderEntry("r2", "k2", QueueStep.Finished, tsMs = now - 4 * DAY + 2 * MINUTE),
                OrderEntry("r3", "k3", QueueStep.Released, tsMs = now - 3 * DAY, by = "Carla"),
            ),
        )
    }
}
