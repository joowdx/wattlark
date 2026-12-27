package app.wattlark.attendant.records

import app.wattlark.attendant.api.ApiJson
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.api.ExtraAddOnRequest
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.NoPhoto
import app.wattlark.attendant.api.Payment
import app.wattlark.attendant.api.PaymentReference
import app.wattlark.attendant.api.PhotoNote
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.RecordKind
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.Running
import app.wattlark.attendant.api.SaleAddOnRequest
import app.wattlark.attendant.api.SaleLineRequest
import app.wattlark.attendant.api.SalePartRequest
import app.wattlark.attendant.api.SoldPhoto
import app.wattlark.attendant.api.StockEntryLine
import app.wattlark.attendant.api.StockEntryType
import app.wattlark.attendant.api.Thing
import app.wattlark.attendant.sale.SoldPlace
import java.util.UUID
import kotlinx.serialization.KSerializer
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.SerializationException
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.addJsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.encodeToJsonElement
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray

/** Who records: the attendant, and the sign-in they do it under. */
data class Seller(val signInId: String, val user: Ref)

/**
 * A shift, sale, order, step or payment by the server's id, or by the key of the record that made it while the
 * server lacks it; an order by the key of its sale.
 */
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

    /** Not yet: the order is paid when it is fetched. */
    @Serializable
    @SerialName("later")
    data object Later : Paid
}

val Paid.payment: Payment
    get() = when (this) {
        Paid.Cash -> Payment.Cash
        is Paid.By -> Payment.Method
        Paid.Later -> Payment.Later
    }

/** How the money that came with it was paid. */
val Entry.paid: Paid?
    get() = when (this) {
        is Entry.SaleMade -> paid
        is Entry.AddedToOrder -> paid
        is Entry.OrderPaid -> paid
        else -> null
    }

/** What was paid or is owed for it; null when it is not about money. */
val Entry.moneyMinor: Long?
    get() = when (this) {
        is Entry.SaleMade -> totalMinor
        is Entry.AddedToOrder -> totalMinor
        is Entry.OrderPaid -> amountMinor
        else -> null
    }

/** The photo of its receipt, for a sale or a payment that has one. */
val Entry.photo: PhotoNote? get() = (paid as? Paid.By)?.photo

/** The photos of what was sold that come with it. */
val Entry.servicePhotos: SoldPhotos?
    get() = when (this) {
        is Entry.SaleMade -> {
            val taken = lines.flatMap { line -> line.photos + line.parts.flatMap { it.photos } }
            SoldPhotos(taken.map { it.sha256 }.toSet(), ofOrder = number != null).takeIf { taken.isNotEmpty() }
        }
        is Entry.PhotoChanged -> adds?.let { SoldPhotos(setOf(it.sha256), ofOrder = true) }
        else -> null
    }

/** The customer's name, which goes beside the record's data and is never kept with it on the server. */
val Entry.customer: String?
    get() = when (this) {
        is Entry.SaleMade -> name
        is Entry.OrderNamed -> name
        else -> null
    }

