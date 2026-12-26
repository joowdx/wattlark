package app.wattlark.attendant.records

import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.PaymentReference
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.ReferenceSource
import app.wattlark.attendant.device.ServerAddress
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class WaitingSalesTest {
    private val store = MemoryRecordStore()
    private val tablet = FakeTablet()
    private val clock = MadeClock(store, tablet, CoroutineScope(UnconfinedTestDispatcher()))
    private val waiting = WaitingSales(store, clock)

    @Test
    fun f014_as8_8_a_reference_of_a_payment_that_waits_is_found_until_it_is_taken_back() = runTest {
        clock.heard(1_000_000)
        made(Entry.SaleMade(SHIFT, by("REF111"), listOf(Entry.SaleMade.Line(Ref("wash", "Wash"), ItemKind.Washer, 1, 6_000))))
        val payment = made(Entry.OrderPaid(Which(id = "o1"), 27, SHIFT, by("REF222"), 14_000))

        assertEquals(6_000L, waiting.withReference("REF111")?.totalMinor)
        assertEquals(WaitingSale(14_000, 1_000_000), waiting.withReference("REF222"))
        assertNull(waiting.withReference("REF333"))

        made(Entry.UndoAsked(Which(key = payment), "Wrong order"))
        assertNull(waiting.withReference("REF222"))
    }

    @Test
    fun f014_as8_8_the_void_of_an_order_frees_the_reference_of_its_later_payment() = runTest {
        clock.heard(1_000_000)
        made(Entry.OrderPaid(Which(id = "o1"), 27, SHIFT, by("REF222"), 14_000))

        made(Entry.VoidAsked(Which(id = "sale1"), "Wrong items", Which(id = "o1")))

        assertNull(waiting.withReference("REF222"))
    }

    @Test
    fun f024_as6_1_the_total_of_a_sale_that_waits_has_its_add_ons() = runTest {
        clock.heard(1_000_000)
        val repellent = Entry.SaleMade.AddOn(piece = 1, Ref("water", "Water Repellent"), ItemKind.Service, 1, 12_000)
        val shoes = Entry.SaleMade.Line(Ref("deep", "Deep Cleaning"), ItemKind.Service, 1, 29_900, addOns = listOf(repellent))
        made(Entry.SaleMade(SHIFT, by("REF111"), listOf(shoes)))

        assertEquals(41_900L, waiting.withReference("REF111")?.totalMinor)
    }

    private fun by(reference: String) = Paid.By(Ref("maya", "Maya"), "v1", PaymentReference(reference, ReferenceSource.Typed))

    private suspend fun made(entry: Entry): String {
        val enrolment = store.enrolments().lastOrNull() ?: store.enrol("p1", "phone-token", Ref("s1", "Main St"), ServerAddress("192.168.1.20", 8731, "pin"))
        return store.add(enrolment, entry.madeBy(Seller("sign-in-1", Ref("u1", "Ana")), tablet), RecordState.Waiting).made.key
    }

    private companion object {
        val SHIFT = Which(id = "shift1")
    }
}
