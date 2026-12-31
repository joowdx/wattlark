package app.wattlark.attendant.update

import app.wattlark.attendant.TestShop
import app.wattlark.attendant.Unfinished
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.AppAnswer
import app.wattlark.attendant.api.AppOffer
import app.wattlark.attendant.api.Enrolment
import app.wattlark.attendant.api.HOST
import app.wattlark.attendant.api.NamedVersion
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.device.ServerAddress
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import mockwebserver3.MockResponse
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** What the rest of the app has to do with its update (031). */
class UpdateInTheAppTest {
    @get:Rule
    val folder = TemporaryFolder()
    private val offer = offerOf(byteArrayOf(1))
    private lateinit var shop: TestShop
    private val update get() = shop.container.update

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
        val version = NamedVersion(offer.version.name, offer.version.code)
        val app = AppOffer(version.version, version.code, true, offer.size, offer.sha256, offer.certificate, offer.whatsNew)
        shop.app = apiResponse(200, ApiJson.encodeToString(AppAnswer(version, app)))
    }

    @After
    fun tearDown() = shop.close()

    @Test
    fun f031_as1_1_a_contact_with_the_server_finds_the_update() = atContact("{}", status = 200) {
        assertEquals(offer, update.ready.first { it != null })
    }

    @Test
    fun f031_as1_4_an_app_that_is_too_old_to_send_finds_it_too() = atContact("""{"message":"Old","code":"app_outdated"}""", status = 426) {
        assertEquals(offer, update.ready.first { it != null })
    }

    @Test
    fun f031_as2_4_a_server_without_the_address_is_too_old_to_say() = test {
        for (answer in listOf(apiResponse(404, "{}"), MockResponse.Builder().code(404).body("<html>").build())) {
            shop.app = answer
            update.open()
            val checked = update.state.first { it is UpdateState.Checked } as UpdateState.Checked
            assertEquals(Verdict.CannotCheck(Why.ServerTooOld), checked.verdict)
        }
    }

    @Test
    fun f031_as1_5_neither_the_sale_nor_new_add_ons_are_lost() = test {
        update.checkNow()
        for (what in Unfinished.entries) {
            shop.container.mark(what, isThere = true)
            assertNull(update.banner.first())
            shop.container.mark(what, isThere = false)
            assertEquals(offer, update.banner.first())
        }
    }

    @Test
    fun f031_enrolment_at_another_server_forgets_the_offer() = test {
        update.checkNow()
        shop.container.enrol(ServerAddress(HOST, 1, "other"), Enrolment("p2", "other-token", "Counter 1", Ref("s2", "Other St")))

        assertNull(update.ready.first())
    }

    @Test
    fun f031_enrolment_forgets_the_offer_also_when_its_page_is_gone() = test {
        update.checkNow()
        val container = shop.container
        val page = CoroutineScope(Dispatchers.IO).launch {
            container.enrol(ServerAddress(HOST, 1, "other"), Enrolment("p2", "other-token", "Counter 1", Ref("s2", "Other St")))
        }
        container.deviceStore.server.first { it?.pin == "other" }
        page.cancelAndJoin()

        assertNull(update.ready.first())
    }

    private fun atContact(answer: String, status: Int, body: suspend () -> Unit) = test {
        shop.server.enqueue(apiResponse(status, answer))
        val contact = CoroutineScope(Dispatchers.IO).launch { shop.container.keepContact() }
        body()
        contact.cancel()
    }

    private fun test(body: suspend () -> Unit) = runBlocking { withTimeout(20.seconds) { body() } }
}
