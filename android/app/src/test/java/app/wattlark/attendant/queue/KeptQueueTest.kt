package app.wattlark.attendant.queue

import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.THROUGH_HEADER
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.record
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Which
import java.util.concurrent.TimeUnit
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import mockwebserver3.Dispatcher
import mockwebserver3.MockResponse
import mockwebserver3.RecordedRequest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The tablet hears of changed orders with its contact, every 3 seconds (014 contracts/attendant-api.md). */
class KeptQueueTest {
    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop

    @Volatile private var queueRevision = 4

    @Volatile private var releasedRevision = 2

    /** The last record of the tablet that the server has. */
    @Volatile private var through = 0

    @Before
    fun open() {
        shop = TestShop(folder.newFolder())
        shop.server.dispatcher = object : Dispatcher() {
            override fun dispatch(request: RecordedRequest): MockResponse = when (request.last()) {
                "contact" -> apiResponse(
                    200,
                    """{"through":$through,"revoked":false,"sign_in":"live","session":"live","recording":true,"methods_revision":1,
                        "queue_revision":$queueRevision,"released_revision":$releasedRevision}""",
                )
                "records" -> {
                    through = 1
                    val order = """{"id":"o1","number":27,"name":"Ana","sold_ms":1,"items":[{"kind":"washer","name":"Wash","quantity":1}],"machines":[]}"""
                    val key = request.record()["key"]
                    apiResponse(200, """{"results":[{"seq":1,"key":$key,"result":"stored","body":$order}],"through":1}""")
                }
                "queue" -> apiResponse(200, """{"revision":$queueRevision,"orders":[]}""").newBuilder().addHeader(THROUGH_HEADER, through).build()
                "released-orders" -> apiResponse(200, """{"released_revision":$releasedRevision,"orders":[]}""")
                "order-numbers" -> apiResponse(200, """{"numbers":${(101..300).toList()}}""")
                else -> apiResponse(200, """{"revision":1,"methods":[]}""")
            }
        }
    }

    @After
    fun close() = shop.close()

    @Test
    fun f014_as2_3_only_the_list_that_changed_is_asked_for_again() = runBlocking {
        val onScreen = launch { shop.container.keepContact() }
        received(queue = 4, released = 2)
        shop.container.contact.tryNow()
        delay(1.seconds)
        assertEquals(mapOf("queue" to 1, "released-orders" to 1, "order-numbers" to 1), timesAsked())
        assertEquals(101L, shop.container.orderNumbers.next.first())

        queueRevision = 5
        received(queue = 5, released = 2)
        onScreen.cancel()

        assertEquals(mapOf("queue" to 1), timesAsked())
    }

    @Test
    fun f014_with_nobody_signed_in_no_order_is_asked_for() = runBlocking {
        shop.container.session.end(ErrorCode.SignedOut)
        val onScreen = launch { shop.container.keepContact() }
        delay(1.seconds)
        onScreen.cancel()

        assertEquals(emptyMap<String, Int>(), timesAsked())
    }

    @Test
    fun f014_the_list_is_read_again_also_after_a_step_of_this_tablet() = runBlocking {
        val onScreen = launch { shop.container.keepContact() }
        received(queue = 4, released = 2)
        shop.container.record(Entry.OrderNamed(Which(id = "o1"), "Ana"))
        assertEquals(1L, shop.container.cache.last(Answer.InQueue)?.through)

        queueRevision = 5
        received(queue = 5, released = 2)
        onScreen.cancel()
    }

    private suspend fun received(queue: Long, released: Long) = withTimeout(10.seconds) {
        shop.container.cache.watch(Answer.InQueue).first { it?.value?.revision == queue }
        shop.container.cache.watch(Answer.Released).first { it?.value?.releasedRevision == released }
    }

    /** Since they were last counted. */
    private fun timesAsked() = generateSequence { shop.server.takeRequest(0, TimeUnit.SECONDS) }
        .map { it.last() }.filter { it in setOf("queue", "released-orders", "order-numbers") }.groupingBy { it }.eachCount()

    private fun RecordedRequest.last() = url.encodedPath.substringAfterLast('/')
}
