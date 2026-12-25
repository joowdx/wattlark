package app.wattlark.attendant.queue

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.ItemPhoto
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Entry.OrderMarked.Mark
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.entry
import app.wattlark.attendant.ui.queue.QueuePart
import app.wattlark.attendant.ui.queue.QueueScreenState
import app.wattlark.attendant.ui.queue.QueueSheet
import app.wattlark.attendant.ui.queue.QueueViewModel
import app.wattlark.attendant.ui.queue.ServiceAction
import app.wattlark.attendant.ui.queue.nextService
import app.wattlark.attendant.ui.queue.parts
import app.wattlark.attendant.washAndDry
import java.time.LocalDate
import kotlin.time.Duration.Companion.days
import kotlin.time.Duration.Companion.hours
import kotlin.time.Duration.Companion.minutes
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.TestScope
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

/** Laundry and Services apart in the queue, and the released orders below each (021 US4). */
class QueuePartsTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop
    private lateinit var queue: QueueViewModel

    /** 5 July 2026, 2:00 PM in Manila. */
    private val now = 1_783_231_200_000L
    private val today = LocalDate.of(2026, 7, 5)
    private val wash = Run(MachineKind.Washer, 1)
    private val washer1 = Ref("w1", "Washer 1")

    private val photo = ItemPhoto("p1", "left", PhotoState.Here)
    private val cleaning = SoldItem(ItemKind.Service, "Shoe cleaning", 1, tracked = true, icon = "sneaker", photos = listOf(photo))
    private val laundry = order(27, "Ana", washAndDry(1, 0))
    private val shoes = order(28, "Rico", listOf(cleaning))
    private val both = order(29, "Dana", washAndDry(1, 0) + cleaning, step(QueueStep.Started, now - 10.minutes.inWholeMilliseconds))

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
    }

    @After
    fun tearDown() {
        shop.close()
    }

    @Test
    fun f021_as4_9_a_shop_without_services_has_no_choice() = test(laundry) {
        assertFalse(queue.state.value.hasChoice)
        assertEquals(listOf(Stage.ToWash to listOf(27L)), groups())
    }

    @Test
    fun f021_as4_9_the_choice_is_there_with_a_tracked_service_on_the_price_list() = test(laundry) {
        val item = CatalogueItem("shoes", "Shoe cleaning", ItemKind.Service, priceMinor = 15_000, tracked = true)
        shop.container.cache.keep(Answer.Prices, ApiResult.Ok(Catalogue(listOf(item), emptyList()), through = 0))

        val state = queue.state.first { it.hasChoice }

        assertEquals("it starts on Laundry", QueuePart.Laundry, state.part)
        assertEquals(1 to 0, state.count(QueuePart.Laundry) to state.count(QueuePart.Services))
    }

    @Test
    fun f021_as4_9_the_choice_is_there_while_an_order_with_services_is() = test(laundry) {
        shop.hasReleased(released(40, now))

        assertTrue(queue.state.first { it.released.isNotEmpty() }.hasChoice)
    }

    @Test
    fun f021_as4_1_an_order_of_only_services_is_under_services() = test(laundry, shoes) {
        assertEquals(listOf(Stage.ToWash to listOf(27L)), groups())

        queue.choose(QueuePart.Services)

        assertEquals(listOf(Stage.ToDo to listOf(28L)), groups())
    }

    @Test
    fun f021_as4_3_an_order_with_both_is_in_both_by_the_stage_of_each() = test(both) {
        assertEquals(listOf(Stage.ToWash to listOf(29L)), groups())
        queue.choose(QueuePart.Services)
        assertEquals(listOf(Stage.InProgress to listOf(29L)), groups())

        val state = queue.state.value
        assertEquals(listOf(1, 1), QueuePart.entries.map(state::count))
        assertEquals("the queue has it once", 1, state.orders.size)
    }

    @Test
    fun f021_as4_2_a_step_is_done_from_the_row_and_undone_from_its_message() = test(shoes) {
        shop.server.close()
        queue.choose(QueuePart.Services)
        assertEquals(ServiceAction.Start, shown(28).nextService)

        queue.serve(shown(28))
        val done = recorded().done!!
        assertEquals(listOf(Mark(QueueStep.Started)), (kept().single() as Entry.OrderMarked).steps)
        assertEquals(QueueStep.Started, done.step)
        assertEquals(ServiceAction.Done, shown(28).nextService)

        queue.undo(done)
        queue.state.first { it.find(shoes.which)?.now?.stage == Stage.ToDo }
    }

    @Test
    fun f021_as4_2_a_ready_one_is_released_from_the_row() = test(shoes) {
        shop.server.close()
        queue.serve(shown(28))
        queue.state.first { it.find(shoes.which)?.now?.stage == Stage.InProgress && !it.busy }
        queue.serve(shown(28))
        queue.state.first { it.find(shoes.which)?.now?.stage == Stage.Ready && !it.busy }
        assertEquals(ServiceAction.Release, shown(28).nextService)

        queue.serve(shown(28))
        val state = queue.state.first { it.released.isNotEmpty() && !it.busy }

        assertNull("nothing is asked", state.sheet)
        assertNull(state.find(shoes.which)?.nextService)
        queue.undo(state.done!!)
        queue.state.first { it.find(shoes.which)?.now?.stage == Stage.Ready }
        assertEquals("Tapped by mistake", (kept().last() as Entry.StepUndone).reason)
    }

    /** What the message takes back is its own step, also when the other part had one after it. */
    @Test
    fun f021_as4_3_the_last_step_of_each_part_is_undone_apart() = test(both) {
        shop.server.close()
        queue.show(QueueSheet.PickMachine(both.which, wash, wrong = false))
        queue.show(QueueSheet.NotDone(both.which, wash))
        queue.notDone("Sent home")
        recorded()
        queue.show(QueueSheet.Steps(both.which))

        queue.undoLast(QueuePart.Services)
        val state = queue.state.first { it.find(both.which)?.now?.services?.stage == Stage.ToDo }

        assertEquals(RunState.NotDone, state.find(both.which)?.now?.runs?.single()?.state)
    }

    @Test
    fun f021_as4_4_releasing_early_says_what_is_left_and_asks_why() = test(both) {
        shop.server.close()
        assertEquals(listOf("Shoe cleaning"), shown(29).unfinishedServices.map { it.name })
        queue.serve(shown(29))
        queue.state.first { it.find(both.which)?.now?.services?.stage == Stage.Ready && !it.busy }
        assertEquals(emptyList<SoldItem>(), shown(29).unfinishedServices)
        assertEquals("the laundry is not ready", ServiceAction.ReleaseNow, shown(29).nextService)

        queue.serve(shown(29))
        assertEquals(QueueSheet.Release(both.which), queue.state.value.sheet)
        queue.releaseEarly("Customer in a hurry")

        val gone = queue.state.first { it.released.isNotEmpty() && !it.busy }.released.single()
        assertEquals("Customer in a hurry", gone.release?.reason)
        assertEquals(RunState.NotDone, gone.now.runs.single().state)
    }

    @Test
    fun f021_as4_7_an_unpaid_one_asks_for_the_payment_when_it_is_released() =
        test(shoes.copy(owedMinor = 15_000, entries = listOf(step(QueueStep.Started, now - 3), step(QueueStep.Finished, now - 2)))) {
            queue.serve(shown(28))

            val sheet = queue.state.first { it.sheet != null }.sheet as QueueSheet.Payment
            assertEquals(15_000L to QueueStep.Released, sheet.owedMinor to sheet.release?.step)
        }

    @Test
    fun f021_as4_1_after_the_sale_no_machine_is_asked_for_an_order_of_services() = test(shoes) {
        queue.putInMachine(28)
        testScheduler.advanceUntilIdle()

        assertNull(queue.state.value.sheet)
    }

    @Test
    fun f021_as4_10_the_released_ones_of_today_are_below_the_last_first() = test(laundry) {
        val yesterday = now - 15.hours.inWholeMilliseconds
        shop.hasReleased(released(40, now - 3.hours.inWholeMilliseconds), released(41, now - 1.hours.inWholeMilliseconds), released(42, yesterday), gone(43, now))
        queue.state.first { it.released.size == 4 }

        assertEquals("under Laundry only what had laundry", listOf(today to listOf(43L)), releasedDays())
        queue.choose(QueuePart.Services)
        assertEquals(listOf(today to listOf(41L, 40L)), releasedDays())
        assertEquals("Ben", queue.state.value.released.first { it.order.number == 41L }.release?.by)
    }

    @Test
    fun f021_as4_11_show_earlier_adds_those_of_30_days_by_day() = test(shoes) {
        shop.hasReleased(released(40, now), released(41, now - 1.days.inWholeMilliseconds), released(42, now - 29.days.inWholeMilliseconds), released(43, now - 31.days.inWholeMilliseconds))
        queue.state.first { it.released.size == 4 }
        queue.choose(QueuePart.Services)

        queue.showEarlier()

        assertEquals(listOf(today to listOf(40L), today.minusDays(1) to listOf(41L), today.minusDays(29) to listOf(42L)), releasedDays())
    }

    @Test
    fun f021_as4_10_without_services_the_released_ones_are_there_too() = test(laundry) {
        shop.hasReleased(gone(43, now))
        val state = queue.state.first { it.released.isNotEmpty() }

        assertFalse(state.hasChoice)
        assertEquals(listOf(today to listOf(43L)), releasedDays())
    }

    @Test
    fun f021_the_search_finds_an_order_in_either_part_and_in_released_whichever_is_chosen() = test(laundry, shoes, both) {
        shop.hasReleased(released(128, now))
        queue.state.first { it.released.isNotEmpty() }

        for (part in QueuePart.entries) {
            queue.choose(part)
            queue.search("2")
            assertEquals("each once", listOf(27L, 29L, 28L), queue.state.value.found.map { it.order.number })
            queue.search("128")
            assertEquals(listOf(Stage.Released to listOf(128L)), groups())
        }
        assertEquals(listOf(QueuePart.Laundry, QueuePart.Services), shown(29).parts)
        assertEquals(listOf(QueuePart.Services), shown(28).parts)
    }

    private fun step(step: QueueStep, ms: Long) = OrderEntry("$step", "$step", step, tsMs = ms, by = "Ben".takeIf { step == QueueStep.Released })

    private fun order(number: Long, name: String, items: List<SoldItem>, vararg entries: OrderEntry) = Order(
        "o$number", number = number, name = name, soldMs = now - 1.hours.inWholeMilliseconds + number, items = items, entries = entries.toList(), machines = emptyList(),
    )

    private fun released(number: Long, ms: Long) = order(number, "Lea", listOf(cleaning), step(QueueStep.Released, ms)).copy(soldMs = ms - 1, machines = null)

    /** Its laundry was packed. */
    private fun gone(number: Long, ms: Long) = released(number, ms).copy(items = washAndDry(1, 0))

    private val Order.which get() = Which(id = id)

    private fun shown(number: Long) = queue.state.value.let { it.orders + it.released }.single { it.order.number == number }

    private fun groups() = queue.state.value.groups.map { (stage, orders) -> stage to orders.map { it.order.number } }

    private fun releasedDays() = queue.state.value.releasedByDay(now, "Asia/Manila").map { (day, orders) -> day to orders.map { it.order.number } }

    private suspend fun kept(): List<Entry> = shop.records.records.first().mapNotNull { it.entry() }

    /** After the step is on the tablet or the server. */
    private suspend fun recorded(): QueueScreenState = queue.state.first { !it.busy && it.done != null }

    private fun test(vararg orders: Order, body: suspend TestScope.() -> Unit) = runTest(timeout = 20.seconds) {
        shop.container.clock.heard(now)
        shop.hasInQueue(*orders)
        shop.hasReleased()
        queue = QueueViewModel(shop.container)
        queue.state.first { it.orders.size == orders.size }
        body()
    }
}
