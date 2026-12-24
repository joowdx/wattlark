package app.wattlark.attendant.records

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Payment
import app.wattlark.attendant.api.PaymentReference
import app.wattlark.attendant.api.PhotoNote
import app.wattlark.attendant.api.RecordKind
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.SaleLineRequest
import app.wattlark.attendant.api.StockEntryLine
import app.wattlark.attendant.api.StockEntryType
import java.util.UUID
import kotlinx.serialization.KSerializer
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.encodeToJsonElement
import kotlinx.serialization.json.put

/** Who records: the attendant, and the sign-in they do it under. */
data class Seller(val signInId: String, val user: Ref)

/** A shift or sale by the server's id, or by the key of the record that made it while the server lacks it. */
@Serializable
data class Which(val id: String? = null, val key: String? = null)

/** How a sale was paid; by a method, with the name that the screens show until the server has the sale. */
@Serializable
sealed interface Paid {
    @Serializable
    @SerialName("cash")
    data object Cash : Paid

    @Serializable
    @SerialName("method")
    data class By(
        val method: Ref,
        val versionId: String,
        val reference: PaymentReference? = null,
        val photo: PhotoNote? = null,
    ) : Paid
}

val Paid.payment: Payment
    get() = when (this) {
        Paid.Cash -> Payment.Cash
        is Paid.By -> Payment.Method
    }

/** The photo of its receipt, for a sale that has one. */
val Entry.photo: PhotoNote? get() = ((this as? Entry.SaleMade)?.paid as? Paid.By)?.photo

/** What an attendant did, with the names and prices that the screens show until the server has it. */
@Serializable
sealed interface Entry {
    @Serializable
    @SerialName("shift_opened")
    data class ShiftOpened(val floatMinor: Long) : Entry

    @Serializable
    @SerialName("shift_closed")
    data class ShiftClosed(val shift: Which, val countedMinor: Long) : Entry

    @Serializable
    @SerialName("sale_made")
    data class SaleMade(val shift: Which, val paid: Paid, val lines: List<Line>) : Entry {
        @Serializable
        data class Line(val item: Ref, val kind: ItemKind, val machine: Ref?, val quantity: Long, val priceMinor: Long)

        val totalMinor: Long get() = lines.sumOf { it.quantity * it.priceMinor }
    }

    @Serializable
    @SerialName("void_asked")
    data class VoidAsked(val sale: Which, val reason: String) : Entry

    @Serializable
    @SerialName("stock_moved")
    data class StockMoved(val move: StockEntryType, val lines: List<StockEntryLine>) : Entry
}

val Entry.kind: RecordKind
    get() = when (this) {
        is Entry.ShiftOpened -> RecordKind.ShiftOpen
        is Entry.ShiftClosed -> RecordKind.ShiftClose
        is Entry.SaleMade -> RecordKind.Sale
        is Entry.VoidAsked -> RecordKind.VoidRequest
        is Entry.StockMoved -> RecordKind.Stock
    }

/** The record's `data` as contracts/device-records.md has it. */
fun Entry.data(): JsonObject = buildJsonObject {
    fun <T> set(name: String, shape: KSerializer<T>, value: T) = put(name, ApiJson.encodeToJsonElement(shape, value))
    when (val entry = this@data) {
        is Entry.ShiftOpened -> put("opening_float_minor", entry.floatMinor)
        is Entry.ShiftClosed -> {
            set("shift", Which.serializer(), entry.shift)
            put("counted_minor", entry.countedMinor)
        }
        is Entry.SaleMade -> {
            set("shift", Which.serializer(), entry.shift)
            put("lines", ApiJson.encodeToJsonElement(entry.lines.map { SaleLineRequest(it.item.id, it.quantity, it.machine?.id, it.priceMinor) }))
            set("payment", Payment.serializer(), entry.paid.payment)
            (entry.paid as? Paid.By)?.let { by ->
                put("version_id", by.versionId)
                by.reference?.let { set("reference", PaymentReference.serializer(), it) }
                by.photo?.let { set("photo", PhotoNote.serializer(), it) }
            }
        }
        is Entry.VoidAsked -> {
            set("sale", Which.serializer(), entry.sale)
            put("reason", entry.reason)
        }
        is Entry.StockMoved -> {
            set("type", StockEntryType.serializer(), entry.move)
            put("lines", ApiJson.encodeToJsonElement(entry.lines))
        }
    }
}

fun newRecordKey() = UUID.randomUUID().toString()

fun Entry.madeBy(seller: Seller, tablet: TabletClock, key: String = newRecordKey()) = NewRecord(
    key = key,
    kind = kind,
    signInId = seller.signInId,
    attendant = seller.user,
    boot = tablet.boot,
    elapsedMs = tablet.elapsedMs(),
    content = ApiJson.encodeToString(Entry.serializer(), this),
)

/** Null when the tablet can no longer read what it kept. */
fun KeptRecord.entry(): Entry? = try {
    ApiJson.decodeFromString(Entry.serializer(), made.content)
} catch (_: SerializationException) {
    null
}
