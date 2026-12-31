package app.wattlark.attendant

import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.test.ext.junit.runners.AndroidJUnit4
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Load
import app.wattlark.attendant.api.LoadState
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.PackageLine
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.ui.home.HomeScreen
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/** The orders on their way through the shop, on the Queue tab (014 US1, US2). */
@RunWith(AndroidJUnit4::class)
class QueueTest : ScreenTest() {
    private val now = System.currentTimeMillis()
    private val washer2 = Ref("w2", "Washer 2")
    private val ana = Order("o27", number = 27, name = "Ana", soldMs = now - 25 * MINUTE, items = washAndDry(1, 1), machines = emptyList())
    private val ben = Order(
        "o28", number = 28, name = "Ben", soldMs = now - 60 * MINUTE, items = washAndDry(1, 0), owedMinor = 14_000,
        entries = listOf(OrderEntry("e1", "k1", QueueStep.PutIn, Run(MachineKind.Washer, 1), washer2, tsMs = now - 50 * MINUTE)),
        machines = listOf(Load(Run(MachineKind.Washer, 1), "w2", LoadState.Finished, sinceMs = now - 12 * MINUTE, again = false)),
    )

    private fun inFull(kind: ItemKind, name: String) = SoldItem(kind, name, 1, inPackage = "Full", packageLine = PackageLine(1, "full", 1))

    private val carla = Order(
        "o33", number = 33, name = "Carla", soldMs = now - 5 * MINUTE,
        items = listOf(
            inFull(ItemKind.Washer, "Wash"), inFull(ItemKind.Dryer, "Dry"),
            inFull(ItemKind.Product, "Surf"), SoldItem(ItemKind.Washer, "Hot wash", 1), SoldItem(ItemKind.Service, "Folding", 2),
        ),
        machines = emptyList(),
    )

    @Test
    fun f014_as1_2_after_a_sale_the_number_is_shown_and_the_wash_can_be_put_in_a_machine() {
        shop.answer("POST records/sale", TestShop.SALE)
        showHome()
        tap(spoken("Regular wash"))
        tap(button("Pay"))
        type("Name on the bag (optional)", "Carla")
        tap(button("Confirm ₱\u00A060.00"))

        see("Write 27 on the bag")
        see("Carla")
        tap(button("Put in a machine"))

        see(tab("Queue")).assertIsSelected()
        see("Put in a washer")
        see(spoken("Washer 1"))
        see("27 Carla")
    }

    @Test
    fun f014_as2_1_the_orders_are_by_stage_and_each_says_how_it_is() {
        openQueue(ana, ben)

        see(spoken("To wash, 1"))
        see(spoken("Order 27, Ana, to wash, Wash, Dry, Waiting 25 minutes"))
        see(spoken("Washing, 1"))
        see(spoken("Order 28, Ben, washing, Wash in Washer 2, finished 12 minutes ago, Not paid ₱\u00A0140.00"))
        gone(spoken("To dry"))
    }

    /** One wash and one dry from bag to customer: four steps, each in at most three taps. */
    @Test
    fun f014_sc002_an_order_is_through_the_shop_in_four_steps() {
        openQueue(ana)
        shop.cutOff()
        see("Changes from other tablets may be missing.")

        step("27 is in Washer 1", spoken("Order 27"), button("Put in a washer"), spoken("Washer 1"))
        see(spoken("Order 27, Ana, washing, Dry, Wash in Washer 1"))
        step("27 is in Dryer 2", spoken("Order 27"), button("Put in a dryer"), spoken("Dryer 2"))
        see(spoken("Order 27, Ana, drying, Dry in Dryer 2"))
        step("27 is packed", spoken("Order 27"), button("Packed"))
        see(spoken("Order 27, Ana, ready"))
        step("Order 27: released", spoken("Order 27"), sheetButton("Release"))

        see("Nothing in the queue.")
    }

    @Test
    fun f014_as2_7_an_order_that_is_in_the_machine_is_asked_about() {
        openQueue(ana, ben)
        shop.cutOff()
        see("Changes from other tablets may be missing.")
        tap(spoken("Order 27"))
        tap(button("Put in a washer"))
        tap(spoken("Washer 2, "))

        see("28 Ben is in Washer 2.")
        see(button("Both are in it"))
        tap(button("Ben's clothes were taken out"))

        see(spoken("Order 27, Ana, washing, Dry, Wash in Washer 2"))
        see(spoken("To fold and pack, 1"))
    }

    @Test
    fun f014_as2_12_a_machine_that_was_started_again_is_asked_about() {
        openQueue(ben.copy(machines = listOf(Load(Run(MachineKind.Washer, 1), "w2", LoadState.Running, sinceMs = now - MINUTE, again = true))))

        see(spoken("Order 28, Ben, washing, Taken out of Washer 2, or still in it?"))
        shop.cutOff()
        tap(spoken("Order 28"))
        see(sheetButton("Taken out"))
        tap(button("Still in it"))
        see("28 is in Washer 2")
    }

