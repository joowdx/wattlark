package app.wattlark.attendant.sale

import app.wattlark.attendant.PlainCipher
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.ItemPhoto
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.enrolled
import app.wattlark.attendant.newRecord
import app.wattlark.attendant.photos.PhotoFiles
import app.wattlark.attendant.photos.PhotoSender
import app.wattlark.attendant.photos.SentPhotos
import app.wattlark.attendant.photos.ServicePhoto
import app.wattlark.attendant.photos.ServicePhotoStore
import app.wattlark.attendant.queue.with
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.FakeTablet
import app.wattlark.attendant.records.KeptRecord
import app.wattlark.attendant.records.MadeClock
import app.wattlark.attendant.records.MemoryRecordStore
import app.wattlark.attendant.records.RecordState
import app.wattlark.attendant.records.SoldPhotos
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.entry
import app.wattlark.attendant.ui.sale.SaleProblem
import app.wattlark.attendant.ui.sale.SaleViewModel
import java.io.File
import java.io.IOException
import kotlin.random.Random
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.minutes
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.Job
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.TestScope
import kotlinx.coroutines.test.advanceTimeBy
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.Serializable
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** Whatever is sold, and whatever goes wrong on the way: what a service asks for is with its sale (021). */
@OptIn(ExperimentalCoroutinesApi::class)
class SaleAsksGeneratedTest {
    @get:Rule
    val folder = TemporaryFolder()

    @Test
    fun f021_sc003_an_item_that_asks_nothing_takes_one_tap_each_time() = runTest(timeout = 60.seconds) {
        val random = Random(3)
        offline { shop, sale ->
            repeat(SALES) { sold ->
                val taps = List(random.nextInt(1, 12)) { PLAIN.random(random) }
                for (id in taps) {
                    sale.tap(id)
                    assertNull("no camera after $taps", sale.state.value.photographed)
                }
                assertEquals(taps.groupingBy { it }.eachCount().mapValues { it.value.toLong() }, sale.state.value.lines.associate { it.item.id to it.quantity })

                sale.confirm()

                assertNull("one tap on Confirm after $taps", sale.state.value.problem)
                sale.state.first { it.recorded != null }
                assertEquals(sold + 1, shop.records.records.first().size)
            }
        }
    }

    @Test
    fun f021_sc004_no_sale_without_its_photo_or_name_but_with_a_reason() = runTest(timeout = 60.seconds) {
        val random = Random(4)
        var held = 0
        offline { shop, sale ->
            repeat(SALES) {
                val before = shop.records.records.first().size
                val sells = Selling(sale, random)
                repeat(random.nextInt(1, 5)) { sells.one() }
                sale.nameChanged(if (random.nextInt(3) == 0) "" else "Rica")
                val needsName = sells.tapped.contains("suit") && sale.state.value.name.isEmpty()

                sale.confirm()

                if (sells.lacking > 0 || needsName) {
                    held++
                    val problem = sale.state.value.problem
                    assertTrue("$problem", if (sells.lacking > 0) problem is SaleProblem.PhotoNeeded else problem is SaleProblem.NameNeeded)
                    assertEquals(before, shop.records.records.first().size)
                    while (sale.state.value.lines.isNotEmpty()) sale.remove(sale.state.value.lines.first())
                } else {
                    sale.state.first { it.recorded != null && it.lines.isEmpty() }
                    val made = shop.records.records.first().also { assertEquals(before + 1, it.size) }.last()
                    assertHasWhatItNeeds(made.entry() as Entry.SaleMade)
                }
            }
        }
        assertTrue("$held of $SALES held", held in SALES / 5..SALES * 4 / 5)
    }

    @Test
    fun f021_sc006_photos_taken_offline_are_with_their_sale_however_the_connection_is_cut() {
        var cuts = 0
        var kills = 0
        for (seed in 1..RUNS) runTest {
            val evening = Evening(this, Random(seed), File(folder.root, "$seed"))
            evening.sendAll()
            cuts += evening.cuts
            kills += evening.kills
        }
        assertTrue("$cuts cuts and $kills kills over $RUNS runs", cuts > RUNS && kills > RUNS)
    }

    /** The changes that the server stored, as its own test wrote them: tests/f021_generated.rs. */
    @Serializable
    private data class Changed(val orders: List<ChangedOrder>)

