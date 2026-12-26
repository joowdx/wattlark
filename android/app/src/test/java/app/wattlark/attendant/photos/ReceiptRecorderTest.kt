package app.wattlark.attendant.photos

import app.wattlark.attendant.TestShop
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.PaymentReference
import app.wattlark.attendant.api.PhotoNote
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.ReferenceSource
import app.wattlark.attendant.record
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Paid
import app.wattlark.attendant.records.Recorded
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.data
import app.wattlark.attendant.records.entry
import java.io.File
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.After
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** A sale with its receipt's photo: the picture and the record are kept or dropped together (015 research R12). */
class ReceiptRecorderTest {
    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var shop: TestShop
    private val photo = ReceiptPhoto("the picture".toByteArray(), text = "Ref No. 7012345678901")
    private val pictures get() = File(folder.root, "photos")

    @Before
    fun setUp() {
        shop = TestShop(folder.root)
    }

    @After
    fun tearDown() = shop.close()

    @Test
    fun f015_as8_1_the_record_names_the_photo_and_how_the_number_was_read() = runTest(timeout = 20.seconds) {
        shop.answerRecords("{}")

        val result = shop.container.record(sale(PaymentReference("7012345678901", ReferenceSource.Corrected, read = "7012345678907")), photo)

        assertTrue(!result.photoLost && result.result is Recorded.Stored)
        val record = shop.taken("/records").record()
        val data = record["data"]!!.jsonObject
        assertEquals("""{"number":"7012345678901","source":"corrected","read":"7012345678907"}""", data["reference"].toString())
        assertEquals("""{"sha256":"${photo.sha256}","amount_minor":10400}""", data["photo"].toString())
        val key = record["key"]!!.jsonPrimitive.content
        assertEquals("the photo waits after the sale is there", listOf(key to photo.sha256), kept())
        assertArrayEquals(photo.jpeg, shop.container.photos.read(key))
        assertEquals("026 AS5-7", photo.text, shop.container.photos.text(key)?.decodeToString())
    }

    @Test
    fun f015_as8_7_without_the_server_both_wait() = runTest(timeout = 20.seconds) {
        shop.server.close()

        val result = shop.container.record(sale(), photo)

        assertEquals(RecordedWithPhoto(Recorded.Kept, photoLost = false), result)
        assertEquals(listOf(shop.records.records.first().single().made.key to photo.sha256), kept())
    }

    @Test
    fun f015_a_refused_sale_leaves_no_photo() = runTest(timeout = 20.seconds) {
        shop.answerRecords("""{"message":"Used before.","code":"reference_used"}""", outcome = "refused")

        val result = shop.container.record(sale(), photo)

        assertTrue(result.result is Recorded.Refused)
        assertEquals(emptyList<Any>(), kept())
        assertEquals(emptyList<String>(), pictures.list().orEmpty().toList())
    }

    @Test
    fun f015_a_full_tablet_that_takes_no_sale_keeps_no_photo() = runTest(timeout = 20.seconds) {
        shop.records.disk.full = true

        val result = shop.container.record(sale(), photo)

        assertEquals(Recorded.Full, result.result)
        assertEquals(emptyList<String>(), pictures.list().orEmpty().toList())
    }

    @Test
    fun f015_without_room_for_the_photo_the_sale_goes_on_with_a_typed_number() = runTest(timeout = 20.seconds) {
        shop.server.close()
        pictures.writeText("in the way")

        val result = shop.container.record(sale(), photo)

        assertEquals(RecordedWithPhoto(Recorded.Kept, photoLost = true), result)
        val data = shop.records.records.first().single().entry()!!.data()
        assertEquals("""{"number":"7012345678901","source":"typed"}""", data["reference"].toString())
        assertNull("the server would wait for it", data["photo"])
        assertEquals(emptyList<Any>(), kept())
    }

    private suspend fun kept() = shop.records.photos.first().map { it.key to it.sha256 }

    private fun sale(reference: PaymentReference = PaymentReference("7012345678901", ReferenceSource.Read)) = Entry.SaleMade(
        Which(id = "shift1"),
        Paid.By(Ref("bpi", "BPI"), versionId = "v1", reference = reference, photo = PhotoNote(photo.sha256, amountMinor = 10_400)),
        listOf(Entry.SaleMade.Line(Ref("soap", "Soap"), ItemKind.Product, quantity = 1, priceMinor = 14_000)),
    )
}