    /** Two washes in one washer: it started again after the first, and the second went in with that run. */
    @Test
    fun f017_as1_5_only_the_load_that_the_machine_is_done_with_is_asked_about() {
        val washes = listOf(Run(MachineKind.Washer, 1), Run(MachineKind.Washer, 2))
        openQueue(
            ben.copy(
                items = washAndDry(2, 0),
                entries = washes.map { OrderEntry("e${it.no}", "k${it.no}", QueueStep.PutIn, it, washer2, tsMs = now - 50 * MINUTE) },
                machines = washes.map { Load(it, "w2", LoadState.Running, sinceMs = now - MINUTE, again = it.no == 1) },
            ),
        )

        see(spoken("Order 28, Ben, washing, Taken out of Washer 2, or still in it?, Wash in Washer 2, running"))
        tap(spoken("Order 28"))
        compose.onAllNodes(button("Still in it")).assertCountEquals(1)
        see(spoken("Taken out, Wash, load 2"))
        gone(spoken("Taken out, Wash, load 1"))
    }

    @Test
    fun f014_packing_asks_for_what_was_not_marked() {
        openQueue(ana)
        shop.cutOff()
        tap(spoken("Order 27"))
        tap(button("Packed"))
        see("Which washer was Wash in?")
        tap(spoken("Washer 1"))
        see("Which dryer was Dry in?")
        tap(button("It was not dried"))
        see(button("Save")).assertIsNotEnabled()
        type("Reason", "Hung outside")
        tap(button("Save"))

        see("27 is packed")
        see(spoken("Order 27, Ana, ready"))
    }

    @Test
    fun f014_as2_10_each_load_of_an_order_has_its_own_steps() {
        openQueue(ana.copy(items = washAndDry(2, 2)))
        shop.cutOff()
        tap(spoken("Order 27"))
        see("Load 1 · Wash, Dry")
        tap(spoken("Put in a washer, Wash, load 2"))
        tap(spoken("Washer 1"))

        see(spoken("Order 27, Ana, to wash, Wash, 2 × Dry, 1 of 2 washes started, Wash in Washer 1"))
    }

    @Test
    fun f018_as7_1_a_row_names_what_is_left_and_how_many_names_have_no_room() {
        openQueue(ana.copy(items = (1..9).map { SoldItem(ItemKind.Washer, "Wash for blankets $it", 1) }), ben)

        see(spoken("Order 27, Ana, to wash, Wash for blankets 1, Wash for blankets 2"))
        val more = compose.onNode(hasText("more", substring = true), useUnmergedTree = true).fetchSemanticsNode()
        val said = more.config[SemanticsProperties.Text].single().text
        assertTrue(said, Regex("""\+[1-8] more""").matches(said))
    }