    /** The photos of each single item at the sale, what changed as it arrived, and what stands then, by fingerprint. */
    @Serializable
    private data class ChangedOrder(val photos: List<List<String>>, val changes: List<Change>, val stand: List<List<String>>)

    @Serializable
    private data class Change(val piece: Int, val removes: String? = null, val adds: Entry.PhotoChanged.AddedPhoto? = null)

    @Test
    fun f021_sc011_the_changes_give_the_same_photos_as_on_the_server() {
        val orders = ApiJson.decodeFromString(Changed.serializer(), File("../../tests/fixtures/photo_changes.json").readText()).orders

        for ((no, order) in orders.withIndex()) {
            val sold = order.photos.flatMapIndexed { at, photos -> photos.map { ItemPhoto(sha256 = it, state = PhotoState.Waiting, piece = at + 1) } }
            val now = order.changes.fold(sold) { photos, it ->
                photos.with(Entry.PhotoChanged(Which(key = "sale $no"), SoldPlace(line = 1, piece = it.piece), it.removes, it.adds))
            }

            assertEquals("order $no", order.stand, order.stand.indices.map { at -> now.filter { it.piece == at + 1 }.map { it.sha256 }.sorted() })
        }
        assertTrue("${orders.size} orders", orders.size >= 30)
    }

    private suspend fun offline(sells: suspend (TestShop, SaleViewModel) -> Unit) {
        val shop = TestShop(folder.root)
        try {
            val sale = shop.selling(SERVICES)
            shop.server.close()
            sells(shop, sale)
        } finally {
            shop.close()
        }
    }

    private fun assertHasWhatItNeeds(sale: Entry.SaleMade) {
        for (part in sale.lines.flatMap { it.contents }) {
            val pieces = 1..part.quantity.toInt()
            val withPhotos = part.photos.map { it.piece }.toSet()
            assertTrue("$part", pieces.toSet().containsAll(withPhotos))
            val lacks = withPhotos.size < pieces.last
            when (part.asksPhoto) {
                Asks.Required -> assertEquals("a reason when one has no photo, and only then: $part", lacks, part.noPhoto != null)
                Asks.Optional -> assertNull("$part", part.noPhoto)
                Asks.No -> assertTrue("$part", part.photos.isEmpty() && part.noPhoto == null)
            }
        }
        if (sale.lines.any { it.asksName == Asks.Required }) assertEquals("Rica", sale.name)
    }

    /** An attendant who does anything that the camera allows; it counts what is then missing. */
    private class Selling(private val sale: SaleViewModel, private val random: Random) {
        val tapped = mutableListOf<String>()
        val lacking get() = required.values.sumOf { if (it.hasReason) 0 else it.withoutPhoto }
        private val required = mutableMapOf<String, Required>()
        private var pictures = 0

        fun one() {
            val id = ASKING.random(random).also { tapped += it }
            val item = if (id == "bag" || id == "ironing") null else required.getOrPut(id, ::Required)
            item?.run { withoutPhoto++ }
            sale.tap(id)
            while (true) {
                val asked = sale.state.value.photographed ?: break
                val now = item.takeIf { asked.item.asksPhoto == Asks.Required }
                when (random.nextInt(4)) {
                    0 -> {
                        sale.photos.back()
                        break
                    }
                    1 -> {
                        sale.photos.cameraDoesNotWork()
                        now?.hasReason = true
                    }
                    else -> {
                        repeat(random.nextInt(1, 3)) { sale.photos.taken("$id ${tapped.size} ${pictures++} ${random.nextLong()}".toByteArray()) }
                        sale.photos.goOn()
                        now?.run { withoutPhoto-- }
                        now?.hasReason = false
                    }
                }
            }
        }

        /** What is known of one thing that needs photos: a reason stands for all of it, until the camera works. */
        private class Required {
            var withoutPhoto = 0
            var hasReason = false
        }
    }

    /** A tablet that comes back to the shop with sales and their photos; what goes wrong comes from [random]. */
    private class Evening(private val test: TestScope, private val random: Random, private val files: File) {
        var cuts = 0
        var kills = 0
        private var bad = true
        private val records = MemoryRecordStore()
        private val tablet = FakeTablet()
        private val onServer = mutableSetOf<String>()
        private val stored = mutableMapOf<String, MutableSet<String>>()
        private val taken = mutableMapOf<String, Set<String>>()

