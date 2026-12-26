package app.wattlark.attendant.photos

import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.json
import app.wattlark.attendant.newRecord
import app.wattlark.attendant.records.RecordState
import java.util.concurrent.TimeUnit
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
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

/** The app sends the photos of receipts without being asked, on screen and closed (015 AS8-7). */
class PhotosByThemselvesTest {
    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop

    @Before
    fun open() {
        shop = TestShop(folder.newFolder())
        shop.server.dispatcher = object : Dispatcher() {
            override fun dispatch(request: RecordedRequest): MockResponse {
                val path = request.url.encodedPath
                if (path.endsWith("/receipt-photos")) return apiResponse(201)
                if (!path.endsWith("/records")) return apiResponse(200, STANDING)
                val key = request.json()["records"].toString().substringAfter("\"key\":\"").substringBefore('"')
                return apiResponse(200, """{"results":[{"seq":1,"key":"$key","result":"held","body":{"reason":"cannot_store"}}],"through":1}""")
            }
        }
    }

    @Test
    fun f015_as8_7_the_app_on_screen_sends_a_photo_after_its_sale() = runBlocking {
        photographed()
        val onScreen = launch { shop.container.keepContact() }

        withTimeout(5.seconds) { shop.records.photos.first { it.isEmpty() } }
        onScreen.cancel()

        val calls = calls()
        val photo = calls.single { it.name == "receipt-photos" }
        assertTrue("the sale goes first", calls.indexOfFirst { it.name == "records" } < calls.indexOf(photo))
        assertEquals("phone-token", photo.headers["X-Wattlark-Phone"])
        assertNull("the session has nothing to do with it", photo.headers["Authorization"])
        val body = photo.body!!.utf8()
        assertTrue(body, "name=\"key\"\r\n\r\nk1\r\n" in body)
        assertTrue(body, """name="photo"; filename="receipt.jpg"""" in body && "Content-Type: image/jpeg" in body && "the picture" in body)
        assertFalse("without a text there is no such part", "name=\"text\"" in body)
    }

    @Test
    fun f026_as5_7_the_text_of_a_photo_goes_in_the_same_call() = runBlocking {
        photographed(text = "Amount ₱140.00\nRef No. 111222")

        shop.container.sendInBackground()

        val body = calls().single { it.name == "receipt-photos" }.body!!.utf8()
        assertTrue(body, "name=\"text\"\r\n" in body && "\r\n\r\nAmount ₱140.00\nRef No. 111222\r\n" in body)
        assertTrue(shop.records.photos.first().isEmpty())
    }

    @Test
    fun f015_as8_7_the_job_sends_photos_after_the_tablet_was_revoked_and_forgotten() = runBlocking {
        photographed()
        shop.container.forgetDevice(ErrorCode.Revoked)

        shop.container.sendInBackground()

        assertEquals("phone-token", calls().single { it.name == "receipt-photos" }.headers["X-Wattlark-Phone"])
        assertTrue(shop.records.photos.first().isEmpty())
    }

    @Test
    fun f015_an_earlier_enrolment_is_forgotten_when_its_last_photo_is_sent() = runBlocking {
        val sale = photographed()
        shop.records.sent(sale)
        shop.records.enrol("p2", "other-token", Ref("s1", "Main St"), ServerAddress("127.0.0.1", 1, "pin"))

        shop.container.sendInBackground()

        assertEquals(listOf("p2"), shop.records.enrolments().map { it.phoneId })
    }

    private suspend fun photographed(text: String? = null) = ReceiptPhoto("the picture".toByteArray(), text).let { photo ->
        shop.container.photos.keep("k1", photo)
        shop.records.add(shop.records.enrolments().last(), newRecord("k1"), RecordState.Waiting, photo.sha256)
    }

    private fun calls() = generateSequence { shop.server.takeRequest(100, TimeUnit.MILLISECONDS) }.toList()

    private val RecordedRequest.name get() = url.pathSegments.last()

    private companion object {
        const val STANDING = """{"through":0,"revoked":false,"sign_in":"live","session":"live","recording":true,"methods_revision":0}"""
    }
}