    @Test
    fun f018_as7_2_an_order_lists_all_that_was_bought_without_amounts() {
        openQueue(carla)
        shop.cutOff()
        see("Changes from other tablets may be missing.")
        tap(spoken("Order 33"))

        see(hasText("Bought") and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading))
        val lines = listOf("Full" to 1, "Wash" to 1, "Dry" to 1, "Surf" to 1, "Hot wash" to 1, "Folding" to 2)
            .map { (name, quantity) -> hasText(name) and hasText("× $quantity") and hasAnyAncestor(isDialog()) }
        val tops = lines.map { topOf(it) }
        assertEquals(tops.sorted(), tops)
        gone(hasText("₱", substring = true) and hasAnyAncestor(isDialog()))
        see("Load 2 · Hot wash, Dry")
        see(spoken("Not done, Hot wash, load 2"))
    }

    @Test
    fun f018_as7_3_after_a_sale_without_the_server_it_is_asked_which_one_goes_in_at_large_text() {
        shop.answer("GET catalogue", TestShop.CATALOGUE.replace("""{"items":[""", """{"items":[{"id":"hot","name":"Hot wash","kind":"washer","price_minor":9000},"""))
        showSmallest { HomeScreen(shop.container) }
        see(spoken("Hot wash"))
        shop.cutOff()
        tap(spoken("Hot wash"))
        tap(spoken("Regular wash"))
        tap(button("Pay"))
        tap(button("Confirm ₱\u00A0150.00"))
        tap(button("Put in a machine"))

        see(hasText("Which one goes in a washer?") and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading))
        see(sheetButton("Hot wash")).assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button))
        tap(sheetButton("Regular wash"))
        see("Put in a washer")
        tap(spoken("Washer 1"))

        see(spoken("Order 27, to wash, Hot wash, 1 of 2 washes started, Regular wash in Washer 1"))
    }

    @Test
    fun f014_a_step_is_taken_back_from_its_message_and_from_the_order() {
        openQueue(ana)
        shop.cutOff()
        repeat(2) { again ->
            tap(spoken("Order 27"))
            tap(button("Put in a washer"))
            tap(spoken("Washer 1"))
            see("27 is in Washer 1")
            if (again == 0) {
                tap(button("Undo"))
            } else {
                tap(spoken("Order 27"))
                tap(button("Undo last step"))
            }
            see(spoken("Order 27, Ana, to wash"))
        }
    }

    @Test
    fun f014_as1_3_a_name_is_written_later() {
        openQueue(ana.copy(name = null))
        shop.cutOff()
        tap(spoken("Order 27, to wash"))
        tap(button("Add a name"))
        see(button("Save")).assertIsNotEnabled()
        type("Name on bag 27", "Ana Cruz")
        tap(button("Save"))

        see(spoken("Order 27, Ana Cruz, to wash"))
    }

    @Test
    fun f014_as6_2_offline_the_machines_are_listed_without_states() {
        openQueue(ana)
        shop.cutOff()
        see("Changes from other tablets may be missing.")
        tap(spoken("Order 27"))
        tap(button("Put in a washer"))

        see("Machine states are not available while offline.")
        gone(spoken("Washer 2, "))
        goBackFrom(isDialog())
        gone(hasText("Put in a washer"))
    }

    @Test
    fun f014_as3_3_an_order_that_is_not_ready_is_released_for_a_reason() {
        openQueue(ana)
        shop.cutOff()
        tap(spoken("Order 27"))
        tap(sheetButton("Release"))
        see("Not done yet: Wash, Dry.")
        type("Why is it released now?", "Customer in a hurry")
        tap(button("Release anyway"))

        see("Order 27: released")
        see("Nothing in the queue.")
        type("Number or name", "ana")
        tap(spoken("Order 27, Ana, Released today"))
        see("Reason: Customer in a hurry")
        see("Not done: Wash, Dry")
    }

    @Test
    fun f014_as3_2_a_released_order_is_found_and_put_back() {
        val packed = OrderEntry("e2", "k2", QueueStep.Packed, tsMs = now - 40 * MINUTE)
        val released = OrderEntry("e3", "k3", QueueStep.Released, tsMs = now - 3 * DAY, by = "Carla")
        shop.hasReleased(ben.copy(entries = ben.entries.map { it.copy(tsMs = now - 4 * DAY) } + packed.copy(tsMs = now - 4 * DAY + 1) + released, machines = null))
        openQueue(ana)
        type("Number or name", "28")
        gone(spoken("Order 27"))
        shop.cutOff()
        tap(spoken("Order 28, Ben, Released"))
        see(", by Carla.")
        tap(button("Not released"))
        see("Why is it back?")
        type("Reason", "Wrong bag")
        tap(button("Put back in the queue"))

        see(spoken("Order 28, Ben, ready"))
        retype("Number or name", "99")
        see("No order found.")
    }

    @Test
    fun f017_as1_1_the_machines_that_run_are_last_under_their_own_heading() {
        openQueue(ana, ben)
        tap(spoken("Order 27"))
        tap(button("Put in a washer"))

        see(spoken("Washer 2, Running, 28 Ben"))
        see(hasText("Running") and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading))
        val tops = listOf(spoken("Washer 1, "), hasText("Running") and hasAnyAncestor(isDialog()), spoken("Washer 2, ")).map { topOf(it) }
        assertEquals(tops.sorted(), tops)
        gone(hasText("No washer is free."))
    }

    @Test
    fun f017_as1_1_when_no_washer_is_free_the_list_says_so() {
        shop.answer("GET machine-states", """{"machines":[{"id":"w1","running":true},{"id":"w2","running":true}]}""")
        openQueue(ana)
        tap(spoken("Order 27"))
        tap(button("Put in a washer"))

        see("No washer is free.")
        see(spoken("Washer 1, Running"))
    }

    @Test
    fun f017_as1_3_a_running_machine_asks_if_the_clothes_are_in_it_already() {
        openQueue(ana)
        tap(spoken("Order 27"))
        tap(button("Put in a washer"))
        tap(spoken("Washer 2, Running"))

        see("Washer 2 is running.")
        see(button("It has stopped"))
        tap(sheetButton("Back"))
        see(spoken("Washer 1, "))
        tap(spoken("Washer 2, Running"))
        shop.cutOff()
        tap(button("They are already in it"))

        see("27 is in Washer 2")
        see(spoken("Order 27, Ana, washing, Dry, Wash in Washer 2"))
    }

    @Test
    fun f017_as1_5_a_machine_that_runs_with_another_order_asks_once() {
        openQueue(ana, ben)
        tap(spoken("Order 27"))
        tap(button("Put in a washer"))
        tap(spoken("Washer 2, Running, 28 Ben"))

        see("Washer 2 is running with 28 Ben.")
        see(button("Both are in it"))
        shop.cutOff()
        tap(button("It has stopped, Ben's were taken out"))

        see(spoken("Order 27, Ana, washing, Dry, Wash in Washer 2"))
        see(spoken("To fold and pack, 1"))
    }

    private fun topOf(matcher: SemanticsMatcher) = see(matcher).fetchSemanticsNode().boundsInRoot.top

    private fun openQueue(vararg orders: Order) {
        shop.container.clock.heard(now)
        shop.hasInQueue(*orders)
        showHome()
        openTab("Queue")
    }

    private fun step(done: String, vararg taps: SemanticsMatcher) {
        assertTrue(taps.size <= 3)
        taps.forEach { tap(it) }
        see(done)
    }

    private companion object {
        const val MINUTE = 60_000L
        const val DAY = 24 * 60 * MINUTE
    }
}
