package app.wattlark.attendant.shift

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Payment
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.SaleState
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.entry
import app.wattlark.attendant.session.SessionState
import app.wattlark.attendant.sessionOf
import app.wattlark.attendant.ui.sale.SaleViewModel
import app.wattlark.attendant.ui.shift.ShiftProblem
import app.wattlark.attendant.ui.shift.ShiftSheet
import app.wattlark.attendant.ui.shift.ShiftView
import app.wattlark.attendant.ui.shift.ShiftViewModel
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.mapNotNull
import kotlinx.coroutines.test.runTest
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** A shift from sign-in to closing while the server is away (013 US4). */
class OfflineShiftTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop
    private val container get() = shop.container

    @Before
    fun setUp() = runTest {
        shop = TestShop(folder.root)
        container.cache.keep(Answer.ThisShop, ApiResult.Ok(Shop("s1", "Main St", "PHP", "Asia/Manila"), through = 0))
        container.cache.keep(Answer.Prices, ApiResult.Ok(Catalogue(listOf(SOAP), emptyList()), through = 0))
    }

    @After
    fun tearDown() {
        shop.close()
    }

    @Test
    fun f013_as4_3_an_attendant_without_a_shift_opens_one_and_sells() = runTest(timeout = 20.seconds) {
        shop.server.close()
        val shift = signedIn(ANA)

        val opened = shift.opened("500")
        sell()

        val shown = shift.state.mapNotNull { (it.view as? ShiftView.Open)?.shown }.first { it.shift.sales.isNotEmpty() }
        assertEquals(50_000L to 1_500L, shown.shift.floatMinor to shown.cashMinor)
        val (opening, sale) = shop.records.records.first()
        assertEquals("signed in without the server", "offline-u1", opening.made.signInId)
        assertEquals("the sale is in that shift", opened.which, (sale.entry() as Entry.SaleMade).shift)
    }

    @Test
    fun f013_as4_4_closing_shows_the_tablets_figures_and_signs_out() = runTest(timeout = 20.seconds) {
        shop.server.close()
        val shift = signedIn(ANA)
        shift.opened("500")
        sell()
        shift.state.mapNotNull { (it.view as? ShiftView.Open)?.shown }.first { it.shift.sales.isNotEmpty() }

        val closed = shift.closed("510")

        assertTrue("the screen says that they can still change", closed.kept)
        assertEquals(51_500L to -500L, closed.closing.summary.expectedMinor to closed.closing.summary.differenceMinor)
        shift.finishClosed()
        assertEquals(SessionState.Ended(ErrorCode.ShiftClosed), container.session.state.value)
        signedIn(ANA).state.first { it.view == ShiftView.NoShift }
    }

    @Test
    fun f013_as4_6_a_void_is_asked_for_a_sent_and_for_a_waiting_sale() = runTest(timeout = 20.seconds) {
        val sent = Sale("sale1", 1_000_000, Payment.Cash, totalMinor = 3_000, state = SaleState.Recorded, lines = emptyList())
        container.cache.keep(
            Answer.OpenShift("u1"),
            ApiResult.Ok(Shift("shift1", openedMs = 900_000, openedBy = ANA, floatMinor = 50_000, sales = listOf(sent)), through = 0),
        )
        shop.server.close()
        val shift = signedIn(ANA)
        shift.state.first { it.view is ShiftView.Open }
        sell()
        val sales = shift.state.mapNotNull { (it.view as? ShiftView.Open)?.shown?.shift?.sales }.first { it.size == 2 }

        sales.forEach { sale ->
            shift.show(ShiftSheet.Void(sale))
            shift.requestVoid(sale, "Wrong item")
            shift.state.first { it.sheet == null && !it.busy }
        }

        val shown = shift.state.mapNotNull { (it.view as? ShiftView.Open)?.shown }.first { it.pendingVoids.size == 2 }
        val key = shop.records.records.first().first().made.key
        assertEquals("the sale still waits too", setOf(key), shown.waiting)
        val asked = shop.records.records.first().mapNotNull { it.entry() as? Entry.VoidAsked }
        assertEquals(listOf(Entry.VoidAsked(Which(key = key), "Wrong item"), Entry.VoidAsked(Which(id = "sale1"), "Wrong item")), asked)
    }

    @Test
    fun f013_as4_8_no_shift_is_opened_beside_the_one_the_server_named() = runTest(timeout = 20.seconds) {
        shop.server.enqueue(apiResponse(200, me(openShift = """{"id":"shift2","opened_ms":1000,"opened_by":{"id":"u2","name":"Ben"},"float_minor":0}""")))
        shop.server.enqueue(apiResponse(404, """{"message":"None","code":"not_found"}"""))
        ShiftViewModel(container).state.first { it.view == ShiftView.NoShift }
        shop.server.close()

        assertEquals(ShiftProblem.OthersShift("Ben"), signedIn(ANA).refused("500"))

        assertTrue(shop.records.records.first().isEmpty())
    }

    @Test
    fun f013_as4_8_no_shift_is_opened_beside_the_one_on_this_tablet() = runTest(timeout = 20.seconds) {
        shop.server.close()
        val bens = signedIn(BEN)
        bens.opened("500")
        container.session.end(ErrorCode.SignedOut)

        val anas = signedIn(ANA)
        assertEquals(ShiftProblem.OthersShift("Ben"), anas.refused("300"))
        assertEquals("what was typed stays", "300", anas.state.value.floatText)

        bens.closed("500")
        anas.opened("300")
    }

    @Test
    fun f013_a_shift_closed_elsewhere_since_does_not_stop_the_next() = runTest(timeout = 20.seconds) {
        shop.server.enqueue(apiResponse(200, me(openShift = """{"id":"shift2","opened_ms":1000,"opened_by":{"id":"u2","name":"Ben"},"float_minor":0}""")))
        shop.server.enqueue(apiResponse(404, """{"message":"None","code":"not_found"}"""))
        shop.server.enqueue(apiResponse(200, me(openShift = "null")))
        shop.answerRecords("""{"id":"shift3","opened_ms":2000,"opened_by":{"id":"u1","name":"Ana"},"float_minor":50000}""")

        assertEquals("shift3", ShiftViewModel(container).opened("500").shift.id)
    }

    /** As after a sign-in that the tablet checked by itself. */
    private fun signedIn(user: Ref): ShiftViewModel {
        container.session.start(sessionOf(user, token = null, "offline-${user.id}", "key-${user.id}"))
        return ShiftViewModel(container)
    }

    private suspend fun sell() {
        val sale = SaleViewModel(container)
        sale.tap(sale.state.mapNotNull { it.catalogue }.first().items.single())
        sale.confirm()
        assertTrue(sale.state.mapNotNull { it.recorded }.first().kept)
    }

    private suspend fun ShiftViewModel.open(float: String) {
        state.first { it.view == ShiftView.NoShift }
        floatChanged(float)
        openShift()
    }

    private suspend fun ShiftViewModel.opened(float: String) = run {
        open(float)
        state.first { !it.busy && it.view is ShiftView.Open }.let { (it.view as ShiftView.Open).shown }
    }

    private suspend fun ShiftViewModel.refused(float: String): ShiftProblem? = run {
        open(float)
        state.first { !it.busy && (it.problem != null || it.view is ShiftView.Open) }.problem
    }

    private suspend fun ShiftViewModel.closed(counted: String): ShiftView.Closed = run {
        show(ShiftSheet.Close)
        closeShift(counted)
        state.mapNotNull { it.view as? ShiftView.Closed }.first()
    }

    private fun me(openShift: String) = """{"user":{"id":"u1","name":"Ana"},"phone":{"id":"p1","name":"Counter 1"},
        "shop":{"id":"s1","name":"Main St","currency":"PHP","time_zone":"Asia/Manila"},"open_shift":$openShift}"""

    private companion object {
        val ANA = Ref("u1", "Ana")
        val BEN = Ref("u2", "Ben")
        val SOAP = CatalogueItem("soap", "Detergent", ItemKind.Product, 1_500, "sachet", onHand = 22, low = false, belowZero = false)
    }
}
