package app.wattlark.attendant.records

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.CodeKind
import app.wattlark.attendant.api.Family
import app.wattlark.attendant.api.FamilyOption
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.LaterPayment
import app.wattlark.attendant.api.Machine
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.OfferedAddOn
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.OrderRef
import app.wattlark.attendant.api.PaymentCode
import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.api.PaymentMethods
import app.wattlark.attendant.api.Queue
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.api.ShopQueue
import app.wattlark.attendant.api.StepOfQueue
import app.wattlark.attendant.api.Stock
import app.wattlark.attendant.api.StockEntries
import app.wattlark.attendant.api.StockEntry
import app.wattlark.attendant.api.StockEntryLine
import app.wattlark.attendant.api.StockEntryType
import app.wattlark.attendant.api.StockItem
import app.wattlark.attendant.api.USUAL_KINDS
import app.wattlark.attendant.api.UnpaidOrder
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.washAndDry
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.encodeToJsonElement
import kotlinx.serialization.json.jsonObject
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
    private fun withShoes(icon: String, colour: Int) =
        prices.copy(items = listOf(CatalogueItem("shoes", "Shoe cleaning", ItemKind.Service, 25_000, icon = icon, colour = colour)))

    private val shift = Shift("shift1", openedMs = 1, openedBy = Ref("u1", "Ana"), floatMinor = 50_000)

    private val shoes = ShopQueue("q1", "Shoes", original = true, hasServices = true, steps = listOf(StepOfQueue("s1", "To do"), StepOfQueue("q1", "Cleaning", place = 1)))

    @Test
    fun f028_sc007_another_setup_reads_the_price_list_again_and_only_then() = runTest {
        var asked = 0
        val cache = cache()
        val setup = FollowedSetup(cache) {
            asked += 1
            ApiResult.Ok(prices.copy(queues = listOf(shoes.copy(name = "Shoes $asked"))), through = 0)
        }

        setup.follow(null)
        assertEquals("a server without it says nothing", 0, asked)
        repeat(2) { setup.follow(4) }
        assertEquals("Shoes 1", cache.last(Answer.Prices)?.value?.queues?.single()?.name)
        setup.follow(5)

        assertEquals("Shoes 2", cache.last(Answer.Prices)?.value?.queues?.single()?.name)
        assertEquals(2, asked)
    }

    @Test
    fun f028_sc007_without_an_answer_it_is_asked_again_at_the_next_contact() = runTest {
        val answers = ArrayDeque(listOf<ApiResult<Catalogue>>(ApiResult.Unreachable(java.io.IOException()), ApiResult.Ok(prices, through = 0)))
        val cache = cache()
        val setup = FollowedSetup(cache) { answers.removeFirst() }

        repeat(3) { setup.follow(4) }

        assertEquals(prices, cache.last(Answer.Prices)?.value)
    }

    @Test
    fun f028_as1_2_the_new_name_is_there_after_the_app_was_stopped_without_a_connection() = runTest {
        FollowedSetup(cache()) { ApiResult.Ok(prices.copy(queues = listOf(shoes)), through = 0) }.follow(4)

        assertEquals(listOf(shoes), cache().last(Answer.Prices)?.value?.queues)
    }

    @Test
    fun f028_what_the_version_before_kept_has_no_queues_and_the_usual_order() = runTest {
        MemoryRecordStore(disk).keep("prices", Cached("""{"items":[],"machines":[]}""", 0, 0))
        MemoryRecordStore(disk).keep("queue", Cached("""{"revision":4,"orders":[]}""", 0, 0))

        val read = cache().last(Answer.Prices)!!.value

        assertEquals(emptyList<ShopQueue>() to USUAL_KINDS, read.queues to read.kinds)
        assertEquals(Queue(4, emptyList()), cache().last(Answer.InQueue)?.value)
    }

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
    fun f016_as5_2_a_new_price_list_replaces_the_picture_of_an_item() = runTest {
        val cache = cache()
        cache.keep(Answer.Prices, ApiResult.Ok(withShoes(icon = "stars", colour = 12), through = 0))
        cache.keep(Answer.Prices, ApiResult.Ok(withShoes(icon = "shoe", colour = 1), through = 0))

        assertEquals(withShoes(icon = "shoe", colour = 1), cache.last(Answer.Prices)?.value)
    }

    @Test
    fun f016_as5_3_the_pictures_last_received_are_there_after_the_app_was_stopped() = runTest {
        cache().keep(Answer.Prices, ApiResult.Ok(withShoes(icon = "shoe", colour = 1), through = 0))

        val shoes = cache().last(Answer.Prices)?.value?.items?.single()
        assertEquals("shoe", shoes?.icon)
        assertEquals(1, shoes?.colour)
    }

    @Test
    fun f015_cache_has_the_payment_methods_after_the_app_was_stopped() = runTest {
        val coded = PaymentMethod("maya", "v1", "Maya", asksReference = true, PaymentCode("0002", CodeKind.Personal, fullName = "Ana Reyes", takesAmount = false))
        val methods = PaymentMethods(3, listOf(coded, PaymentMethod("bpi", "v2", "BPI", asksReference = true, number = "0917 555 0123")))

        cache().keep(Answer.Methods, ApiResult.Ok(methods, through = 0))

        assertEquals(methods, cache().last(Answer.Methods)?.value)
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
    fun f021_as3_1_what_an_item_asks_for_is_there_after_the_app_was_stopped() = runTest {
        val asking = prices.copy(items = prices.items.map { it.copy(asksPhoto = Asks.Optional, asksName = Asks.Required, tracked = true) })

        cache().keep(Answer.Prices, ApiResult.Ok(asking, through = 0))

        assertEquals(asking, cache().last(Answer.Prices)?.value)
    }

    /** The version before knew of nothing to ask for. */
    @Test
    fun f021_as3_3_a_price_list_kept_by_the_version_before_asks_for_nothing() = runTest {
        val kept = """{"items":[{"id":"wash","name":"Regular wash","kind":"washer","price_minor":6000}],"machines":[{"id":"w1","name":"Washer 1","kind":"washer"}]}"""
        MemoryRecordStore(disk).keep("prices", Cached(kept, 0, 0))

        assertEquals(prices, cache().last(Answer.Prices)?.value)
        assertEquals(Triple(Asks.No, Asks.No, false), prices.items.single().run { Triple(asksPhoto, asksName, tracked) })
    }

    /** The app of 024 kept the add-ons as ids, and knew of no variants. */
    @Test
    fun f025_as7_1_a_price_list_kept_by_the_version_before_still_has_its_add_ons() = runTest {
        val kept = """{"items":[{"id":"shoe","name":"Shoe cleaning","kind":"service","price_minor":25000,"add_ons":["wr"]},
            {"id":"wr","name":"Water Repellent","kind":"product","price_minor":6000,"sold":"add_on"}],"machines":[]}"""
        MemoryRecordStore(disk).keep("prices", Cached(kept, 0, 0))

        val read = cache().last(Answer.Prices)!!.value

        assertEquals(listOf(OfferedAddOn("wr")), read.items.first().addOns)
        assertEquals(emptyList<Family>(), read.families)
        assertNull(read.items.first().family)
    }

    @Test
    fun f025_as7_1_the_variants_last_received_are_there_after_the_app_was_stopped() = runTest {
        val answer = """{"items":[{"id":"deep","name":"Shoe Cleaning, Deep","kind":"service","price_minor":29900,"family":"shoe","values":["d"],
            "add_ons":[{"id":"wr","not_for":["d"]},{"id":"laces","not_for":[]}]}],"machines":[],
            "families":[{"id":"shoe","name":"Shoe Cleaning","options":[{"id":"type","name":"Type","values":[{"id":"d","name":"Deep"}]}]}]}"""
        val received = ApiJson.decodeFromString<Catalogue>(answer)

        cache().keep(Answer.Prices, ApiResult.Ok(received, through = 0))
        val read = cache().last(Answer.Prices)!!.value

        assertEquals(received, read)
        assertEquals(listOf(Family("shoe", "Shoe Cleaning", listOf(FamilyOption("type", "Type", listOf(Ref("d", "Deep")))))), read.families)
        assertEquals("shoe" to listOf("d"), read.items.single().run { family to values })
        assertEquals(listOf(OfferedAddOn("wr", notFor = listOf("d")), OfferedAddOn("laces")), read.items.single().addOns)
    }

    /** The version before did not keep what an order was sold as. */
    @Test
    fun f018_a_shift_kept_by_the_version_before_is_read() = runTest {
        val kept = """{"id":"shift1","opened_ms":1,"opened_by":{"id":"u1","name":"Ana"},"float_minor":50000,"sales":[],
            "earlier":[{"id":"p1","key":"k1","order":{"id":"o1","number":27},"ts_ms":5,"amount_minor":14000}],
            "not_paid":[{"order":{"id":"o2","number":28},"total_minor":6000}]}"""
        MemoryRecordStore(disk).keep("open_shift:u1", Cached(kept, 0, 0))

        val read = cache().last(Answer.OpenShift("u1"))?.value

        assertEquals(listOf(LaterPayment("p1", "k1", OrderRef("o1", 27), tsMs = 5, amountMinor = 14_000, sale = null)), read?.earlier)
        assertEquals(listOf(UnpaidOrder(OrderRef("o2", 28), 6_000, sale = null)), read?.notPaid)
    }

    /** Its orders only say how many washes and dries they have, so the queue is asked for again. */
    @Test
    fun f018_a_queue_kept_by_the_version_before_is_left_out() = runTest {
        val kept = """{"revision":4,"orders":[{"id":"o1","number":27,"sold_ms":1,"washes":1,"dries":0,"machines":[]}]}"""
        MemoryRecordStore(disk).keep("queue", Cached(kept, 0, 0))

        assertNull(cache().last(Answer.InQueue))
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

    @Test
    fun f013_cache_has_the_last_count_of_an_entry_that_was_sent() = runTest {
        val store = MemoryRecordStore(disk)
        val enrolment = store.enrol("p1", "phone-token", Ref("s1", "Main St"), ServerAddress("192.168.1.20", 8731, "pin"))
        val counted = Entry.StockMoved(StockEntryType.Count, listOf(StockEntryLine("soap", counted = 1)))
        val record = store.add(enrolment, counted.madeBy(Seller("sign-in-1", Ref("u1", "Ana")), tablet), RecordState.Waiting)
        val cache = cache()
        cache.keep(Answer.Units, ApiResult.Ok(soap(onHand = 10), through = 0))

        val stored = StockEntries(listOf(StockEntry("e1", "soap", "count", delta = -9, counted = 1, expected = 10, tsMs = 1_234)), mapOf("soap" to 1))
        cache.include(record, ApiJson.encodeToJsonElement(stored).jsonObject)

        val soap = cache.last(Answer.Units)!!.value.items.single()
        assertEquals(1L to 1_234L, soap.onHand to soap.lastCountMs)
    }

    /** The new data has none of the tablet's records, and the server still says that it had them all. */
    @Test
    fun f017_as3_7_after_a_rebuild_the_new_answers_take_the_place_of_the_old_ones() = runTest {
        val order = Order("o1", number = 27, soldMs = 1_000, items = washAndDry(1, 0), machines = emptyList())
        val cache = cache()
        cache.keep(Answer.InQueue, ApiResult.Ok(Queue(revision = 5_000, listOf(order)), through = 21))
        cache.keep(Answer.Units, ApiResult.Ok(soap(onHand = 0), through = 21))

        val empty = Queue(revision = 9_000, emptyList())
        cache.keep(Answer.InQueue, ApiResult.Ok(empty, through = 21))
        cache.keep(Answer.Units, ApiResult.Ok(soap(onHand = 7), through = 21))

        assertEquals(empty, cache.last(Answer.InQueue)?.value)
        assertEquals(soap(onHand = 7), cache.last(Answer.Units)?.value)
    }

    private fun soap(onHand: Long) = Stock(listOf(StockItem("soap", "Detergent", "sachet", onHand, low = false, belowZero = false)))

    private fun cache(): ShopCache {
        val store = MemoryRecordStore(disk)
        val clock = MadeClock(store, tablet, CoroutineScope(UnconfinedTestDispatcher()))
        clock.heard(1_000_000 + tablet.elapsed - 1_000)
        return ShopCache(store, clock)
    }
}