        suspend fun sendAll() {
            var app = App()
            val sales = sell(app).toMutableList()
            while (sales.isNotEmpty()) {
                val sale = sales.removeAt(0)
                test.advanceTimeBy(random.nextInt(4_000).milliseconds)
                records.sent(sale)
                // The owner may first have to say yes to it.
                if (random.nextInt(3) > 0) onServer += sale.made.key
                if (random.nextInt(3) == 0) {
                    test.advanceTimeBy(random.nextInt(1_500).milliseconds)
                    app.scope.cancel()
                    app = App()
                    kills++
                }
            }
            test.advanceTimeBy(1.minutes)
            bad = false
            onServer += taken.keys
            test.advanceTimeBy(10.minutes)

            assertEquals(taken, stored)
            assertEquals("none is left on the tablet", 0, records.servicePhotos.first().size)
            app.scope.cancel()
        }

        private suspend fun sell(app: App): List<KeptRecord> {
            val enrolment = records.enrolled("p1")
            return List(random.nextInt(2, 6)) { no ->
                val key = "sale $no"
                val photos = List(random.nextInt(1, 6)) { ServicePhoto("$it of $key".toByteArray(), takenMs = 0) }
                app.photos.keep(key, photos)
                taken[key] = photos.map { it.jpeg.decodeToString() }.toSet()
                val sold = SoldPhotos(photos.map { it.sha256 }.toSet(), ofOrder = random.nextBoolean())
                records.add(enrolment, newRecord(key, boot = tablet.boot, elapsedMs = tablet.elapsed), RecordState.Waiting, servicePhotos = sold)
            }
        }

        private fun receive(key: String, jpeg: ByteArray): ApiResult<Unit> {
            val fate = if (bad) random.nextInt(4) else SENT
            if (fate == LOST) return ApiResult.Unreachable(IOException()).also { cuts++ }
            if (key !in onServer) return ApiResult.Refused(404, ErrorCode.SaleUnknown, null)
            stored.getOrPut(key) { mutableSetOf() } += jpeg.decodeToString()
            // It is there, but the tablet does not hear so.
            return if (fate == UNHEARD) ApiResult.Unreachable(IOException()).also { cuts++ } else ApiResult.Ok(Unit)
        }

        /** The app from its start until it is killed. */
        private inner class App {
            private val dispatcher = StandardTestDispatcher(test.testScheduler)
            val scope = CoroutineScope(dispatcher + Job())
            val photos = ServicePhotoStore(PhotoFiles(files, PlainCipher), records, MadeClock(records, tablet, scope), dispatcher)

            init {
                scope.launch { PhotoSender(records, listOf(SentPhotos(photos) { _, key, jpeg -> receive(key, jpeg) })).keepSending() }
            }
        }
    }

    private companion object {
        const val SALES = 60
        const val RUNS = 60
        const val LOST = 0
        const val UNHEARD = 1
        const val SENT = 2
        val PLAIN = listOf("ironing", "folding", "bundle")
        val ASKING = listOf("shoes", "bag", "suit", "ironing", "care")
        const val SERVICES = """{"items":[
            {"id":"care","name":"Full care","kind":"package","price_minor":30000,"parts":[
                {"quantity":1,"name":null,"items":["ironing"],"usual":"ironing"},
                {"quantity":1,"name":null,"items":["shoes"],"usual":"shoes"},
                {"quantity":1,"name":null,"items":["bag"],"usual":"bag"}]},
            {"id":"bundle","name":"Iron and fold","kind":"package","price_minor":7000,"parts":[
                {"quantity":1,"name":null,"items":["ironing"],"usual":"ironing"},
                {"quantity":1,"name":null,"items":["folding"],"usual":"folding"}]},
            {"id":"shoes","name":"Shoe cleaning","kind":"service","price_minor":25000,"asks_photo":"required"},
            {"id":"bag","name":"Bag cleaning","kind":"service","price_minor":15000,"asks_photo":"optional"},
            {"id":"suit","name":"Suit","kind":"service","price_minor":35000,"asks_photo":"required","asks_name":"required"},
            {"id":"ironing","name":"Ironing","kind":"service","price_minor":5000},
            {"id":"folding","name":"Folding","kind":"service","price_minor":3000}
        ],"machines":[]}"""
    }
}
