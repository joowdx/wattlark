package app.wattlark.attendant.queue

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.OrderNumberList
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.FakeTablet
import app.wattlark.attendant.records.KeptRecord
import app.wattlark.attendant.records.MadeClock
import app.wattlark.attendant.records.MemoryRecordStore
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.RecordState
import app.wattlark.attendant.records.Seller
import app.wattlark.attendant.records.ShopCache
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.madeBy
import java.io.IOException
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class OrderNumbersTest {
    private val disk = MemoryRecordStore.Disk()
    private val tablet = FakeTablet()
    private var store = MemoryRecordStore(disk)
    private var cache = cache()
    private var answer: suspend () -> ApiResult<OrderNumberList> = { given(200L..399L) }
    private var asked = 0
    private var numbers = numbers()

    @Test
    fun f014_as6_6_each_order_gets_the_lowest_number_that_is_left() = runTest {
        kept(27, 28, 31)

        assertEquals(27L, numbers.next.first())
        sold(27)
        assertEquals(28L, numbers.next.first())
        sold(28)
        assertEquals(31L, numbers.next.first())
    }

    @Test
    fun f014_as6_6_no_number_is_used_twice_after_the_app_was_stopped() = runTest {
        kept(27, 28)
        sold(27)

        store = MemoryRecordStore(disk)
        cache = cache()

        assertEquals(28L, numbers().next.first())
    }

    @Test
    fun f014_as6_6_a_list_that_arrives_late_brings_no_used_number_back() = runTest {
        kept(27, 28)
        val slow = CompletableDeferred<Unit>()
        answer = {
            slow.await()
            given(27L..226L, through = 0)
        }
        launch { numbers.fill() }
        runCurrent()
        val sale = sold(27)
        assertEquals("while the sale waits", 28L, numbers.next.first())

        cache.held(sale)
        store.sent(sale)
        slow.complete(Unit)
        runCurrent()

        assertEquals("after the server has it", 28L, numbers.next.first())
    }

    @Test
    fun f014_as6_6_more_numbers_are_asked_for_below_150() = runTest {
        kept(*(1L..150L).toList().toLongArray())
        numbers.fill()
        assertEquals(0, asked)

        sold(1)
        numbers.fill()

        assertEquals(1, asked)
        assertEquals(200L, numbers.next.first())
    }

    @Test
    fun f014_as6_6_without_an_answer_the_numbers_stay_until_none_is_left() = runTest {
        assertNull(numbers.next.first())
        kept(27)
        answer = { ApiResult.Unreachable(IOException()) }

        numbers.fill()

        assertEquals(27L, numbers.next.first())
        sold(27)
        assertNull(numbers.next.first())
    }

    private fun given(all: LongRange, through: Long = 1) = ApiResult.Ok(OrderNumberList(all.toList()), through)

    private suspend fun kept(vararg numbers: Long) = cache.keep(Answer.OrderNumbers, ApiResult.Ok(OrderNumberList(numbers.toList()), through = 0))

    private suspend fun sold(number: Long): KeptRecord {
        val enrolment = store.enrolments().lastOrNull() ?: store.enrol("p1", "phone-token", Ref("s1", "Main St"), ServerAddress("192.168.1.20", 8731, "pin"))
        val sale = Entry.SaleMade(Which(id = "shift1"), Paid.Cash, listOf(Entry.SaleMade.Line(Ref("wash", "Wash"), ItemKind.Washer, null, 1, 6_000)), number)
        return store.add(enrolment, sale.madeBy(Seller("sign-in-1", Ref("u1", "Ana")), tablet), RecordState.Waiting)
    }

    private fun cache() = ShopCache(store, MadeClock(store, tablet, CoroutineScope(UnconfinedTestDispatcher())))

    private fun numbers() = OrderNumbers(cache, store) {
        asked++
        answer()
    }
}
