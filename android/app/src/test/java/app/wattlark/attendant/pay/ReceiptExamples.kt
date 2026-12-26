package app.wattlark.attendant.pay

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ReceiptDetails
import app.wattlark.attendant.api.ReceiptStanding
import java.io.File
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

/** Made-up receipts in the layouts of some apps, with what must be read from each (026 research R14). */
object ReceiptExamples {
    @Serializable
    data class Example(val what: String, private val lines: List<Line>, @SerialName("read") val expected: Expected) {
        val read: ReadReceipt by lazy { ReceiptReader.read(lines.map { it.photoLine }.upright()) }
    }

    @Serializable
    data class Line(val text: String, private val box: List<Int>? = null, private val corners: List<Int>? = null) {
        val photoLine: PhotoLine
            get() {
                val places = corners ?: box!!.let { (left, top, right, bottom) -> listOf(left, top, right, top, right, bottom, left, bottom) }
                return PhotoLine(text, places.chunked(2) { (x, y) -> Corner(x, y) })
            }
    }

    @Serializable
    data class Expected(
        val numbers: List<String>,
        @SerialName("amount_minor") val amountMinor: Long? = null,
        val instapay: String? = null,
        val day: String? = null,
        val time: String? = null,
        val account: String? = null,
        @SerialName("account_name") val accountName: String? = null,
        @SerialName("fee_minor") val feeMinor: Long? = null,
        val state: ReceiptStanding? = null,
    ) {
        val details get() = ReceiptDetails(null, instapay, day, time, account, accountName, feeMinor, state)
    }

    @Serializable
    private data class Examples(val receipts: List<Example>)

    val all: List<Example> = ApiJson.decodeFromString(Examples.serializer(), File("../../tests/fixtures/receipt_texts.json").readText()).receipts

    fun named(start: String) = all.single { it.what.startsWith(start) }
}
