package app.wattlark.attendant.sale

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.PaymentMethods
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.pay.FoundNumber
import app.wattlark.attendant.pay.ReadReceipt
import app.wattlark.attendant.photos.ReceiptPhoto
import app.wattlark.attendant.record
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.ui.sale.RecordedSale
import app.wattlark.attendant.ui.sale.SaleProblem
import app.wattlark.attendant.ui.sale.SaleViewModel
import java.io.File
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.mapNotNull
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonObject
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** Paying by a method: the photo of the customer's receipt, before and while the sale is recorded (015 US8). */
class PayingTest {
    @get:Rule
    val main = MainRule()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
        shop.methods = METHODS
    }

    @After
    fun tearDown() = shop.close()

    @Test
    fun f015_as8_1_the_number_found_is_filled_in_and_nothing_is_recorded_until_confirmed() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()

        sale.photographed(PHOTO, receipt("7012345678901", amountMinor = 14_000))

        val payment = sale.state.value.payment
        assertEquals("7012345678901", payment.reference)
        assertTrue(sale.state.value.canConfirm)
        assertNull(payment.receipt!!.otherAmount(14_000))
        assertTrue(shop.records.records.first().isEmpty())

        val data = sale.recordedData()
        assertEquals("""{"number":"7012345678901","source":"read"}""", data["reference"].toString())
        assertEquals("""{"sha256":"${PHOTO.sha256}","amount_minor":14000}""", data["photo"].toString())
        assertNull("the next sale has its own receipt", sale.state.value.payment.receipt)
    }

    @Test
    fun f015_as8_2_of_several_numbers_the_attendant_picks_one() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()

        sale.photographed(PHOTO, receipt("111111", "222222"))
        assertEquals("", sale.state.value.payment.reference)
        assertFalse(sale.state.value.canConfirm)
        sale.pickNumber("222222")

        assertEquals("""{"number":"222222","source":"read"}""", sale.recordedData()["reference"].toString())
    }

    @Test
    fun f015_as8_3_without_a_number_it_is_typed_and_the_photo_stays() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()

        sale.photographed(PHOTO, receipt())
        assertFalse(sale.state.value.canConfirm)
        sale.referenceChanged("7012345678901")

        val data = sale.recordedData()
        assertEquals("""{"number":"7012345678901","source":"typed"}""", data["reference"].toString())
        assertEquals("""{"sha256":"${PHOTO.sha256}"}""", data["photo"].toString())
    }

    @Test
    fun f015_as8_4_a_corrected_number_goes_with_what_was_read() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        sale.photographed(PHOTO, receipt("7012345678907"))

        sale.referenceChanged("7012345678901 ")

        val expected = """{"number":"7012345678901","source":"corrected","read":"7012345678907"}"""
        assertEquals(expected, sale.recordedData()["reference"].toString())
    }

    @Test
    fun f015_as8_4_a_number_changed_back_counts_as_read() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        sale.photographed(PHOTO, receipt("111111", "222222"))
        sale.pickNumber("111111")

        sale.referenceChanged("11111")
        sale.referenceChanged("222222")

        assertEquals("""{"number":"222222","source":"read"}""", sale.recordedData()["reference"].toString())
    }

    @Test
    fun f015_as8_5_another_amount_is_shown_and_the_attendant_decides() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()

        sale.photographed(PHOTO, receipt("7012345678901", amountMinor = 10_400))

        assertEquals(10_400L, sale.state.value.payment.receipt!!.otherAmount(sale.state.value.totalMinor))
        assertTrue(sale.state.value.canConfirm)
    }

    @Test
    fun f015_as8_6_a_used_number_from_a_photo_is_refused_and_the_photo_stays_on_screen() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        sale.photographed(PHOTO, receipt("7012345678901"))
        shop.answerRecords("""{"message":"$USED","code":"reference_used"}""", outcome = "refused")

        sale.confirm()
        val state = sale.state.first { it.problem != null }

        assertEquals(SaleProblem.Refused(USED), state.problem)
        assertSame(PHOTO, state.payment.receipt!!.photo)
        assertTrue("nothing is kept for a refused sale", photos().isEmpty())
    }

    @Test
    fun f015_take_again_replaces_the_photo_and_its_number_until_the_sale_is_recorded() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        sale.photographed(PHOTO, receipt("111111", amountMinor = 14_000))
        val second = ReceiptPhoto("a sharper picture".toByteArray())

        sale.photographed(second, receipt("222222"))
        shop.answerRecords(RECORDED)
        sale.confirm()
        sale.photographed(PHOTO, receipt("333333"))
        sale.state.first { it.recorded != null }

        val data = shop.taken("/records").record()["data"]!!.jsonObject
        assertEquals("""{"number":"222222","source":"read"}""", data["reference"].toString())
        assertEquals("""{"sha256":"${second.sha256}"}""", data["photo"].toString())
        assertEquals(listOf(second.sha256), photos())
    }

    @Test
    fun f015_going_back_drops_the_photo_and_the_number_from_it() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        sale.photographed(PHOTO, receipt("7012345678901"))

        sale.closeSheet()

        val state = sale.state.value
        assertNull(state.payment.receipt)
        assertEquals("", state.payment.reference)
        assertEquals("the items are still there", 1, state.lines.size)
    }

    @Test
    fun f015_going_back_keeps_a_typed_number() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        sale.referenceChanged("7012345678901")

        sale.closeSheet()

        assertEquals("7012345678901", sale.state.value.payment.reference)
    }

    @Test
    fun f015_a_method_without_references_takes_no_photo() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        sale.photographed(PHOTO, receipt("7012345678901"))

        sale.payBy("card")

        assertEquals(setOf("shift", "lines", "payment", "version_id"), sale.recordedData().keys)
        assertTrue(photos().isEmpty())
    }

    @Test
    fun f015_as7_3_an_open_sale_keeps_its_items_when_its_method_goes_away() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        sale.referenceChanged("7012345678901")
        val before = sale.state.value

        shop.container.cache.keep(Answer.Methods, ApiResult.Ok(PaymentMethods(revision = 3, methods = emptyList()), through = 0))
        val state = sale.state.first { it.payment.methods.isEmpty() }

        assertEquals(before.lines, state.lines)
        assertTrue(state.sheetOpen)
        assertFalse("another way to pay is chosen first", state.canConfirm)
        sale.payCash()
        assertTrue(sale.state.value.canConfirm)
    }

    @Test
    fun f015_a_list_that_was_never_received_is_told_from_a_shop_with_only_cash() = runTest(timeout = 20.seconds) {
        val away = TestShop(folder.newFolder())
        away.server.close()
        val unknown = SaleViewModel(away.container).state.first { !it.loading }
        assertFalse(unknown.payment.isKnown)
        away.close()

        shop.methods = """{"revision":0,"methods":[]}"""
        val onlyCash = SaleViewModel(shop.container).state.first { it.payment.isKnown }
        assertFalse(onlyCash.payment.hasChoice)
    }

    @Test
    fun f015_a_photo_that_could_not_be_saved_is_said() = runTest(timeout = 20.seconds) {
        File(folder.root, "photos").writeText("in the way")
        val sale = payingByBpi()
        sale.photographed(PHOTO, receipt("7012345678901"))
        shop.answerRecords(RECORDED)

        sale.confirm()

        assertEquals(RecordedSale(14_000, kept = false, photoLost = true), sale.state.mapNotNull { it.recorded }.first())
    }

    /** One item of 140 pesos, paid by the method that asks for a reference. */
    private suspend fun payingByBpi(): SaleViewModel {
        shop.hasOpenShift()
        shop.server.enqueue(apiResponse(200, CATALOGUE))
        val sale = SaleViewModel(shop.container)
        val ready = sale.state.first { it.catalogue != null && it.payment.hasChoice }
        sale.tap(ready.catalogue!!.items.single())
        sale.openSheet()
        sale.payBy("bpi")
        return sale
    }

    private suspend fun SaleViewModel.recordedData(): JsonObject {
        shop.answerRecords(RECORDED)
        confirm()
        state.first { it.recorded != null }
        return shop.taken("/records").record()["data"]!!.jsonObject
    }

    private suspend fun photos() = shop.records.photos.first().map { it.sha256 }

    private fun receipt(vararg numbers: String, amountMinor: Long? = null) =
        ReadReceipt(numbers.map { FoundNumber(it, words = "Ref. No.") }, amountMinor)

    private companion object {
        val PHOTO = ReceiptPhoto("the picture".toByteArray())
        const val USED = "This reference is already on the ₱140.00 sale of 14:05."
        const val METHODS = """{"revision":2,"methods":[
            {"id":"bpi","version_id":"v1","name":"BPI","asks_reference":true},
            {"id":"card","version_id":"v2","name":"Card","asks_reference":false}]}"""
        const val CATALOGUE = """{"items":[{"id":"shoe","name":"Shoe cleaning","kind":"service","price_minor":14000}],"machines":[]}"""
        const val RECORDED = """{"id":"sale1","ts_ms":1765800000000,"payment":"method","total_minor":14000,"state":"recorded","lines":[],"on_hand":{}}"""
    }
}
