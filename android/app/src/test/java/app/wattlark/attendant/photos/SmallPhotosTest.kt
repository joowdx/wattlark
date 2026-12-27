package app.wattlark.attendant.photos

import app.wattlark.attendant.PlainCipher
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.ItemPhoto
import app.wattlark.attendant.api.Order
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.api.refusalOf
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.ShownOrders
import app.wattlark.attendant.queue.now
import app.wattlark.attendant.records.FakeTablet
import app.wattlark.attendant.records.MadeClock
import app.wattlark.attendant.records.MemoryRecordStore
import java.io.File
import java.io.IOException
import kotlin.time.Duration.Companion.days
import kotlin.time.Duration.Companion.hours
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runCurrent
import kotlinx.coroutines.test.runTest
import okhttp3.ResponseBody
import okhttp3.ResponseBody.Companion.toResponseBody
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The small photos of the orders in the lists, on the tablet as long as their orders (021 US4, R18). */
@OptIn(ExperimentalCoroutinesApi::class)
class SmallPhotosTest {
    @get:Rule
    val root = TemporaryFolder()

    private val folder get() = File(root.root, "small-photos")
    private val tablet = FakeTablet()
    private val orders = MutableStateFlow(ShownOrders(emptyList(), emptyList()))
    private val connected = MutableStateFlow(true)

    /** What the server has, by the id of the photo. */
    private val onServer = mutableMapOf("p1" to "left", "p2" to "right")
    private val asked = mutableListOf<String>()
    private var isReached = true
    private lateinit var clock: MadeClock

    private val left = ItemPhoto("p1", "sha-left", PhotoState.Here)
    private val right = ItemPhoto("p2", "sha-right", PhotoState.Here)

    @Before
    fun setUp() {
        clock = MadeClock(MemoryRecordStore(), tablet, TestScope())
        clock.heard(SOLD_MS)
    }

    @Test
    fun f021_as4_8_the_photos_of_both_lists_are_there_without_a_connection() = test { photos ->
        orders.value = ShownOrders(listOf(order(28, left)), listOf(order(20, right)))
        runCurrent()
        connected.value = false
        isReached = false
        runCurrent()

        assertEquals(listOf("left", "right"), listOf(left, right).map { photos.picture(it)?.decodeToString() })
    }

    @Test
    fun f021_sc007_a_small_photo_goes_with_its_order() = test {
        orders.value = ShownOrders(listOf(order(28, left)), listOf(order(20, right)))
        runCurrent()
        assertEquals(setOf("sha-left", "sha-right"), files())

        orders.value = ShownOrders(listOf(order(28, left)), emptyList())
        runCurrent()

        assertEquals(setOf("sha-left"), files())
    }

    @Test
    fun f021_sc007_without_a_connection_it_goes_90_days_after_the_sale_and_comes_again_with_the_next_one() = test {
        orders.value = ShownOrders(listOf(order(28, left)), emptyList())
        runCurrent()
        connected.value = false
        tablet.elapsed += 90.days.inWholeMilliseconds - 1.hours.inWholeMilliseconds
        advanceTimeBy(1.hours * 2)
        assertEquals(setOf("sha-left"), files())

        tablet.elapsed += 2.hours.inWholeMilliseconds
        advanceTimeBy(1.hours * 2)
        assertEquals(emptySet<String>(), files())

        connected.value = true
        runCurrent()
        assertEquals("the order is still there", setOf("sha-left"), files())
    }

    @Test
    fun f021_sc007_an_erased_one_goes_from_the_tablet_too() = test {
        orders.value = ShownOrders(listOf(order(28, left)), emptyList())
        runCurrent()

        orders.value = ShownOrders(listOf(order(28, left.copy(state = PhotoState.Erased))), emptyList())
        runCurrent()

        assertEquals(emptySet<String>(), files())
    }

