package app.wattlark.attendant.records

import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Machine
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.api.Stock
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

@OptIn(ExperimentalCoroutinesApi::class)
class ShopCacheTest {
    private val disk = MemoryRecordStore.Disk()
    private val tablet = FakeTablet()
    private val prices = Catalogue(
        listOf(CatalogueItem("wash", "Regular wash", ItemKind.Washer, 6_000)),
        listOf(Machine("w1", "Washer 1", MachineKind.Washer)),
    )
    private val shift = Shift("shift1", openedMs = 1, openedBy = Ref("u1", "Ana"), floatMinor = 50_000)

    @Test
    fun f013_cache_gives_the_last_answer_with_its_time_after_the_app_was_stopped() = runTest {
        val cache = cache()
        cache.keep(Answer.Prices, ApiResult.Ok(prices.copy(items = emptyList()), through = 3))
        tablet.elapsed += 5_000
        cache.keep(Answer.Prices, ApiResult.Ok(prices, through = 4))

        assertEquals(LastAnswer(prices, through = 4, receivedMs = 1_005_000), cache().last(Answer.Prices))
        assertNull(cache.last(Answer.Units))
    }

    @Test
    fun f013_cache_keeps_the_shift_of_each_attendant_apart() = runTest {
        val cache = cache()
        cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shift, through = 4))

        assertEquals(shift, cache.last(Answer.OpenShift("u1"))?.value)
        assertNull(cache.last(Answer.OpenShift("u2")))
        cache.drop(Answer.OpenShift("u1"), seen = cache.last(Answer.OpenShift("u1")))
        assertNull(cache.last(Answer.OpenShift("u1")))
    }

    @Test
    fun f013_cache_leaves_out_what_this_app_cannot_read() = runTest {
        MemoryRecordStore(disk).keep("units", Cached("""{"items":"another shape"}""", 0, 0))

        assertNull(cache().last(Answer.Units))
    }

    @Test
    fun f013_cache_does_not_stop_the_app_when_the_tablet_is_full() = runTest {
        val cache = cache()
        disk.full = true

        cache.keep(Answer.Units, ApiResult.Ok(Stock(emptyList()), through = 0))

        assertEquals(Stock(emptyList()), cache.last(Answer.Units)?.value)
        assertNull(cache().last(Answer.Units))
    }

    @Test
    fun f013_cache_keeps_the_newer_of_two_answers_that_crossed() = runTest {
        val cache = cache()
        cache.keep(Answer.Prices, ApiResult.Ok(prices, through = 4))

        cache.keep(Answer.Prices, ApiResult.Ok(prices.copy(items = emptyList()), through = 3))

        assertEquals(prices, cache.last(Answer.Prices)?.value)
    }

    private fun cache(): ShopCache {
        val store = MemoryRecordStore(disk)
        val clock = MadeClock(store, tablet, CoroutineScope(UnconfinedTestDispatcher()))
        clock.heard(1_000_000 + tablet.elapsed - 1_000)
        return ShopCache(store, clock)
    }
}
