package app.wattlark.attendant.pay

import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.LastAnswer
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
                else -> apiResponse(200, """{"revision":$revision,"methods":[]}""")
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

    private suspend fun received(revision: Long): LastAnswer<*>? =
        withTimeout(10.seconds) { shop.container.cache.watch(Answer.Methods).first { it?.value?.revision == revision } }

    /** Since it was last counted. */
    private fun timesAsked() = generateSequence { shop.server.takeRequest(0, java.util.concurrent.TimeUnit.SECONDS) }
        .count { it.url.encodedPath.endsWith("/payment-methods") }
}