/** What happened to the clothes of another order that were in the machine. */
@Serializable
enum class Others {
    @SerialName("taken_out") TakenOut,
    @SerialName("together") Together,
}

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
    data class SaleMade(
        val shift: Which,
        val paid: Paid,
        val lines: List<Line>,
        /** Of its order, which a sale with a wash, a dry or a tracked service makes. */
        val number: Long? = null,
        /** On the bag, also without an order. */
        val name: String? = null,
    ) : Entry {
        @Serializable
        data class Line(
            val item: Ref,
            val kind: ItemKind,
            val quantity: Long,
            val priceMinor: Long,
            val parts: List<Part> = emptyList(),
            /** As its item was when it was added (021). */
            val tracked: Boolean = false,
            val asksPhoto: Asks = Asks.No,
            val asksName: Asks = Asks.No,
            val photos: List<SoldPhoto> = emptyList(),
            /** Why a required one is missing. */
            val noPhoto: NoPhoto? = null,
            val addOns: List<AddOn> = emptyList(),
            val queueId: String? = null,
        ) {
            val totalMinor: Long get() = quantity * priceMinor + addOns.sumOf { it.totalMinor }

            /** Everything that was sold with it: what is in all its packages, or the item itself. */
            val contents: List<Part>
                get() = if (kind == ItemKind.Package) {
                    parts.map { it.copy(quantity = it.quantity * quantity) }
                } else {
                    listOf(Part(item, kind, quantity, tracked = tracked, asksPhoto = asksPhoto, photos = photos, noPhoto = noPhoto, queueId = queueId))
                }
        }

        /** So many with the single item [piece] of the line, from 1 (024). */
        @Serializable
        data class AddOn(
            val piece: Int,
            val item: Ref,
            val kind: ItemKind,
            val quantity: Long,
            val priceMinor: Long,
            val tracked: Boolean = false,
            val asksPhoto: Asks = Asks.No,
            val asksName: Asks = Asks.No,
            /** Why it has no photo, when only the add-on needs one. */
            val noPhoto: NoPhoto? = null,
            val queueId: String? = null,
        ) {
            val totalMinor: Long get() = quantity * priceMinor
        }

        /** What is in one package; [priceMinor] is what one costs alone. */
        @Serializable
        data class Part(
            val item: Ref,
            val kind: ItemKind,
            val quantity: Long,
            val choice: String? = null,
            val priceMinor: Long? = null,
            val tracked: Boolean = false,
            val asksPhoto: Asks = Asks.No,
            val asksName: Asks = Asks.No,
            val photos: List<SoldPhoto> = emptyList(),
            val noPhoto: NoPhoto? = null,
            val queueId: String? = null,
        )

        val totalMinor: Long get() = lines.sumOf { it.totalMinor }
    }

    /** Add-ons for an order that was sold before: a sale of its own, whose first one stays as it is (024). */
    @Serializable
    @SerialName("added_to_order")
    data class AddedToOrder(val shift: Which, val paid: Paid, val order: Which, val number: Long, val addOns: List<ToLine>) : Entry {
        /** For a single item of [line] of the first sale, whose name is [with]. */
        @Serializable
        data class ToLine(val line: Int, val with: String, val addOn: SaleMade.AddOn)

        val totalMinor: Long get() = addOns.sumOf { it.addOn.totalMinor }
    }

    @Serializable
    @SerialName("void_asked")
    data class VoidAsked(val sale: Which, val reason: String, val order: Which? = null) : Entry

    /** Steps marked together; [after] is the last entry of the order that the server gave when they were. */
    @Serializable
    @SerialName("order_marked")
    data class OrderMarked(val order: Which, val after: String?, val steps: List<Mark>) : Entry {
        @Serializable
        data class Mark(
            val step: QueueStep,
            val run: Run? = null,
            val machine: Ref? = null,
            val reason: String? = null,
            val others: Others? = null,
            val running: Running? = null,
            val queueId: String? = null,
            val fromStepId: String? = null,
            val toStepId: String? = null,
            /** Only for this tablet: the server knows the name. */
            val stepName: String? = null,
            /** Without them it is of the whole order, or of all of the queue, as before 028. */
            val things: List<Thing>? = null,
        )
    }

    @Serializable
    @SerialName("order_named")
    data class OrderNamed(val order: Which, val name: String) : Entry

    /** Takes back everything recorded with the step [undoes], or only what it did to [things]. */
    @Serializable
    @SerialName("step_undone")
    data class StepUndone(val order: Which, val after: String?, val undoes: Which, val reason: String? = null, val things: List<Thing>? = null) : Entry

    /** One photo of a single item of the order: added, removed, or replaced when it says both. [removes] is a fingerprint. */
    @Serializable
    @SerialName("photo_changed")
    data class PhotoChanged(val order: Which, val place: SoldPlace, val removes: String? = null, val adds: AddedPhoto? = null) : Entry {
        @Serializable
        data class AddedPhoto(val sha256: String, @SerialName("before_ms") val beforeMs: Long)
    }

    /** The money that an order still owed, all of it: for its [sales], or for its first one when they are empty. */
    @Serializable
    @SerialName("order_paid")
    data class OrderPaid(
        val order: Which,
        val number: Long,
        val shift: Which,
        val paid: Paid,
        val amountMinor: Long,
        val sales: List<Which> = emptyList(),
    ) : Entry

    @Serializable
    @SerialName("undo_asked")
    data class UndoAsked(val payment: Which, val reason: String) : Entry

    @Serializable
    @SerialName("stock_moved")
    data class StockMoved(val move: StockEntryType, val lines: List<StockEntryLine>) : Entry
}

val Entry.kind: RecordKind
    get() = when (this) {
        is Entry.ShiftOpened -> RecordKind.ShiftOpen
        is Entry.ShiftClosed -> RecordKind.ShiftClose
        is Entry.SaleMade, is Entry.AddedToOrder -> RecordKind.Sale
        is Entry.VoidAsked -> RecordKind.VoidRequest
        is Entry.StockMoved -> RecordKind.Stock
        is Entry.OrderMarked, is Entry.OrderNamed, is Entry.StepUndone -> RecordKind.Queue
        is Entry.OrderPaid -> RecordKind.Payment
        is Entry.UndoAsked -> RecordKind.PaymentUndo
        is Entry.PhotoChanged -> RecordKind.Photos
    }