    @Test
    fun f021_as4_8_each_is_loaded_once_and_only_when_the_server_has_it() = test {
        val waiting = ItemPhoto("p3", "sha-waiting", PhotoState.Waiting)
        orders.value = ShownOrders(listOf(order(28, left, waiting)), emptyList())
        runCurrent()
        orders.value = ShownOrders(listOf(order(28, left, waiting), order(29, left)), emptyList())
        runCurrent()

        assertEquals(listOf("p1"), asked)
    }

    @Test
    fun f021_as4_8_what_did_not_come_is_asked_for_again() = test {
        isReached = false
        orders.value = ShownOrders(listOf(order(28, left, right)), emptyList())
        runCurrent()
        assertEquals("the second would do no better", listOf("p1"), asked)

        isReached = true
        onServer.remove("p1")
        connected.value = false
        runCurrent()
        connected.value = true
        runCurrent()

        assertEquals("one that is refused does not hold back the next", setOf("sha-right"), files())
    }

    @Test
    fun f021_as4_5_the_tablets_own_is_there_before_the_server_has_it() = test { photos ->
        val own = KeptPhoto("sale-1", 1, "sha-own", boot = 1, elapsedMs = 0)
        val shown = ShownPhotos(Unsent(own, "own"), photos, connected) { error("nothing is asked") }
        val photo = ItemPhoto(sha256 = "sha-own", state = PhotoState.Waiting)

        assertEquals("own", shown.small(photo)?.decodeToString())
        assertEquals("own", shown.large(photo)?.decodeToString())
        assertNull("of another tablet", shown.small(photo.copy(id = "p9", sha256 = "sha-other")))
    }

    @Test
    fun f021_as4_8_a_large_one_needs_the_connection_and_is_not_kept() = test { photos ->
        val shown = ShownPhotos(Unsent(null, ""), photos, connected, ::answer)

        assertEquals("left", shown.large(left)?.decodeToString())
        assertEquals(emptySet<String>(), files())
        isReached = false
        assertNull(shown.large(left))
    }

    @Test
    fun f021_as4_8_nobody_waits_for_a_server_that_is_known_to_be_away() = test { photos ->
        connected.value = false
        runCurrent()
        asked.clear()
        val shown = ShownPhotos(Unsent(null, ""), photos, connected, ::answer)

        assertNull(shown.small(left))
        assertNull(shown.large(left))
        assertEquals(emptyList<String>(), asked)
    }

    private class Unsent(own: KeptPhoto?, private val picture: String) : UnsentPhotos {
        override val kept = flowOf(listOfNotNull(own))

        override suspend fun read(photo: KeptPhoto) = picture.toByteArray()

        override suspend fun erase(photo: KeptPhoto) = Unit

        override suspend fun eraseOld() = Unit
    }

    private suspend fun answer(id: String): ApiResult<ResponseBody> {
        asked += id
        if (!isReached) return ApiResult.Unreachable(IOException("no network"))
        return onServer[id]?.let { ApiResult.Ok(it.toResponseBody()) } ?: refusalOf(404, body = null)
    }

    private fun files() = folder.list().orEmpty().toSet()

    private fun order(number: Long, vararg photos: ItemPhoto): ShownOrder {
        val cleaning = SoldItem(ItemKind.Service, "Shoe cleaning", 1, tracked = true, photos = photos.toList())
        val order = Order("o$number", number = number, soldMs = SOLD_MS, items = listOf(cleaning))
        return ShownOrder(order, order.now(emptyList()), emptyList(), after = null, unsent = emptySet())
    }

    private fun test(body: suspend TestScope.(SmallPhotos) -> Unit) = runTest {
        val photos = SmallPhotos(PhotoFiles(folder, PlainCipher), orders, connected, clock, StandardTestDispatcher(testScheduler), ::answer)
        backgroundScope.launch { photos.keepUpToDate() }
        runCurrent()
        body(photos)
    }

    private companion object {
        const val SOLD_MS = 1_783_231_200_000L
    }
}
