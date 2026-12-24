package app.wattlark.attendant.pay

import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.PaymentMethods
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.LastAnswer
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.joinAll
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import mockwebserver3.Dispatcher
import mockwebserver3.MockResponse
import mockwebserver3.RecordedRequest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The tablet hears of a changed method with its contact, every 3 seconds (015 research R7). */
class PaymentMethodListTest {
    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop

    @Volatile private var revision = 1

    @Volatile private var failing = false

    @Volatile private var methods = "[]"

    @Before
    fun open() {
        shop = TestShop(folder.newFolder())
        shop.server.dispatcher = object : Dispatcher() {
            override fun dispatch(request: RecordedRequest): MockResponse = when {
                request.url.encodedPath.endsWith("/contact") -> apiResponse(
                    200,
                    """{"through":0,"revoked":false,"sign_in":"live","session":"live","recording":true,"methods_revision":$revision}""",
                )
                failing -> apiResponse(500)
                else -> apiResponse(200, """{"revision":$revision,"methods":$methods}""")
            }
        }
    }

    @After
    fun close() = shop.close()

    @Test
    fun f015_as7_3_the_list_is_asked_for_once_when_the_revision_differs() = runBlocking {
        val onScreen = launch { shop.container.keepContact() }
        received(1)
        shop.container.contact.tryNow()
        delay(1.seconds)
        assertEquals(1, timesAsked())

        revision = 2
        withTimeout(5.seconds) { received(2) }
        onScreen.cancel()

        assertEquals(1, timesAsked())
    }

    @Test
    fun f015_as9_1_a_deleted_method_leaves_the_list_at_the_next_contact() = runBlocking {
        methods = """[{"id":"card","version_id":"v1","name":"Card","asks_reference":false}]"""
        val onScreen = launch { shop.container.keepContact() }
        received(1)
        assertEquals(listOf("Card"), offered())

        methods = "[]"
        revision = 2
        received(2)
        onScreen.cancel()

        assertEquals(emptyList<String>(), offered())
    }

    @Test
    fun f015_as7_3_a_list_that_did_not_arrive_is_asked_for_again() = runBlocking {
        failing = true
        val onScreen = launch { shop.container.keepContact() }
        delay(1.seconds)
        assertEquals(1, timesAsked())

        failing = false
        withTimeout(5.seconds) { received(1) }
        onScreen.cancel()
    }

    @Test
    fun f015_with_nobody_signed_in_the_list_is_not_asked_for() = runBlocking {
        shop.container.session.end(ErrorCode.SignedOut)
        val onScreen = launch { shop.container.keepContact() }
        delay(1.seconds)
        onScreen.cancel()

        assertEquals(0, timesAsked())
        assertNull(shop.container.cache.last(Answer.Methods))
    }

    /** Two askers at once: the first answer is on its way while the owner changes a method. */
    @Test
    fun f015_as7_3_an_older_list_never_replaces_a_newer_one() = runBlocking {
        val cache = shop.container.cache
        val slow = CompletableDeferred<Unit>()
        var asked = 0L
        val list = PaymentMethodList(cache) {
            val revision = ++asked
            if (revision == 1L) slow.await()
            ApiResult.Ok(PaymentMethods(revision, emptyList()), through = 0)
        }
        val both = List(2) { launch(start = CoroutineStart.UNDISPATCHED) { list.refresh() } }
        delay(100.milliseconds)
        slow.complete(Unit)
        both.joinAll()

        assertEquals(2L, cache.last(Answer.Methods)!!.value.revision)
    }

    private suspend fun received(revision: Long): LastAnswer<*>? =
        withTimeout(10.seconds) { shop.container.cache.watch(Answer.Methods).first { it?.value?.revision == revision } }

    private suspend fun offered() = shop.container.cache.last(Answer.Methods)!!.value.methods.map { it.name }

    /** Since it was last counted. */
    private fun timesAsked() = generateSequence { shop.server.takeRequest(0, java.util.concurrent.TimeUnit.SECONDS) }
        .count { it.url.encodedPath.endsWith("/payment-methods") }
}