/** The record's `data` as 013's contracts/device-records.md and 014's contracts/attendant-api.md have it. */
fun Entry.data(): JsonObject = buildJsonObject {
    fun <T> set(name: String, shape: KSerializer<T>, value: T) = put(name, ApiJson.encodeToJsonElement(shape, value))
    fun pay(paid: Paid) {
        set("payment", Payment.serializer(), paid.payment)
        if (paid !is Paid.By) return
        put("version_id", paid.versionId)
        paid.reference?.let { set("reference", PaymentReference.serializer(), it) }
        paid.photo?.let { set("photo", PhotoNote.serializer(), it) }
    }
    when (val entry = this@data) {
        is Entry.ShiftOpened -> put("opening_float_minor", entry.floatMinor)
        is Entry.ShiftClosed -> {
            set("shift", Which.serializer(), entry.shift)
            put("counted_minor", entry.countedMinor)
        }
        is Entry.SaleMade -> {
            set("shift", Which.serializer(), entry.shift)
            put("lines", ApiJson.encodeToJsonElement(entry.lines.map { it.request() }))
            pay(entry.paid)
            entry.number?.let { put("order_number", it) }
        }
        is Entry.AddedToOrder -> {
            set("shift", Which.serializer(), entry.shift)
            set("order", Which.serializer(), entry.order)
            put("add_ons", ApiJson.encodeToJsonElement(entry.addOns.map { it.request() }))
            pay(entry.paid)
        }
        is Entry.VoidAsked -> {
            set("sale", Which.serializer(), entry.sale)
            put("reason", entry.reason)
        }
        is Entry.StockMoved -> {
            set("type", StockEntryType.serializer(), entry.move)
            put("lines", ApiJson.encodeToJsonElement(entry.lines))
        }
        is Entry.OrderMarked -> {
            set("order", Which.serializer(), entry.order)
            put("after", entry.after)
            putJsonArray("steps") {
                entry.steps.forEach { mark ->
                    addJsonObject {
                        put("step", ApiJson.encodeToJsonElement(mark.step))
                        mark.queueId?.let { put("queue_id", it) }
                        mark.fromStepId?.let { put("from_step_id", it) }
                        mark.toStepId?.let { put("to_step_id", it) }
                        mark.things?.let { put("things", ApiJson.encodeToJsonElement(it)) }
                        mark.run?.let { put("run", ApiJson.encodeToJsonElement(it)) }
                        mark.machine?.let { put("machine_id", it.id) }
                        mark.reason?.let { put("reason", it) }
                        mark.others?.let { put("others", ApiJson.encodeToJsonElement(it)) }
                        mark.running?.let { put("running", ApiJson.encodeToJsonElement(it)) }
                    }
                }
            }
        }
        is Entry.OrderNamed -> {
            set("order", Which.serializer(), entry.order)
            putJsonArray("steps") { addJsonObject { put("step", ApiJson.encodeToJsonElement(QueueStep.Named)) } }
        }
        is Entry.StepUndone -> {
            set("order", Which.serializer(), entry.order)
            put("after", entry.after)
            putJsonArray("steps") {
                addJsonObject {
                    put("step", ApiJson.encodeToJsonElement(QueueStep.Undo))
                    put("undoes", ApiJson.encodeToJsonElement(entry.undoes))
                    entry.things?.let { put("things", ApiJson.encodeToJsonElement(it)) }
                    entry.reason?.let { put("reason", it) }
                }
            }
        }
        is Entry.OrderPaid -> {
            set("order", Which.serializer(), entry.order)
            set("shift", Which.serializer(), entry.shift)
            pay(entry.paid)
            put("amount_minor", entry.amountMinor)
            if (entry.sales.isNotEmpty()) put("sales", ApiJson.encodeToJsonElement(entry.sales))
        }
        is Entry.UndoAsked -> {
            set("payment", Which.serializer(), entry.payment)
            put("reason", entry.reason)
        }
        is Entry.PhotoChanged -> {
            set("order", Which.serializer(), entry.order)
            put("line", entry.place.line)
            entry.place.part?.let { put("part", it) }
            put("piece", entry.place.piece)
            entry.removes?.let { put("removes", it) }
            entry.adds?.let { set("adds", Entry.PhotoChanged.AddedPhoto.serializer(), it) }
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

private fun Entry.SaleMade.Line.request() =
    SaleLineRequest(item.id, quantity, priceMinor, parts.map { it.request() }, asksPhoto, asksName, tracked, photos, noPhoto, addOns.map { it.request() }, queueId)

private fun Entry.SaleMade.AddOn.request() = SaleAddOnRequest(piece, item.id, quantity, priceMinor, asksPhoto, asksName, tracked, noPhoto, queueId)

private fun Entry.AddedToOrder.ToLine.request() = addOn.run { ExtraAddOnRequest(line, piece, item.id, quantity, priceMinor, asksPhoto, asksName, tracked, queueId) }

private fun Entry.SaleMade.Part.request() = SalePartRequest(item.id, quantity, asksPhoto, asksName, tracked, photos, noPhoto, queueId)
