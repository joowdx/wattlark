package app.wattlark.attendant.sale

import app.wattlark.attendant.MainRule
import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.api.PaymentMethods
import app.wattlark.attendant.api.ReceiptDetails
import app.wattlark.attendant.api.ReceiptStanding
import app.wattlark.attendant.api.apiResponse
import app.wattlark.attendant.pay.FoundNumber
import app.wattlark.attendant.pay.PaymentExamples
import app.wattlark.attendant.pay.ReadReceipt
import app.wattlark.attendant.pay.ShownCode
import app.wattlark.attendant.photos.ReceiptPhoto
import app.wattlark.attendant.record
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.ui.components.Status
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

/** Paying by a method: the code on screen (015 US2), and the photo of the customer's receipt (US8). */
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
    fun f015_as2_1_the_code_on_screen_holds_the_sales_total() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        assertEquals(ShownCode.Ready(CODE.withAmount.getValue(14_000), customerTypes = false), sale.state.value.code)

        sale.payCash()
        assertNull("cash has no code", sale.state.value.code)
        sale.payBy("card")
        assertNull("this method has none either", sale.state.value.code)
    }

    @Test
    fun f015_a_removed_line_cannot_come_back_once_the_code_shows_the_total() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        sale.payCash()
        val line = sale.state.value.lines.first()
        sale.remove(line)
        assertEquals(line, sale.state.value.removed?.line)

        sale.payBy("bpi")
        assertNull(sale.state.value.removed)
    }

    @Test
    fun f015_as2_2_without_the_same_account_no_code_is_shown() = runTest(timeout = 20.seconds) {
        shop.methods = METHODS.replace(CODE.content, CODE.content.dropLast(9))

        assertEquals(ShownCode.Broken, payingByBpi().state.value.code)
    }

    @Test
    fun f015_as2_4_a_code_that_takes_no_amount_is_the_owners_and_the_customer_types() = runTest(timeout = 20.seconds) {
        shop.methods = METHODS.replace(""""takes_amount":true""", """"takes_amount":false""")

        assertEquals(ShownCode.Ready(CODE.content, customerTypes = true), payingByBpi().state.value.code)
    }

    @Test
    fun f015_as2_5_a_code_not_accepted_is_shown_without_the_amount_until_the_screen_closes() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()

        sale.codeNotAccepted()
        assertEquals(ShownCode.Ready(CODE.content, customerTypes = true), sale.state.value.code)

        sale.payCash()
        sale.payBy("bpi")
        assertEquals(ShownCode.Ready(CODE.withAmount.getValue(14_000), customerTypes = false), sale.state.value.code)
    }

    @Test
    fun f015_as2_6_no_sale_exists_until_it_is_recorded_with_its_reference() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        listOf("", "12345", "7012_345678", "7".repeat(33)).forEach {
            sale.referenceChanged(it)
            assertFalse(it, sale.state.value.canConfirm)
        }
        sale.referenceChanged("7012 345 678901")
        assertTrue(sale.state.value.canConfirm)
        assertTrue(shop.records.records.first().isEmpty())

        val data = sale.recordedData()
        assertEquals("\"v1\"", data["version_id"].toString())
        assertEquals("""{"number":"7012 345 678901","source":"typed"}""", data["reference"].toString())
    }

    @Test
    fun f015_as2_7_going_back_from_the_code_records_nothing_and_keeps_the_items() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        val before = sale.state.value

        sale.payCash()

        val state = sale.state.value
        assertEquals(before.lines, state.lines)
        assertTrue("the sale is still open", state.sheetOpen)
        assertTrue(state.payment.isCash)
        assertTrue(shop.records.records.first().isEmpty())
    }

    @Test
    fun f015_as2_8_a_number_of_a_sale_waiting_on_this_tablet_is_refused_naming_that_sale() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        shop.server.close()
        sale.referenceChanged("7012345678901")
        sale.confirm()
        sale.state.first { it.recorded != null }

        sale.payAgain("card")
        sale.confirm()
        sale.state.first { it.recorded != null && it.lines.isEmpty() }
        sale.payAgain("bpi")
        sale.referenceChanged("7012345678901")
        sale.confirm()
        val state = sale.state.first { it.problem != null }

        val kept = shop.records.records.first()
        val used = (state.problem as SaleProblem.ReferenceUsed).used
        assertEquals(14_000L, used.totalMinor)
        assertEquals(shop.container.clock.timesOf(kept).first().ms, used.madeMs)
        assertEquals("the items are still there", 1, state.lines.size)
        assertFalse(state.busy)
        assertEquals("nothing more is kept", 2, kept.size)

        shop.container.record(Entry.VoidAsked(Which(key = kept.first().made.key), "Wrong item"))
        sale.confirm()
        sale.state.first { it.recorded != null && it.lines.isEmpty() }
    }

    @Test
    fun f015_nothing_changes_while_the_sale_is_being_recorded() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        sale.referenceChanged("7012345678901")
        shop.answerRecords(RECORDED)

        sale.confirm()
        sale.payCash()
        sale.referenceChanged("1111111")

        assertEquals("7012345678901", sale.state.value.payment.reference)
        assertFalse(sale.state.value.payment.isCash)
        sale.state.first { it.recorded != null }
    }

    @Test
    fun f015_as8_1_the_number_found_is_filled_in_and_nothing_is_recorded_until_confirmed() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()

        sale.photographed(PHOTO, receipt("7012345678901", amountMinor = 14_000))

        val payment = sale.state.value.payment
        assertEquals("7012345678901", payment.reference)
        assertTrue(sale.state.value.canConfirm)
        assertTrue(shop.records.records.first().isEmpty())

        val data = sale.recordedData()
        assertEquals("""{"number":"7012345678901","source":"read"}""", data["reference"].toString())
        assertEquals("""{"sha256":"${PHOTO.sha256}","amount_minor":14000,"receipt":{"reference":"7012345678901"}}""", data["photo"].toString())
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

        assertEquals(10_400L, sale.state.value.payment.receipt!!.read.amountMinor)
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
        assertEquals("""{"sha256":"${second.sha256}","receipt":{"reference":"222222"}}""", data["photo"].toString())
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
    fun f015_as8_1_a_number_from_a_photo_waits_until_it_is_compared() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        sale.photographed(PHOTO, receipt("7012345678901"))
        assertFalse(sale.state.value.payment.receipt!!.isCompared)

        sale.useNumber()
        assertTrue(sale.state.value.payment.receipt!!.isCompared)
        assertEquals("7012345678901", sale.state.value.payment.reference)

        sale.photographed(PHOTO, receipt("7012345678902"))
        assertFalse("another photo is compared again", sale.state.value.payment.receipt!!.isCompared)
    }

    @Test
    fun f015_a_number_that_was_not_compared_is_not_used() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        sale.photographed(PHOTO, receipt("7012345678901"))

        sale.dropReceipt()

        val payment = sale.state.value.payment
        assertNull(payment.receipt)
        assertEquals("", payment.reference)
        assertEquals("the customer still pays by it", "bpi", payment.method?.id)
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
    fun f015_as7_1_without_the_server_the_code_is_the_same() = runTest(timeout = 20.seconds) {
        val online = payingByBpi().state.value.code
        shop.server.close()

        val offline = SaleViewModel(shop.started())
        offline.state.first { it.catalogue != null && it.payment.hasChoice }
        offline.payAgain("bpi")

        assertEquals(CODE.withAmount.getValue(14_000), (online as ShownCode.Ready).content)
        assertEquals(online, offline.state.value.code)
    }

    @Test
    fun f015_as7_3_a_payment_under_way_keeps_the_method_on_screen() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        sale.referenceChanged("7012345678901")
        val before = sale.state.value

        shop.takesOnly(changedBpi())
        val changed = sale.state.first { it.payment.methods.size == 1 }
        assertEquals("the customer may have scanned it", before.code, changed.code)
        assertEquals("BPI", changed.payment.method?.name)

        shop.takesOnly()
        val off = sale.state.first { it.payment.methods.isEmpty() }
        assertEquals(before.code, off.code)
        assertTrue("what was paid can be recorded", off.canConfirm)
        assertEquals("\"v1\"", sale.recordedData()["version_id"].toString())
    }

    @Test
    fun f015_as6_8_the_number_on_screen_stays_when_the_owner_changes_it() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        sale.payCash()
        sale.payBy("card")

        shop.takesOnly(PaymentMethod("card", "v9", "Card", asksReference = false, number = "0917 555 0199"))
        val changed = sale.state.first { it.payment.methods.size == 1 }

        assertEquals("0917 555 0123", changed.payment.method?.number)
        assertEquals("\"v2\"", sale.recordedData()["version_id"].toString())
    }

    @Test
    fun f015_as7_3_the_next_payment_uses_the_changed_method() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        shop.takesOnly(changedBpi())
        sale.state.first { it.payment.methods.size == 1 }

        sale.payCash()
        sale.payBy("bpi")

        assertEquals("v9", sale.state.value.payment.method?.versionId)
    }

    @Test
    fun f015_a_method_that_was_turned_off_can_no_longer_be_chosen() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        sale.payCash()
        shop.takesOnly()
        sale.state.first { it.payment.methods.isEmpty() }

        sale.payBy("bpi")

        assertTrue(sale.state.value.payment.isCash)
    }

    @Test
    fun f015_a_new_price_waits_while_the_customer_pays() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        val before = sale.state.value

        shop.pricesAre(NEW_CATALOGUE)
        val state = sale.state.first { it.catalogue != before.catalogue }
        assertEquals(14_000, state.totalMinor)
        assertEquals(before.code, state.code)

        sale.payCash()
        assertEquals(15_000, sale.state.value.totalMinor)
    }

    @Test
    fun f015_a_price_the_server_refuses_is_replaced_also_under_a_code() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        sale.referenceChanged("7012345678901")
        shop.answerRecords("""{"message":"Prices changed.","code":"price_changed"}""", outcome = "refused")
        shop.server.enqueue(apiResponse(200, NEW_CATALOGUE))

        sale.confirm()
        val state = sale.state.first { !it.busy && it.banner == Status.PricesChanged }

        assertEquals(15_000, state.totalMinor)
        assertEquals("7012345678901", state.payment.reference)
        assertEquals("bpi", state.payment.method?.id)
    }

    @Test
    fun f015_a_typed_number_does_not_go_to_the_next_customer() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        sale.referenceChanged("7012345678901")
        sale.payCash()
        val line = sale.state.value.lines.single()

        sale.remove(line)
        sale.undoRemove()
        assertEquals("taken back, it is the same sale", "7012345678901", sale.state.value.payment.reference)

        sale.remove(line)
        sale.payAgain("bpi")
        assertEquals("", sale.state.value.payment.reference)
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

    @Test
    fun f026_as5_7_all_that_was_read_goes_with_the_photo() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()

        sale.photographed(PHOTO, ReadReceipt(listOf(FoundNumber("7AD1 40EC B92F", "Reference ID")), 14_000, DETAILS))

        val data = sale.recordedData()
        assertEquals("""{"number":"7AD1 40EC B92F","source":"read"}""", data["reference"].toString())
        assertEquals(
            """{"sha256":"${PHOTO.sha256}","amount_minor":14000,"receipt":{"reference":"7AD1 40EC B92F","instapay":"305917","day":"2026-12-27",""" +
                """"time":"10:32","account":"******4471","account_name":"L*** S.","fee_minor":1500,"state":"complete"}}""",
            data["photo"].toString(),
        )
    }

    @Test
    fun f026_as5_3_an_instapay_number_used_as_the_reference_is_no_reference_of_the_receipt() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()

        sale.photographed(PHOTO, ReadReceipt(listOf(FoundNumber("305917", "InstaPay Ref. No.", isInstaPay = true)), null, ReceiptDetails(instapay = "305917")))

        val data = sale.recordedData()
        assertEquals("""{"number":"305917","source":"read"}""", data["reference"].toString())
        assertEquals("""{"sha256":"${PHOTO.sha256}","receipt":{"instapay":"305917"}}""", data["photo"].toString())
    }

    @Test
    fun f026_as6_7_a_number_typed_with_other_spaces_or_capitals_is_the_one_read() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        sale.photographed(PHOTO, receipt("7AD1 40EC B92F"))

        sale.referenceChanged("7ad140ec-b92f")

        assertEquals("""{"number":"7ad140ec-b92f","source":"read"}""", sale.recordedData()["reference"].toString())
    }

    @Test
    fun f026_as6_5_a_payment_waiting_here_with_the_same_instapay_number_is_found_without_the_server() = runTest(timeout = 20.seconds) {
        val sale = payingByBpi()
        shop.server.close()
        sale.photographed(PHOTO, ReadReceipt(listOf(FoundNumber("111111", "Ref No.")), null, DETAILS))
        assertNull("none waits yet", sale.lookedUp().sameInstaPay)
        sale.confirm()
        sale.state.first { it.recorded != null }

        sale.payAgain("bpi")
        sale.photographed(ReceiptPhoto("another".toByteArray()), ReadReceipt(listOf(FoundNumber("222222", "Ref No.")), null, DETAILS))

        assertEquals(14_000L, sale.lookedUp().sameInstaPay?.totalMinor)
        assertTrue("the attendant decides", sale.state.value.canConfirm)
    }

    private suspend fun SaleViewModel.lookedUp() = state.mapNotNull { it.payment.receipt?.background }.first()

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

    /** The shop's methods after the owner changed them. */
    private suspend fun TestShop.takesOnly(vararg methods: PaymentMethod) {
        val revision = container.cache.last(Answer.Methods)!!.value.revision + 1
        container.cache.keep(Answer.Methods, ApiResult.Ok(PaymentMethods(revision, methods.toList()), through = 0))
    }

    private suspend fun TestShop.pricesAre(catalogue: String) =
        container.cache.keep(Answer.Prices, ApiResult.Ok(ApiJson.decodeFromString<Catalogue>(catalogue), through = 0))

    /** With another account, and the name of now. */
    private fun changedBpi() = PaymentMethod("bpi", "v9", "BPI savings", asksReference = true, number = "0917 555 0124")

    private fun SaleViewModel.payAgain(method: String) {
        tap(state.value.catalogue!!.items.single())
        openSheet()
        payBy(method)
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
        val DETAILS = ReceiptDetails(null, "305917", "2026-12-27", "10:32", "******4471", "L*** S.", 1_500, ReceiptStanding.Complete)
        val PHOTO = ReceiptPhoto("the picture".toByteArray())
        const val USED = "This reference is already on the ₱140.00 sale of 14:05."
        val CODE = PaymentExamples.personal
        val METHODS = """{"revision":2,"methods":[
            {"id":"bpi","version_id":"v1","name":"BPI","asks_reference":true,"code":{"content":"${CODE.content}","kind":"personal","account_name":"${CODE.accountName}","takes_amount":true}},
            {"id":"card","version_id":"v2","name":"Card","asks_reference":false,"number":"0917 555 0123"}]}"""
        const val CATALOGUE = """{"items":[{"id":"shoe","name":"Shoe cleaning","kind":"service","price_minor":14000}],"machines":[]}"""
        val NEW_CATALOGUE = CATALOGUE.replace("14000", "15000")
        const val RECORDED = """{"id":"sale1","ts_ms":1765800000000,"payment":"method","total_minor":14000,"state":"recorded","lines":[],"on_hand":{}}"""
    }
}
