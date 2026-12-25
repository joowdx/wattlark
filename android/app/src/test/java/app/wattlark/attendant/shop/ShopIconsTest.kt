package app.wattlark.attendant.shop

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.API_VERSION_HEADER
import app.wattlark.attendant.api.Enrolment
import app.wattlark.attendant.api.HOST
import app.wattlark.attendant.api.IconBackground
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.ShopIcon
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.device.ServerAddress
import app.wattlark.attendant.records.KeptIcon
import app.wattlark.attendant.ui.sale.SaleViewModel
import java.util.Base64
import java.util.concurrent.CopyOnWriteArrayList
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.joinAll
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import mockwebserver3.Dispatcher
import mockwebserver3.MockResponse
import mockwebserver3.RecordedRequest
import mockwebserver3.SocketEffect
import okio.Buffer
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The shop's icon comes with the price list and stays on the tablet (020 US4, research R11). */
class ShopIconsTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop
    private val icons get() = shop.container.shopIcons

    /** The versions asked for, in turn. */
    private val asked = CopyOnWriteArrayList<String>()

    /** What the server answers for a version; any other is a 404. */
    private val pictures = mapOf("v1" to PICTURE_1, "v2" to PICTURE_2)

    @Volatile private var present = setOf("v1", "v2")

    @Volatile private var cutOff = false

    @Volatile private var catalogue = priceList()

    @Before
    fun open() {
        shop = TestShop(folder.newFolder())
        shop.server.dispatcher = object : Dispatcher() {
            override fun dispatch(request: RecordedRequest): MockResponse {
                val path = request.url.encodedPath.substringAfter("/api/attendant/v1/")
                return when {
                    path == "catalogue" -> apiResponse(200, catalogue)
                    path == "payment-methods" -> apiResponse(200, """{"revision":0,"methods":[]}""")
                    path.startsWith("shop-icon/") -> pictureOf(path.removePrefix("shop-icon/"), request.headers["Authorization"])
                    else -> apiResponse(500)
                }
            }
        }
    }

    @After
    fun close() = shop.close()

    @Test
    fun f020_as4_3_another_version_is_asked_for_once_and_the_same_one_never() = runBlocking {
        icons.follow(ShopIcon("v1", IconBackground.White))
        assertEquals(kept("v1", PICTURE_1), icon())

        repeat(2) { icons.follow(ShopIcon("v1", IconBackground.White)) }
        assertEquals(listOf("v1"), asked)

        icons.follow(ShopIcon("v2", IconBackground.White))
        assertEquals(kept("v2", PICTURE_2), icon())
        assertEquals(listOf("v1", "v2"), asked)
    }

    @Test
    fun f020_as4_3_two_price_lists_at_once_ask_for_one_picture() = runBlocking {
        List(2) { launch { icons.follow(ShopIcon("v1", IconBackground.White)) } }.joinAll()

        assertEquals(kept("v1", PICTURE_1), icon())
        assertEquals(listOf("v1"), asked)
    }

    @Test
    fun f020_as4_3_a_new_background_alone_asks_for_no_picture() = runBlocking {
        icons.follow(ShopIcon("v1", IconBackground.White))

        IconBackground.entries.forEach { background ->
            icons.follow(ShopIcon("v1", background))
            assertEquals(kept("v1", PICTURE_1, background), icon())
        }
        assertEquals(listOf("v1"), asked)
    }

    @Test
    fun f020_as4_3_a_removed_icon_is_forgotten() = runBlocking {
        icons.follow(ShopIcon("v1", IconBackground.Black))
        assertNotNull(icon())

        icons.follow(null)

        assertNull(icon())
        assertNull(shop.started().shopIcons.icon.first())
    }

    @Test
    fun f020_as4_3_each_price_list_brings_the_icon_as_it_is_then() = runBlocking {
        catalogue = priceList(""""shop_icon":{"version":"v1","background":"black"}""")
        val sale = SaleViewModel(shop.container)
        shown(kept("v1", PICTURE_1, IconBackground.Black))

        catalogue = priceList(""""shop_icon":{"version":"v2","background":"transparent"}""")
        sale.refresh()
        shown(kept("v2", PICTURE_2, IconBackground.Transparent))

        catalogue = priceList(""""shop_icon":null""")
        sale.refresh()
        shown(null)
    }

    /** It does not send the field at all. */
    @Test
    fun f020_as4_6_the_price_list_of_an_older_server_has_no_icon() = runBlocking {
        icons.follow(ShopIcon("v1", IconBackground.White))
        assertNotNull(icon())

        val sale = SaleViewModel(shop.container)

        withTimeout(5.seconds) { assertEquals("Detergent", sale.state.first { it.catalogue != null }.items.single().name) }
        shown(null)
    }

    @Test
    fun f020_as4_4_the_icon_is_there_without_the_server_and_after_a_restart() = runBlocking {
        icons.follow(ShopIcon("v1", IconBackground.Black))
        shop.server.close()

        SaleViewModel(shop.container).loadCatalogue().join()

        assertEquals(kept("v1", PICTURE_1, IconBackground.Black), icon())
        assertEquals(kept("v1", PICTURE_1, IconBackground.Black), shop.started().shopIcons.icon.first())
    }

    @Test
    fun f020_as4_4_a_picture_that_does_not_come_leaves_the_old_icon_until_the_next_price_list() = runBlocking {
        icons.follow(ShopIcon("v1", IconBackground.White))

        present = setOf("v1")
        icons.follow(ShopIcon("v2", IconBackground.Black))
        assertEquals("not there any more", kept("v1", PICTURE_1), icon())

        cutOff = true
        icons.follow(ShopIcon("v2", IconBackground.Black))
        assertEquals("the connection was lost", kept("v1", PICTURE_1), icon())

        cutOff = false
        present = setOf("v2")
        icons.follow(ShopIcon("v2", IconBackground.Black))
        assertEquals(kept("v2", PICTURE_2, IconBackground.Black), icon())
    }

    @Test
    fun f020_as4_4_a_new_enrolment_forgets_the_icon() = runBlocking {
        icons.follow(ShopIcon("v1", IconBackground.White))
        assertNotNull(icon())

        shop.container.enrol(
            ServerAddress(HOST, shop.server.port, "another pin"),
            Enrolment("p2", "another-token", "Counter 2", Ref("s2", "Side St")),
        )

        assertNull(icon())
        assertNull(shop.started().shopIcons.icon.first())
    }

    private suspend fun icon() = icons.icon.first()

    private suspend fun shown(icon: KeptIcon?) {
        withTimeout(5.seconds) { icons.icon.first { it == icon } }
    }

    private fun kept(version: String, picture: ByteArray, background: IconBackground = IconBackground.White) =
        KeptIcon(version, background, Base64.getEncoder().encodeToString(picture))

    /** Only for a session, as the contract says. */
    private fun pictureOf(version: String, authorization: String?): MockResponse {
        asked += version
        if (authorization != "Bearer session-token") return apiResponse(401, """{"code":"no_session"}""")
        if (cutOff) return MockResponse.Builder().onResponseStart(SocketEffect.CloseSocket()).build()
        if (version !in present) return apiResponse(404, """{"message":"Not found","code":"not_found"}""")
        return MockResponse.Builder().addHeader(API_VERSION_HEADER, "1").addHeader("Content-Type", "image/webp")
            .body(Buffer().write(pictures.getValue(version))).build()
    }

    private companion object {
        val PICTURE_1 = byteArrayOf(0x52, 0x49, 0x46, 0x46, 1, -1)
        val PICTURE_2 = byteArrayOf(0x52, 0x49, 0x46, 0x46, 2, -2)

        /** With [more] beside the items and the machines. */
        fun priceList(vararg more: String) = listOf(
            """"items":[{"id":"soap","name":"Detergent","kind":"product","price_minor":1500,"unit":"sachet","on_hand":9}]""",
            """"machines":[]""",
            *more,
        ).joinToString(",", "{", "}")
    }
}
