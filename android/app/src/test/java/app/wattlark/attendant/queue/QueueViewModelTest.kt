package app.wattlark.attendant.queue

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.ItemKind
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
import app.wattlark.attendant.api.Running
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.api.THROUGH_HEADER
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.queue.boughtTogether
import app.wattlark.attendant.queue.byName
import app.wattlark.attendant.queue.nameOf
import app.wattlark.attendant.queue.nextByName
import app.wattlark.attendant.queue.unmarked
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Entry.OrderMarked.Mark
import app.wattlark.attendant.records.Others
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.entry
import app.wattlark.attendant.ui.queue.OrderLabel
import app.wattlark.attendant.ui.queue.Place
import app.wattlark.attendant.ui.queue.QueueProblem
import app.wattlark.attendant.ui.queue.QueueScreenState
import app.wattlark.attendant.ui.queue.QueueSheet
import app.wattlark.attendant.ui.queue.QueueViewModel
import app.wattlark.attendant.ui.queue.Taken
import app.wattlark.attendant.ui.queue.pickable
import app.wattlark.attendant.ui.sale.MachineStates
import app.wattlark.attendant.washAndDry
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.mapNotNull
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
    private val washer3 = Machine("w3", "Washer 3", MachineKind.Washer)
    private val dryer1 = Machine("d1", "Dryer 1", MachineKind.Dryer)

    private val washer1Runs = MachineStates(mapOf("w1" to true, "w2" to false, "w3" to false))

    private val ana = Order("o27", number = 27, name = "Ana", soldMs = 1_000, items = washAndDry(1, 1), machines = emptyList())
    private val ben = Order(
        "o28", number = 28, name = "Ben", soldMs = 2_000, items = washAndDry(1, 0),
        entries = listOf(OrderEntry("e1", "k1", QueueStep.PutIn, wash, Ref("w2", "Washer 2"), tsMs = 3_000)),
        machines = listOf(Load(wash, "w2", LoadState.Running, sinceMs = 3_000, again = false)),
    )

    private val carla = Order(
        "o33", number = 33, name = "Carla", soldMs = 3_000,
        items = listOf(
            SoldItem(ItemKind.Washer, "Wash", 1, inPackage = "Full"), SoldItem(ItemKind.Dryer, "Dry", 1, inPackage = "Full"),
            SoldItem(ItemKind.Product, "Surf", 1, inPackage = "Full"), SoldItem(ItemKind.Washer, "Hot wash", 1), SoldItem(ItemKind.Service, "Folding", 2),
        ),
        machines = emptyList(),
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
        pick(washer1)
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

        pick(washer2)

        assertEquals(picking.copy(taken = Taken(Ref("w2", "Washer 2"), listOf(OrderLabel(28, "Ben")))), queue.state.value.sheet)
        assertEquals(emptyList<Entry>(), kept())

        queue.wasDone()
        val state = recorded()

        assertEquals(marked(Mark(QueueStep.PutIn, wash, Ref("w2", "Washer 2"), others = Others.TakenOut)), kept().single())
        assertEquals(Stage.ToFold, state.find(ben.which)?.now?.stage)
    }

    @Test
    fun f014_as2_7_an_order_that_only_the_server_knows_of_is_asked_about_too() = test {
        shop.answerRecords("""{"message":"Ben is in Washer 1.","code":"machine_taken","others":[{"number":28,"name":"Ben"}]}""", outcome = "refused")
        queue.show(QueueSheet.PickMachine(ana.which, wash, wrong = false))

        pick(washer1)
        val sheet = queue.state.first { !it.busy && (it.sheet as? QueueSheet.PickMachine)?.taken != null }.sheet as QueueSheet.PickMachine

        assertEquals(Taken(Ref("w1", "Washer 1"), listOf(OrderLabel(28, "Ben"))), sheet.taken)
        assertEquals(emptyList<Entry>(), kept())
    }

    @Test
    fun f014_as2_11_a_wrong_machine_is_corrected() = test {
        shop.server.close()
        queue.show(QueueSheet.PickMachine(ben.which, wash, wrong = true))

        pick(washer1)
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
        pick(washer1)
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

        pick(washer1)
        val state = queue.state.first { it.problem != null }

        assertEquals(QueueProblem.OrderChanged, state.problem)
        assertEquals(QueueSheet.Steps(ana.which), state.sheet)
    }

    @Test
    fun f014_as2_2_the_free_machines_come_first_and_each_says_who_is_in_it() = test {
        val sheet = QueueSheet.PickMachine(ana.which, wash, wrong = false)

        val machines = queue.state.value.pickable(MachineKind.Washer, sheet, MachineStates.NotKnown)

        assertEquals(listOf("w1", "w3", "w2"), machines.map { it.machine.id })
        assertEquals(listOf(emptyList(), emptyList(), listOf(OrderLabel(28, "Ben"))), machines.map { it.holds })
    }

    @Test
    fun f014_as2_12_a_machine_that_started_again_holds_the_order_no_more() = test {
        val again = ben.copy(machines = listOf(Load(wash, "w2", LoadState.Running, sinceMs = 9_000, again = true)))
        shop.hasInQueue(ana, again)

        queue.state.first { it.find(ben.which)?.machines?.single()?.again == true }

        assertEquals(emptyList<OrderLabel>(), queue.state.value.othersIn(washer2.id, ana.which))
    }

    @Test
    fun f017_as1_5_a_machine_holds_the_order_while_one_of_its_washes_did_not_start_again() = test {
        val second = Run(MachineKind.Washer, 2)
        val both = ben.copy(
            items = washAndDry(2, 0),
            entries = ben.entries + OrderEntry("e2", "k2", QueueStep.PutIn, second, Ref("w2", "Washer 2"), tsMs = 9_500),
            machines = listOf(
                Load(wash, "w2", LoadState.Running, sinceMs = 9_000, again = true),
                Load(second, "w2", LoadState.Running, sinceMs = 9_000, again = false),
            ),
        )
        shop.hasInQueue(ana, both)

        queue.state.first { it.find(ben.which)?.machines?.size == 2 }

        assertEquals(listOf(OrderLabel(28, "Ben")), queue.state.value.othersIn(washer2.id, ana.which))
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
        pick(washer2)

        queue.wasDone()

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

    @Test
    fun f018_as7_1_an_order_names_what_is_left_to_do_and_what_is_in_a_machine() = test {
        val order = carla.copy(entries = listOf(OrderEntry("e1", "k1", QueueStep.PutIn, wash, Ref("w2", "Washer 2"), tsMs = 3_000)))
        shop.hasInQueue(order)

        val shown = queue.state.mapNotNull { it.find(order.which) }.first()

        assertEquals(listOf("Hot wash" to 1, "Dry" to 1), shown.order.byName(shown.now.unmarked.map { it.run }).map { it.name to it.runs.size })
        assertEquals("Wash", shown.order.nameOf(shown.now.runs.single { it.state == RunState.In }.run))
    }

    @Test
    fun f018_as7_2_an_order_has_all_that_was_bought_a_packages_things_together() = test {
        shop.hasInQueue(carla)

        val shown = queue.state.mapNotNull { it.find(carla.which) }.first()

        val bought = shown.order.items.boughtTogether.map { (inPackage, items) -> inPackage?.name to items.map { it.name to it.quantity } }
        assertEquals(listOf("Full" to listOf("Wash" to 1L, "Dry" to 1L, "Surf" to 1L), null to listOf("Hot wash" to 1L, "Folding" to 2L)), bought)
    }

    @Test
    fun f018_as7_3_of_two_different_washes_it_is_asked_which_one_goes_in() = test {
        shop.hasInQueue(carla)
        queue.state.first { it.find(carla.which) != null }

        queue.putInMachine(33)
        val asked = queue.state.first { it.sheet != null }

        assertEquals(QueueSheet.WhichOne(carla.which), asked.sheet)
        assertEquals(listOf("Wash", "Hot wash"), asked.open?.nextByName?.map { it.name })
    }

    @Test
    fun f018_as7_4_of_two_washes_that_are_the_same_it_is_not_asked() = test {
        val same = ana.copy(items = washAndDry(2, 1))
        shop.hasInQueue(same)
        queue.state.first { it.find(ana.which)?.order == same }

        queue.putInMachine(27)

        assertEquals(QueueSheet.PickMachine(ana.which, wash, wrong = false), queue.state.first { it.sheet != null }.sheet)
    }

    @Test
    fun f018_as7_4_with_no_wash_waiting_it_is_the_same_for_the_dries() = test {
        val dries = listOf(SoldItem(ItemKind.Dryer, "Dry", 1), SoldItem(ItemKind.Dryer, "Long dry", 1))
        val alike = Order("o34", number = 34, soldMs = 4_000, items = washAndDry(0, 2), machines = emptyList())
        val different = alike.copy(id = "o35", number = 35, items = dries)
        shop.hasInQueue(alike, different)
        queue.state.first { it.find(different.which) != null }

        queue.putInMachine(34)
        assertEquals(QueueSheet.PickMachine(alike.which, dry, wrong = false), queue.state.first { it.sheet != null }.sheet)
        queue.close()
        queue.putInMachine(35)

        assertEquals(QueueSheet.WhichOne(different.which), queue.state.first { it.sheet != null }.sheet)
    }

    @Test
    fun f017_as1_1_the_free_ones_come_first_and_the_running_ones_last() = test {
        val washer = { n: Int -> Machine("w$n", "Washer $n", MachineKind.Washer) }
        val shown = queue.state.value.copy(machines = listOf(1, 2, 3, 4, 5).map(washer) + dryer1)

        val machines = shown.pickable(MachineKind.Washer, putAna, MachineStates(mapOf("w1" to true, "w2" to false, "w4" to false, "w5" to true)))

        assertEquals(listOf("w4", "w3", "w2", "w1", "w5"), machines.map { it.machine.id })
        assertEquals(listOf(Place.Free, Place.NotKnown, Place.Used, Place.Running, Place.Running), machines.map { it.place })
    }

    @Test
    fun f017_as1_1_offline_the_machines_are_one_list() = test {
        val machines = queue.state.value.copy(machines = listOf(washer1, washer2, washer3).reversed(), offline = true)
            .pickable(MachineKind.Washer, putAna, washer1Runs)

        assertEquals(listOf("w3", "w2", "w1"), machines.map { it.machine.id })
        assertEquals(setOf(Place.NotKnown), machines.map { it.place }.toSet())
    }

    @Test
    fun f017_as1_2_a_free_machine_is_taken_with_one_tap() = test {
        shop.server.close()
        queue.show(putAna)

        pick(washer3, washer1Runs)
        recorded()

        assertEquals(marked(Mark(QueueStep.PutIn, wash, Ref("w3", "Washer 3"))), kept().single())
    }

    @Test
    fun f017_as1_3_a_running_machine_is_asked_about_before_anything_changes() = test {
        shop.server.close()
        queue.show(putAna)

        pick(washer1, washer1Runs)

        assertEquals(putAna.copy(taken = Taken(Ref("w1", "Washer 1"), others = emptyList(), runs = true)), queue.state.value.sheet)
        assertEquals(emptyList<Entry>(), kept())
    }

    /** One tap more than a free machine: the answer. */
    @Test
    fun f017_sc002_a_machine_that_was_started_first_takes_one_tap_more() = test {
        shop.server.close()
        queue.show(putAna)

        pick(washer1, washer1Runs)
        queue.allIn()
        val state = recorded()

        assertEquals(marked(Mark(QueueStep.PutIn, wash, Ref("w1", "Washer 1"), running = Running.InIt)), kept().single())
        assertEquals(Stage.Washing, state.find(ana.which)?.now?.stage)
    }

    @Test
    fun f017_as1_6_a_machine_that_was_shown_as_running_has_stopped() = test {
        shop.server.close()
        queue.show(putAna)

        pick(washer1, washer1Runs)
        queue.wasDone()
        recorded()

        assertEquals(marked(Mark(QueueStep.PutIn, wash, Ref("w1", "Washer 1"), running = Running.Stopped)), kept().single())
    }

    @Test
    fun f017_as1_5_a_machine_that_runs_with_another_order_is_asked_about_once() = test {
        shop.server.close()
        queue.show(putAna)

        pick(washer2, MachineStates(mapOf("w2" to true)))
        assertEquals(putAna.copy(taken = Taken(Ref("w2", "Washer 2"), listOf(OrderLabel(28, "Ben")), runs = true)), queue.state.value.sheet)
        queue.allIn()
        recorded()

        assertEquals(marked(Mark(QueueStep.PutIn, wash, Ref("w2", "Washer 2"), others = Others.Together, running = Running.InIt)), kept().single())
    }

    @Test
    fun f017_as1_5_or_it_has_stopped_and_the_others_were_taken_out() = test {
        shop.server.close()
        queue.show(putAna)

        pick(washer2, MachineStates(mapOf("w2" to true)))
        queue.wasDone()
        val state = recorded()

        assertEquals(marked(Mark(QueueStep.PutIn, wash, Ref("w2", "Washer 2"), others = Others.TakenOut, running = Running.Stopped)), kept().single())
        assertEquals(Stage.ToFold, state.find(ben.which)?.now?.stage)
    }

    @Test
    fun f017_as1_7_a_machine_that_only_the_server_knows_runs_is_asked_about_too() = test {
        shop.answerRecords("""{"message":"Washer 1 is running.","code":"machine_running","others":[]}""", outcome = "refused")
        queue.show(putAna)

        pick(washer1)
        val state = queue.state.first { !it.busy && (it.sheet as? QueueSheet.PickMachine)?.taken != null }

        assertEquals(putAna.copy(taken = Taken(Ref("w1", "Washer 1"), others = emptyList(), runs = true)), state.sheet)
        assertNull(state.problem)
        assertEquals(emptyList<Entry>(), kept())
    }

    @Test
    fun f017_as1_7_a_machine_and_its_order_that_only_the_server_knows_of_are_asked_about_at_once() = test {
        shop.answerRecords("""{"message":"Washer 1 is running.","code":"machine_running","others":[{"number":29,"name":"Cy"}]}""", outcome = "refused")
        queue.show(putAna)

        pick(washer1)
        val state = queue.state.first { !it.busy && (it.sheet as? QueueSheet.PickMachine)?.taken != null }

        assertEquals(putAna.copy(taken = Taken(Ref("w1", "Washer 1"), listOf(OrderLabel(29, "Cy")), runs = true)), state.sheet)
    }

    /** Its list is as old as the last answer: Ben's clothes are out of Washer 2 since. */
    @Test
    fun f017_as1_7_the_server_says_that_the_other_order_is_out_of_the_machine() = test {
        shop.answerRecords("""{"message":"Washer 2 is running.","code":"machine_running","others":[]}""", outcome = "refused")
        queue.show(putAna)

        pick(washer2)
        queue.wasDone()
        val state = queue.state.first { !it.busy && (it.sheet as? QueueSheet.PickMachine)?.taken?.runs == true }

        assertEquals(putAna.copy(taken = Taken(Ref("w2", "Washer 2"), others = emptyList(), runs = true)), state.sheet)
    }

    @Test
    fun f017_as1_7_the_server_says_that_another_order_is_in_the_machine() = test {
        shop.answerRecords("""{"message":"Washer 2 is running.","code":"machine_running","others":[{"number":29,"name":"Cy"}]}""", outcome = "refused")
        queue.show(putAna)

        pick(washer2)
        queue.wasDone()
        val state = queue.state.first { !it.busy && (it.sheet as? QueueSheet.PickMachine)?.taken?.runs == true }

        assertEquals(putAna.copy(taken = Taken(Ref("w2", "Washer 2"), listOf(OrderLabel(29, "Cy")), runs = true)), state.sheet)
    }

    /** "Taken out" is said about all of them, so all are named; one is only a number. */
    @Test
    fun f017_as1_7_all_that_the_server_knows_in_the_machine_are_named() = test {
        shop.answerRecords(
            """{"message":"Washer 2 is running.","code":"machine_running","others":[{"number":28,"name":"Ben"},{"number":29}]}""",
            outcome = "refused",
        )
        queue.show(putAna)

        pick(washer2)
        queue.wasDone()
        val state = queue.state.first { !it.busy && (it.sheet as? QueueSheet.PickMachine)?.taken?.runs == true }

        val both = listOf(OrderLabel(28, "Ben"), OrderLabel(29, null))
        assertEquals(putAna.copy(taken = Taken(Ref("w2", "Washer 2"), both, runs = true)), state.sheet)
    }

    @Test
    fun f017_as1_7_an_order_that_only_the_server_knows_of_is_asked_about_with_the_machine_that_runs() = test {
        shop.answerRecords("""{"message":"Cy is in Washer 1.","code":"machine_taken","others":[{"number":29,"name":"Cy"}]}""", outcome = "refused")
        queue.show(putAna)

        pick(washer1, washer1Runs)
        queue.allIn()
        val state = queue.state.first { !it.busy && (it.sheet as? QueueSheet.PickMachine)?.taken?.others.orEmpty().isNotEmpty() }

        assertEquals(putAna.copy(taken = Taken(Ref("w1", "Washer 1"), listOf(OrderLabel(29, "Cy")), runs = true)), state.sheet)
    }

    @Test
    fun f017_as1_8_on_the_way_back_nothing_is_recorded_and_another_can_be_picked() = test {
        shop.server.close()
        queue.show(putAna)

        pick(washer1, washer1Runs)
        queue.show(putAna)
        assertEquals(emptyList<Entry>(), kept())
        pick(washer3, washer1Runs)
        recorded()

        assertEquals(marked(Mark(QueueStep.PutIn, wash, Ref("w3", "Washer 3"))), kept().single())
    }

    @Test
    fun f017_as1_9_a_wrong_machine_is_corrected_to_one_that_runs() = test {
        shop.server.close()
        val picking = QueueSheet.PickMachine(ben.which, wash, wrong = true)
        queue.show(picking)

        pick(washer1, washer1Runs)
        assertEquals(picking.copy(taken = Taken(Ref("w1", "Washer 1"), others = emptyList(), runs = true)), queue.state.value.sheet)
        queue.allIn()
        recorded()

        assertEquals(Mark(QueueStep.Move, wash, Ref("w1", "Washer 1"), running = Running.InIt), (kept().single() as Entry.OrderMarked).steps.single())
    }

    @Test
    fun f017_offline_nobody_is_asked_if_a_machine_runs() = test {
        shop.server.close()
        queue.show(putAna)

        pick(washer1, MachineStates(null, offline = true))
        recorded()

        assertEquals(marked(Mark(QueueStep.PutIn, wash, Ref("w1", "Washer 1"))), kept().single())
    }

    private val Order.which get() = Which(id = id)

    private val putAna = QueueSheet.PickMachine(Which(id = "o27"), wash, wrong = false)

    /** Taps [machine] in the list, as it is with [states]. */
    private fun pick(machine: Machine, states: MachineStates = MachineStates.NotKnown) = with(queue.state.value) {
        queue.pick(pickable(machine.kind, sheet!!, states).single { it.machine == machine })
    }

    private fun marked(vararg steps: Mark) = Entry.OrderMarked(ana.which, after = null, steps.toList())

    private suspend fun kept(): List<Entry> = shop.records.records.first().mapNotNull { it.entry() }

    /** After the step is on the tablet or the server. */
    private suspend fun recorded(): QueueScreenState = queue.state.first { !it.busy && it.done != null }

    /** With 27 to wash, and 28 in Washer 2. */
    private fun test(body: suspend TestScope.() -> Unit) = runTest(timeout = 20.seconds) {
        shop.container.clock.heard(1_000_000)
        shop.hasInQueue(ana, ben)
        shop.container.cache.keep(Answer.Prices, ApiResult.Ok(Catalogue(emptyList(), listOf(washer2, washer1, washer3, dryer1)), through = 0))
        queue = QueueViewModel(shop.container)
        queue.state.first { it.orders.size == 2 && it.machines.size == 4 }
        body()
    }
}
