package app.wattlark.attendant.offline

import app.wattlark.attendant.R
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.StockEntryType
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.FakeTablet
import app.wattlark.attendant.records.KeptRecord
import app.wattlark.attendant.records.MadeTime
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.RecordState
import app.wattlark.attendant.records.Seller
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.madeBy
import app.wattlark.attendant.ui.offline.waitingRows
import org.junit.Assert.assertEquals
import org.junit.Test

class WaitingRowsTest {
    @Test
    fun f013_as2_4_each_record_says_what_when_and_who() {
        val entries = listOf(
            Entry.ShiftOpened(50_000),
            sale(),
            Entry.VoidAsked(Which(id = "sale1"), "Wrong item"),
            Entry.StockMoved(StockEntryType.StockIn, emptyList()),
            Entry.StockMoved(StockEntryType.WriteOff, emptyList()),
            Entry.StockMoved(StockEntryType.Count, emptyList()),
            Entry.ShiftClosed(Which(id = "shift1"), 60_000),
        )

        val rows = rows(entries.map { it to ana })

        assertEquals(
            listOf(
                R.string.waiting_shift_opened, R.string.waiting_sale, R.string.waiting_void_request, R.string.waiting_stock_in,
                R.string.waiting_write_off, R.string.waiting_count, R.string.waiting_shift_closed,
            ),
            rows.map { it.what },
        )
        assertEquals(entries.indices.map { MadeTime(it * 1_000L, certain = true) }, rows.map { it.time })
        assertEquals(setOf("Ana"), rows.map { it.attendant }.toSet())
    }

    @Test
    fun f013_as2_4_only_the_signed_in_attendants_sales_have_an_amount() {
        val rows = rows(listOf(sale() to ana, sale() to ben, Entry.ShiftOpened(50_000) to ana))

        assertEquals(listOf("Ana" to 7_500L, "Ben" to null, "Ana" to null), rows.map { it.attendant to it.amountMinor })
    }

    @Test
    fun f014_as6_1_steps_and_payments_of_orders_wait_too() {
        val order = Which(id = "o1")
        val rows = rows(
            listOf(
                Entry.OrderMarked(order, null, emptyList()) to ana,
                Entry.OrderNamed(order, "Carla") to ana,
                Entry.StepUndone(order, null, Which(id = "e1")) to ana,
                Entry.OrderPaid(order, 27, Which(id = "shift1"), Paid.Cash, 14_000) to ana,
                Entry.OrderPaid(order, 27, Which(id = "shift2"), Paid.Cash, 14_000) to ben,
                Entry.UndoAsked(Which(id = "p1"), "Wrong order") to ana,
            ),
        )

        val step = R.string.waiting_order_step
        assertEquals(listOf(step, step, step, R.string.waiting_payment, R.string.waiting_payment, R.string.waiting_undo_payment), rows.map { it.what })
        assertEquals(listOf(null, null, null, 14_000L, null, null), rows.map { it.amountMinor })
    }

    private fun rows(made: List<Pair<Entry, Ref>>) = waitingRows(
        made.mapIndexed { i, (entry, who) -> KeptRecord(1, i + 1L, RecordState.Waiting, entry.madeBy(Seller("sign-in", who), FakeTablet())) },
        made.indices.map { MadeTime(it * 1_000L, certain = true) },
        attendantId = ana.id,
    )

    private fun sale() = Entry.SaleMade(
        Which(id = "shift1"),
        Paid.Cash,
        lines = listOf(
            Entry.SaleMade.Line(Ref("wash", "Regular wash"), ItemKind.Washer, Ref("w1", "Washer 1"), 1, 6_000),
            Entry.SaleMade.Line(Ref("soap", "Detergent"), ItemKind.Product, null, 2, 750),
        ),
    )

    private companion object {
        val ana = Ref("u1", "Ana")
        val ben = Ref("u2", "Ben")
    }
}
