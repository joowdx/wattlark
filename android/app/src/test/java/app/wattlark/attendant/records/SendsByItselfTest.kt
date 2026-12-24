package app.wattlark.attendant.records

import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.StockEntryLine
import app.wattlark.attendant.api.StockEntryType
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.json
import java.util.concurrent.TimeUnit
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.jsonPrimitive
import mockwebserver3.Dispatcher
import mockwebserver3.MockResponse
import mockwebserver3.RecordedRequest
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class SendsByItselfTest {
    @get:Rule val folder = TemporaryFolder()

    private lateinit var shop: TestShop

    @Before
    fun open() {
        shop = TestShop(folder.newFolder())
        shop.server.dispatcher = object : Dispatcher() {
            override fun dispatch(request: RecordedRequest): MockResponse {
                if (!request.url.encodedPath.endsWith("/records")) return apiResponse(200, STANDING)
                val key = request.json()["records"].toString().substringAfter("\"key\":\"").substringBefore('"')
                return apiResponse(200, """{"results":[{"seq":1,"key":"$key","result":"held","body":{"reason":"cannot_store"}}],"through":1}""")
            }
        }
    }

    @Test
    fun f013_as3_1_the_app_on_screen_sends_what_waits_with_the_tablets_own_token() = runBlocking {
        waits()
        val onScreen = launch { shop.container.keepContact() }

        allSent()
        onScreen.cancel()

        val request = sending()
        assertFalse(request.json()["attended"]!!.jsonPrimitive.boolean)
        assertEquals("phone-token", request.headers["X-Wattlark-Phone"])
        assertNull("the session of who is signed in now has nothing to do with it", request.headers["Authorization"])
    }

    @Test
    fun f013_as3_6_the_job_sends_after_the_tablet_was_revoked_and_forgotten() = runBlocking {
        waits()
        shop.container.forgetDevice(ErrorCode.Revoked)

        shop.container.sendInBackground()

        assertTrue(shop.records.records.first().isEmpty())
        assertEquals("phone-token", sending().headers["X-Wattlark-Phone"])
    }

    @Test
    fun f013_as3_6_the_job_makes_contact_when_nothing_waits() = runBlocking {
        shop.container.sendInBackground()

        val request = shop.server.takeRequest(1, TimeUnit.SECONDS)!!
        assertTrue(request.url.encodedPath.endsWith("/contact"))
        assertFalse(request.json()["on_screen"]!!.jsonPrimitive.boolean)
    }

    private suspend fun waits() {
        val entry = Entry.StockMoved(StockEntryType.StockIn, listOf(StockEntryLine("soap", 1)))
        shop.records.add(shop.records.enrolments().last(), entry.madeBy(Seller("sign-in-1", Ref("u1", "Ana")), shop.tablet), RecordState.Waiting)
    }

    private suspend fun allSent() = withTimeout(5.seconds) { shop.records.records.first { it.isEmpty() } }

    private fun sending(): RecordedRequest = generateSequence { shop.server.takeRequest(1, TimeUnit.SECONDS) }.first { it.url.encodedPath.endsWith("/records") }

    private companion object {
        const val STANDING = """{"through":0,"revoked":false,"sign_in":"live","session":"live","recording":true,"methods_revision":0}"""
    }
}
