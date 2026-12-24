package app.wattlark.attendant.queue

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.Load
import app.wattlark.attendant.api.LoadState
import app.wattlark.attendant.api.Machine
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.Queue
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.THROUGH_HEADER
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Entry.OrderMarked.Mark
import app.wattlark.attendant.records.Others
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.entry
import app.wattlark.attendant.ui.queue.OrderLabel
import app.wattlark.attendant.ui.queue.QueueProblem
import app.wattlark.attendant.ui.queue.QueueScreenState
import app.wattlark.attendant.ui.queue.QueueSheet
import app.wattlark.attendant.ui.queue.QueueViewModel
import app.wattlark.attendant.ui.queue.Taken
import app.wattlark.attendant.ui.queue.pickable
import app.wattlark.attendant.ui.sale.MachineStates
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class QueueViewModelTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop
    private lateinit var queue: QueueViewModel

    private val wash = Run(MachineKind.Washer, 1)
    private val dry = Run(MachineKind.Dryer, 1)
    private val washer1 = Machine("w1", "Washer 1", MachineKind.Washer)
    private val washer2 = Machine("w2", "Washer 2", MachineKind.Washer)
    private val dryer1 = Machine("d1", "Dryer 1", MachineKind.Dryer)

    private val ana = Order("o27", number = 27, name = "Ana", soldMs = 1_000, washes = 1, dries = 1, machines = emptyList())
    private val ben = Order(
        "o28", number = 28, name = "Ben", soldMs = 2_000, washes = 1, dries = 0,
        entries = listOf(OrderEntry("e1", "k1", QueueStep.PutIn, wash, Ref("w2", "Washer 2"), tsMs = 3_000)),
        machines = listOf(Load("w2", LoadState.Running, sinceMs = 3_000, again = false)),
    )

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
    }

    @After
    fun tearDown() {
        shop.close()
    }

    @Test
    fun f014_as2_3_a_wash_is_put_in_a_machine_without_a_shift() = test {
        shop.server.close()

        queue.show(QueueSheet.PickMachine(ana.which, wash, wrong = false))
        queue.pick(washer1)
        val state = recorded()

        assertEquals(marked(Mark(QueueStep.PutIn, wash, Ref("w1", "Washer 1"))), kept().single())
        assertEquals(Stage.Washing, state.find(ana.which)?.now?.stage)
        assertNull(state.sheet)
        assertEquals("Washer 1", state.done?.machine)
    }

    @Test
    fun f014_as2_7_an_order_in_the_machine_is_asked_about_before_anything_changes() = test {
        shop.server.close()
        val picking = QueueSheet.PickMachine(ana.which, wash, wrong = false)
        queue.show(picking)

        queue.pick(washer2)

        assertEquals(picking.copy(taken = Taken(Ref("w2", "Washer 2"), listOf(OrderLabel(28, "Ben")))), queue.state.value.sheet)
        assertEquals(emptyList<Entry>(), kept())

        queue.others(Others.TakenOut)
        val state = recorded()

        assertEquals(marked(Mark(QueueStep.PutIn, wash, Ref("w2", "Washer 2"), others = Others.TakenOut)), kept().single())
        assertEquals(Stage.ToFold, state.find(ben.which)?.now?.stage)
    }

    @Test
    fun f014_as2_7_an_order_that_only_the_server_knows_of_is_asked_about_too() = test {
        shop.answerRecords("""{"message":"Ben is in Washer 1.","code":"machine_taken","number":28,"name":"Ben"}""", outcome = "refused")
        queue.show(QueueSheet.PickMachine(ana.which, wash, wrong = false))

        queue.pick(washer1)
        val sheet = queue.state.first { !it.busy && (it.sheet as? QueueSheet.PickMachine)?.taken != null }.sheet as QueueSheet.PickMachine

        assertEquals(Taken(Ref("w1", "Washer 1"), listOf(OrderLabel(28, "Ben"))), sheet.taken)
        assertEquals(emptyList<Entry>(), kept())
    }

    @Test
    fun f014_as2_11_a_wrong_machine_is_corrected() = test {
        shop.server.close()
        queue.show(QueueSheet.PickMachine(ben.which, wash, wrong = true))

        queue.pick(washer1)
        val state = recorded()

        assertEquals(Mark(QueueStep.Move, wash, Ref("w1", "Washer 1")), (kept().single() as Entry.OrderMarked).steps.single())
        assertEquals("Washer 1", state.find(ben.which)?.now?.runs?.single()?.machine?.name)
    }

    @Test
    fun f014_packing_asks_where_each_unmarked_wash_and_dry_was() = test {
        shop.server.close()
        queue.show(QueueSheet.Steps(ana.which))

        queue.pack()
        assertEquals(wash, (queue.state.value.sheet as QueueSheet.Packing).asked)
        queue.wasIn(wash, washer2)
        queue.wasIn(wash, washer2)
        assertEquals("a second tap answers nothing", dry, (queue.state.value.sheet as QueueSheet.Packing).asked)
        assertEquals("nothing is recorded until all is answered", emptyList<Entry>(), kept())
        queue.wasNotDone(dry, "Hung outside")
        val state = recorded()

        assertEquals(
            marked(
                Mark(QueueStep.PutIn, wash, Ref("w2", "Washer 2"), others = Others.Together),
                Mark(QueueStep.NotDone, dry, reason = "Hung outside"),
                Mark(QueueStep.Packed),
            ),
            kept().single(),
        )
        assertEquals(Stage.Ready, state.find(ana.which)?.now?.stage)
        assertEquals("Ben stays in it", Stage.Washing, state.find(ben.which)?.now?.stage)
    }

    @Test
    fun f014_as2_9_an_order_with_all_marked_is_packed_with_one_tap() = test {
        shop.server.close()
        queue.show(QueueSheet.Steps(ben.which))

        queue.pack()

        assertEquals(Stage.Ready, recorded().find(ben.which)?.now?.stage)
        assertEquals(listOf(Mark(QueueStep.Packed)), (kept().single() as Entry.OrderMarked).steps)
    }

    @Test
    fun f014_the_last_step_is_undone_from_its_message() = test {
        shop.server.close()
        queue.show(QueueSheet.PickMachine(ana.which, wash, wrong = false))
        queue.pick(washer1)
        val done = recorded().done!!

        queue.undo(done)
        val state = queue.state.first { it.find(ana.which)?.now?.stage == Stage.ToWash }

        assertEquals(2, kept().size)
        assertEquals(Which(key = shop.records.records.first().first().made.key), (kept().last() as Entry.StepUndone).undoes)
        assertEquals(ana.which, state.find(ana.which)?.which)
    }

    @Test
    fun f014_as1_3_a_name_is_written_later() = test {
        shop.server.close()
        queue.show(QueueSheet.Rename(ana.which))

        queue.rename(" Ana Cruz ")
        val state = queue.state.first { !it.busy && it.sheet == null }

        assertEquals(Entry.OrderNamed(ana.which, "Ana Cruz"), kept().single())
        assertEquals("Ana Cruz", state.find(ana.which)?.order?.name)
    }

    @Test
    fun f014_an_order_changed_meanwhile_is_shown_as_it_is_now() = test {
        shop.answerRecords("""{"message":"Changed.","code":"order_changed"}""", outcome = "refused")
        queue.show(QueueSheet.PickMachine(ana.which, wash, wrong = false))

        queue.pick(washer1)
        val state = queue.state.first { it.problem != null }

        assertEquals(QueueProblem.OrderChanged, state.problem)
        assertEquals(QueueSheet.Steps(ana.which), state.sheet)
    }

    @Test
    fun f014_as2_2_the_free_machines_come_first_and_each_says_who_is_in_it() = test {
        val sheet = QueueSheet.PickMachine(ana.which, wash, wrong = false)

        val machines = queue.state.value.pickable(MachineKind.Washer, sheet, MachineStates.NotKnown)

        assertEquals(listOf("w1", "w2"), machines.map { it.machine.id })
        assertEquals(listOf(emptyList(), listOf(OrderLabel(28, "Ben"))), machines.map { it.holds })
    }

    @Test
    fun f014_as2_12_a_machine_that_started_again_holds_the_order_no_more() = test {
        val again = ben.copy(machines = listOf(Load("w2", LoadState.Running, sinceMs = 9_000, again = true)))
        shop.hasInQueue(ana, again)

        queue.state.first { it.find(ben.which)?.machines?.single()?.again == true }

        assertEquals(emptyList<OrderLabel>(), queue.state.value.othersIn(washer2, ana.which))
    }

    @Test
    fun f014_as2_7_the_clothes_taken_out_stay_out_once_the_server_has_the_step() = test {
        val into = OrderEntry("e2", "k2", QueueStep.PutIn, wash, Ref("w2", "Washer 2"), tsMs = 9_000)
        val out = OrderEntry("e3", "k2", QueueStep.TakeOut, wash, tsMs = 9_000)
        val loaded = ana.copy(entries = listOf(into))
        shop.answerRecords(ApiJson.encodeToString(loaded))
        val after = apiResponse(200, ApiJson.encodeToString(Queue(2, listOf(loaded, ben.copy(entries = ben.entries + out)))))
        shop.server.enqueue(after.newBuilder().addHeader(THROUGH_HEADER, 1).build())
        queue.show(QueueSheet.PickMachine(ana.which, wash, wrong = false))
        queue.pick(washer2)

        queue.others(Others.TakenOut)

        assertEquals(Stage.ToFold, recorded().find(ben.which)?.now?.stage)
    }

    @Test
    fun f014_no_other_order_is_opened_while_a_step_is_recorded() = test {
        shop.server.close()
        val asked = QueueSheet.NotDone(ana.which, wash)
        queue.show(asked)

        queue.notDone("Hung outside")
        val busy = queue.state.value.busy
        queue.show(QueueSheet.Steps(ben.which))

        assertTrue(busy)
        assertEquals(asked, queue.state.value.sheet)
    }

    @Test
    fun f014_as1_2_after_the_sale_the_machine_is_asked_for_at_once() = test {
        queue.putInMachine(27)

        assertEquals(QueueSheet.PickMachine(ana.which, wash, wrong = false), queue.state.first { it.sheet != null }.sheet)
    }

    private val Order.which get() = Which(id = id)

    private fun marked(vararg steps: Mark) = Entry.OrderMarked(ana.which, after = null, steps.toList())

    private suspend fun kept(): List<Entry> = shop.records.records.first().mapNotNull { it.entry() }

    /** After the step is on the tablet or the server. */
    private suspend fun recorded(): QueueScreenState = queue.state.first { !it.busy && it.done != null }

    /** With 27 to wash, and 28 in Washer 2. */
    private fun test(body: suspend TestScope.() -> Unit) = runTest(timeout = 20.seconds) {
        shop.container.clock.heard(1_000_000)
        shop.hasInQueue(ana, ben)
        shop.container.cache.keep(Answer.Prices, ApiResult.Ok(Catalogue(emptyList(), listOf(washer2, washer1, dryer1)), through = 0))
        queue = QueueViewModel(shop.container)
        queue.state.first { it.orders.size == 2 && it.machines.size == 3 }
        body()
    }
}
