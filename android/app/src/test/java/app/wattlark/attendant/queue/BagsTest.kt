package app.wattlark.attendant.queue

import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.washAndDry
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class BagsTest {
    @Test
    fun f014_as2_10_each_wash_has_a_bag_with_its_own_dry() {
        val bags = order(washes = 2, dries = 2, step(QueueStep.PutIn, wash(1))).bags

        assertEquals(wash(1), bags[0].inside?.run)
        assertEquals("its wash comes first", dry(1), bags[0].waiting?.run)
        assertNull(bags[1].inside)
        assertEquals(wash(2), bags[1].waiting?.run)
    }

    @Test
    fun f014_as2_10_the_last_dry_is_for_every_wash_above_it() {
        val bags = order(
            washes = 2, dries = 1,
            step(QueueStep.PutIn, wash(1)), step(QueueStep.TakeOut, wash(1)), step(QueueStep.PutIn, wash(2)),
            step(QueueStep.TakeOut, wash(2)), step(QueueStep.PutIn, dry(1)),
        ).bags

        assertEquals(listOf(dry(1), dry(1)), bags.map { it.dry?.run })
        assertEquals("only one bag has its steps", listOf(dry(1), null), bags.map { it.inside?.run })
    }

    @Test
    fun f014_as2_10_an_order_with_only_dries_has_a_bag_for_each() {
        val bags = order(washes = 0, dries = 2).bags

        assertEquals(listOf(1, 2), bags.map { it.no })
        assertEquals(listOf(dry(1), dry(2)), bags.map { it.waiting?.run })
    }

    @Test
    fun f018_as7_1_a_load_has_the_names_of_its_wash_and_its_dry() {
        val items = listOf(SoldItem(ItemKind.Washer, "Wash", 1), SoldItem(ItemKind.Washer, "Hot wash", 1), SoldItem(ItemKind.Dryer, "Dry", 1))
        val order = Order("o1", number = 27, soldMs = 1_000, items = items)

        val names = order.now(emptyList()).bags.map { bag -> bag.runs.map { order.nameOf(it.run) } }

        assertEquals(listOf(listOf("Wash", "Dry"), listOf("Hot wash", "Dry")), names)
    }

    private var steps = 0

    private fun step(step: QueueStep, run: Run) = (++steps).let { OrderEntry("e$it", "k$it", step, run, Ref("m${run.kind}${run.no}", "M"), tsMs = 1_000L + it) }

    private fun order(washes: Long, dries: Long, vararg entries: OrderEntry) =
        Order("o1", number = 27, soldMs = 1_000, items = washAndDry(washes, dries), entries = entries.toList()).now(emptyList())

    private fun wash(no: Int) = Run(MachineKind.Washer, no)

    private fun dry(no: Int) = Run(MachineKind.Dryer, no)
}
