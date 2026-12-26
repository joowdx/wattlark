package app.wattlark.attendant.shift

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.LaterPayment
import app.wattlark.attendant.api.MethodTotal
import app.wattlark.attendant.api.OrderRef
import app.wattlark.attendant.api.Payment
import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.api.PaymentMethods
import app.wattlark.attendant.api.PaymentReference
import app.wattlark.attendant.api.PhotoNote
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.ReferenceSource
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.SaleState
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.api.SoldPhoto
import app.wattlark.attendant.api.UndoState
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.photos.ReceiptPhoto
import app.wattlark.attendant.photos.ServicePhoto
import app.wattlark.attendant.record
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.entry
import app.wattlark.attendant.ui.shift.ReceiptPicture
import app.wattlark.attendant.ui.shift.ShiftProblem
import app.wattlark.attendant.ui.shift.ShiftSheet
import app.wattlark.attendant.ui.shift.ShiftView
import app.wattlark.attendant.ui.shift.ShiftViewModel
import java.util.concurrent.TimeUnit.SECONDS
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.mapNotNull
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.After
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class ShiftViewModelTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop
    private val server get() = shop.server

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
    }

    @After
    fun tearDown() {
        shop.close()
    }

    @Test
    fun f013_without_the_server_a_shift_is_opened_and_closed_on_the_tablet() = runTest(timeout = 20.seconds) {
        val shift = offline()
        shift.state.first { it.view == ShiftView.NoShift }
        shift.floatChanged("500")

        shift.openShift()
        val shown = shift.state.filter { !it.busy }.mapNotNull { it.view as? ShiftView.Open }.first().shown
        assertEquals(50_000, shown.shift.floatMinor)
        assertEquals(Which(key = shop.records.records.first().single().made.key), shown.which)

        shift.show(ShiftSheet.Close)
        shift.closeShift("490")
        val closed = shift.state.mapNotNull { it.view as? ShiftView.Closed }.first()

        assertTrue(closed.kept)
        assertEquals(50_000L to -1_000L, closed.closing.summary.expectedMinor to closed.closing.summary.differenceMinor)
        assertEquals(49_000L, closed.closing.shift.countedMinor)
    }

    @Test
    fun f015_as4_1_a_closing_expects_only_cash_and_has_a_total_for_each_method() = runTest(timeout = 20.seconds) {
        val maya = Ref("maya", "Maya")
        val shift = openShiftWith(
            sale("sale1", null, 1_500),
            sale("sale2", maya, 7_500),
            sale("sale3", Ref("bpi", "BPI"), 2_000),
            sale("sale4", maya, 500),
        )

        shift.show(ShiftSheet.Close)
        shift.closeShift("500")
        val summary = shift.state.mapNotNull { it.view as? ShiftView.Closed }.first().closing.summary

        assertEquals("the float and the cash", 51_500L to -1_500L, summary.expectedMinor to summary.differenceMinor)
        assertEquals(listOf(MethodTotal("bpi", "BPI", 2_000), MethodTotal("maya", "Maya", 8_000)), summary.methods)
    }

    @Test
    fun f015_as4_4_a_method_no_sale_used_is_not_listed() = runTest(timeout = 20.seconds) {
        shop.container.cache.keep(
            Answer.Methods,
            ApiResult.Ok(PaymentMethods(revision = 2, methods = listOf(offered("bpi", "BPI"), offered("maya", "Maya"))), through = 0),
        )
        val voided = sale("sale2", Ref("bpi", "BPI"), 2_000).copy(state = SaleState.Voided)
        val shift = openShiftWith(sale("sale1", Ref("maya", "Maya"), 7_500), voided)

        val shown = shift.state.mapNotNull { it.view as? ShiftView.Open }.first().shown

        assertEquals(listOf(MethodTotal("maya", "Maya", 7_500)), shown.methods)
    }

    @Test
    fun f013_a_shift_from_the_last_answer_is_shown_without_the_server() = runTest(timeout = 20.seconds) {
        shop.hasOpenShift()

        val shift = offline()

        assertEquals("shift1", shift.state.mapNotNull { it.view as? ShiftView.Open }.first().shown.shift.id)
    }

    @Test
    fun f013_as2_1_a_shift_is_opened_when_the_server_takes_nothing() = runTest(timeout = 20.seconds) {
        listOf(apiResponse(426, "{}"), apiResponse(503, """{"message":"Stopped","code":"audit_broken"}""")).forEach { answer ->
            shop.container.cache.keep(Answer.ThisShop, ApiResult.Ok(Shop("s1", "Main St", "PHP", "Asia/Manila"), through = 0))
            server.enqueue(answer)

            val shift = ShiftViewModel(shop.container)

            shift.state.first { it.view == ShiftView.NoShift }
        }
    }

    @Test
    fun f013_a_shift_the_server_no_longer_has_is_not_shown() = runTest(timeout = 20.seconds) {
        shop.hasOpenShift()
        server.enqueue(apiResponse(200, ME))
        server.enqueue(apiResponse(404, """{"message":"None","code":"not_found"}"""))

        val shift = ShiftViewModel(shop.container)

        shift.state.first { it.view == ShiftView.NoShift }
    }

    @Test
    fun f013_an_opening_is_refused_while_another_attendants_shift_is_open() = runTest(timeout = 20.seconds) {
        server.enqueue(apiResponse(200, ME))
        server.enqueue(apiResponse(404, """{"message":"None","code":"not_found"}"""))
        val shift = ShiftViewModel(shop.container)
        shift.state.first { it.view == ShiftView.NoShift }
        shop.answerRecords("""{"message":"Ben has a shift open.","code":"shift_open"}""", outcome = "refused")
        shift.floatChanged("500")

        shift.openShift()

        assertEquals(ShiftProblem.Refused("Ben has a shift open."), shift.state.mapNotNull { it.problem }.first())
        repeat(2) { server.takeRequest() }
        val sent = server.takeRequest().record()
        assertEquals("50000", sent["data"]!!.jsonObject["opening_float_minor"]!!.jsonPrimitive.content)
        assertTrue(shop.records.records.first().isEmpty())
    }

    @Test
    fun f013_a_full_tablet_does_not_open_a_shift() = runTest(timeout = 20.seconds) {
        val shift = offline()
        shift.state.first { it.view == ShiftView.NoShift }
        shift.floatChanged("500")
        shop.records.disk.full = true

        shift.openShift()

        assertEquals(ShiftProblem.TabletFull, shift.state.mapNotNull { it.problem }.first())
        assertEquals("500", shift.state.value.floatText)
    }

    @Test
    fun f015_as8_9_a_photo_still_on_the_tablet_is_shown_from_there() = runTest(timeout = 20.seconds) {
        val shift = openShiftWith()
        shop.container.record(paidWithReceipt(), RECEIPT)
        val sale = shift.state.mapNotNull { (it.view as? ShiftView.Open)?.shown?.shift?.sales?.singleOrNull() }.first()
        assertEquals(PhotoState.Waiting, sale.photo)
        assertEquals("under the totals", 1, shift.state.first { it.photosToSend > 0 }.photosToSend)

        shift.showPhoto(sale)

        assertArrayEquals(RECEIPT.jpeg, (shift.picture() as ReceiptPicture.Here).jpeg)
    }

    @Test
    fun f021_as2_7_the_shift_is_asked_again_once_a_photo_was_sent() = runTest(timeout = 20.seconds) {
        val shift = openShiftOnServerWith()
        shop.taken("/shifts/current")
        val photo = ServicePhoto("shoe".toByteArray(), takenMs = 0)
        val shoes = Entry.SaleMade.Line(Ref("shoes", "Shoe cleaning"), ItemKind.Service, 1, 25_000, photos = listOf(SoldPhoto(1, photo.sha256, beforeMs = 0)))
        shop.container.record(Entry.SaleMade(Which(id = "shift1"), Paid.Cash, listOf(shoes)), null, listOf(photo))
        shift.state.first { it.photosToSend == 1 }

        shop.records.dropServicePhoto(shop.records.servicePhotos.first().single().photo)

        assertTrue("else it says that it is on another tablet", generateSequence { server.takeRequest(5, SECONDS) }.any { it.url.encodedPath.endsWith("/shifts/current") })
    }

    @Test
    fun f015_as8_9_a_photo_of_the_open_shift_is_shown_from_the_server() = runTest(timeout = 20.seconds) {
        val shift = openShiftOnServerWith(photographed("sale1"))
        server.enqueue(apiResponse(200, "the picture"))

        shift.showPhoto(photographed("sale1"))

        assertArrayEquals("the picture".toByteArray(), (shift.picture() as ReceiptPicture.Here).jpeg)
        assertEquals("Bearer session-token", shop.taken("/sales/sale1/receipt-photo").headers["Authorization"])
    }

    @Test
    fun f015_as8_9_a_photo_that_only_the_server_has_is_not_available_offline() = runTest(timeout = 20.seconds) {
        val shift = openShiftWith(photographed("sale1"))

        shift.showPhoto(photographed("sale1"))

        assertEquals(ReceiptPicture.Offline, shift.picture())
    }

    @Test
    fun f015_a_photo_that_the_server_lacks_is_said_to_be_not_here() = runTest(timeout = 20.seconds) {
        val shift = openShiftOnServerWith(photographed("sale1"))
        server.enqueue(apiResponse(404, """{"message":"None","code":"not_found"}"""))

        shift.showPhoto(photographed("sale1"))

        assertEquals(ReceiptPicture.NotHere, shift.picture())
    }

    @Test
    fun f015_as8_9_after_closing_no_photo_is_shown() = runTest(timeout = 20.seconds) {
        val sale = photographed("sale1")
        val shift = openShiftWith(sale)
        shift.showPhoto(sale)
        shift.picture()

        shift.closeShift("500")
        shift.state.first { it.view is ShiftView.Closed }
        assertNull(shift.state.value.sheet)
        shift.showPhoto(sale)

        assertNull(shift.state.value.sheet)
    }

    @Test
    fun f014_as8_11_taking_a_payment_back_is_asked_with_the_reason() = runTest(timeout = 20.seconds) {
        val payment = laterPayment()
        shop.container.cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shiftWith().copy(earlier = listOf(payment)), through = 0))
        val shift = offline().also { shift -> shift.state.first { it.view is ShiftView.Open } }
        assertTrue(payment.canBeTakenBack)

        shift.show(ShiftSheet.UndoPayment(payment))
        shift.undoPayment(payment, "Wrong order")
        val open = shift.state.mapNotNull { (it.view as? ShiftView.Open)?.shown }.first { it.shift.earlier.single().undo != null }

        assertEquals(UndoState.Requested, open.shift.earlier.single().undo)
        assertFalse(open.shift.earlier.single().canBeTakenBack)
        assertEquals("it counts until then", 64_000L, open.expectedMinor)
        assertEquals(Entry.UndoAsked(Which(id = "p1"), "Wrong order"), shop.records.records.first().single().entry())
        assertNull(shift.state.first { !it.busy }.sheet)
    }

    @Test
    fun f014_a_payments_photo_is_shown_from_the_server() = runTest(timeout = 20.seconds) {
        val shift = openShiftOnServerWith()
        server.enqueue(apiResponse(200, "the picture"))

        shift.showPhoto(laterPayment().copy(photo = PhotoState.Here))

        assertArrayEquals("the picture".toByteArray(), (shift.picture() as ReceiptPicture.Here).jpeg)
        shop.taken("/payments/p1/receipt-photo")
    }

    private fun laterPayment() = LaterPayment("p1", "k1", OrderRef("o9", 9), tsMs = 5_000, amountMinor = 14_000)

    private suspend fun ShiftViewModel.picture() =
        state.mapNotNull { (it.sheet as? ShiftSheet.Photo)?.picture }.first { it != ReceiptPicture.Loading }

    private fun photographed(id: String) = sale(id, Ref("bpi", "BPI"), 14_000).copy(photo = PhotoState.Here)

    private fun paidWithReceipt() = Entry.SaleMade(
        Which(id = "shift1"),
        Paid.By(Ref("bpi", "BPI"), "v1", PaymentReference("7012345678901", ReferenceSource.Read), PhotoNote(RECEIPT.sha256)),
        listOf(Entry.SaleMade.Line(Ref("soap", "Soap"), ItemKind.Product, quantity = 1, priceMinor = 14_000)),
    )

    private suspend fun offline(): ShiftViewModel {
        shop.container.cache.keep(Answer.ThisShop, ApiResult.Ok(Shop("s1", "Main St", "PHP", "Asia/Manila"), through = 0))
        server.close()
        return ShiftViewModel(shop.container)
    }

    private suspend fun openShiftWith(vararg sales: Sale): ShiftViewModel {
        shop.container.cache.keep(Answer.OpenShift("u1"), ApiResult.Ok(shiftWith(*sales), through = 0))
        return offline().also { shift -> shift.state.first { it.view is ShiftView.Open } }
    }

    private suspend fun openShiftOnServerWith(vararg sales: Sale): ShiftViewModel {
        server.enqueue(apiResponse(200, ME))
        server.enqueue(apiResponse(200, ApiJson.encodeToString(shiftWith(*sales))))
        return ShiftViewModel(shop.container).also { shift -> shift.state.first { it.view is ShiftView.Open } }
    }

    private fun shiftWith(vararg sales: Sale) =
        Shift("shift1", openedMs = 1_000, openedBy = Ref("u1", "Ana"), floatMinor = 50_000, sales = sales.toList())

    private fun sale(id: String, method: Ref?, minor: Long) = Sale(
        id,
        1_000,
        if (method == null) Payment.Cash else Payment.Method,
        method,
        totalMinor = minor,
        state = SaleState.Recorded,
        lines = emptyList(),
    )

    private fun offered(id: String, name: String) = PaymentMethod(id, versionId = "$id-1", name = name, asksReference = true)

    private companion object {
        val RECEIPT = ReceiptPhoto("the picture".toByteArray())
        const val ME = """{"user":{"id":"u1","name":"Ana"},"phone":{"id":"p1","name":"Counter 1"},
            "shop":{"id":"s1","name":"Main St","currency":"PHP","time_zone":"Asia/Manila"}}"""
    }
}
