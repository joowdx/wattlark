package app.wattlark.attendant.api

import app.wattlark.attendant.records.Pack
import kotlinx.serialization.ExperimentalSerializationApi
import kotlinx.serialization.KSerializer
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.descriptors.PrimitiveKind
import kotlinx.serialization.descriptors.PrimitiveSerialDescriptor
import kotlinx.serialization.descriptors.nullable
import kotlinx.serialization.encoding.Decoder
import kotlinx.serialization.encoding.Encoder
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.JsonTransformingSerializer
import kotlinx.serialization.json.buildJsonObject

// Shapes of contracts/attendant-api.md. Money is minor units, times are server epoch ms.

@Serializable
data class Ref(val id: String, val name: String)

@Serializable
data class ErrorBody(
    val message: String? = null,
    val code: String? = null,
    val errors: Map<String, List<String>> = emptyMap(),
)

@Serializable
data class EnrolmentRequest(val code: String, @SerialName("app_version") val appVersion: Int)

@Serializable
data class Enrolment(
    @SerialName("phone_id") val phoneId: String,
    @SerialName("phone_token") val phoneToken: String,
    @SerialName("phone_name") val phoneName: String,
    val shop: Ref,
    @SerialName("idle_limit_ms") val idleLimitMs: Long = 900_000,
)

@Serializable
data class SignInRequest(val username: String, val password: String)

/** Asks for a session under a sign-in that the tablet opened by itself. */
@Serializable
data class ResumeRequest(
    @SerialName("sign_in_id") val signInId: String,
    @SerialName("sign_in_key") val signInKey: String,
)

@Serializable
data class SignIn(
    @SerialName("session_token") val sessionToken: String,
    val user: Ref,
    @SerialName("idle_limit_ms") val idleLimitMs: Long,
    @SerialName("sign_in_id") val signInId: String,
    @SerialName("sign_in_key") val signInKey: String,
)

@Serializable
data class Shop(
    val id: String,
    val name: String,
    val currency: String,
    @SerialName("time_zone") val timeZone: String,
)

@Serializable
data class Me(
    val user: Ref,
    val phone: Ref,
    val shop: Shop,
    @SerialName("open_shift") val openShift: Shift? = null,
    @SerialName("idle_limit_ms") val idleLimitMs: Long = 900_000,
)

@Serializable
enum class ItemKind {
    @SerialName("washer") Washer,
    @SerialName("dryer") Dryer,
    @SerialName("product") Product,
    @SerialName("service") Service,
    @SerialName("package") Package,
}

@Serializable
enum class MachineKind {
    @SerialName("washer") Washer,
    @SerialName("dryer") Dryer,
}

/** What it is done in; null for what needs no machine. */
val ItemKind.machine: MachineKind?
    get() = when (this) {
        ItemKind.Washer -> MachineKind.Washer
        ItemKind.Dryer -> MachineKind.Dryer
        ItemKind.Product, ItemKind.Service, ItemKind.Package -> null
    }

/** Whether the attendant is asked for something when an item is sold; the strictest is last (021). */
@Serializable
enum class Asks {
    @SerialName("no") No,
    @SerialName("optional") Optional,
    @SerialName("required") Required,
}

/** Why something was sold without the photo that it needs. The owner's Counter can skip it. */
@Serializable
enum class NoPhoto {
    @SerialName("camera") Camera,
    @SerialName("space") Space,
    @SerialName("skipped") Skipped,
}

/** Where a product or service is offered: on Sell, only on top of others, only in the choices of packages (024), or nowhere, as a supply of the shop (027). */
@Serializable
enum class Sold {
    @SerialName("alone") Alone,
    @SerialName("add_on") AddOn,
    @SerialName("choice") Choice,
    @SerialName("not_sold") NotSold,
}

/** So much of a product goes into one of an item. */
@Serializable
data class ItemUse(@SerialName("item_id") val itemId: String, val amount: Long)

/** The [part] of a package, or a pick in it, does not use this product there. */
@Serializable
data class LeftOut(val part: String, @SerialName("item_id") val itemId: String)

/** The server has no price for what is not sold. */
private object PriceShape : KSerializer<Long> {
    override val descriptor = PrimitiveSerialDescriptor("app.wattlark.attendant.Price", PrimitiveKind.LONG).nullable

    @OptIn(ExperimentalSerializationApi::class)
    override fun deserialize(decoder: Decoder): Long = if (decoder.decodeNotNullMark()) decoder.decodeLong() else decoder.decodeNull().let { 0L }

    override fun serialize(encoder: Encoder, value: Long) = encoder.encodeLong(value)
}

@Serializable
data class CatalogueItem(
    val id: String,
    val name: String,
    val kind: ItemKind,
    /** 0 for what is [Sold.NotSold], which is shown with no price anywhere. */
    @SerialName("price_minor") @Serializable(PriceShape::class) val priceMinor: Long,
    val unit: String? = null,
    @SerialName("on_hand") val onHand: Long? = null,
    val low: Boolean? = null,
    @SerialName("below_zero") val belowZero: Boolean? = null,
    /** The picture that the owner chose for a service or product; null for a machine's service. */
    val icon: String? = null,
    val colour: Int? = null,
    /** Of a package only. */
    val parts: List<PackagePart> = emptyList(),
    @SerialName("low_stock") val lowStock: Long? = null,
    @SerialName("asks_photo") val asksPhoto: Asks = Asks.No,
    @SerialName("asks_name") val asksName: Asks = Asks.No,
    /** A service that is followed in the queue. */
    val tracked: Boolean = false,
    val sold: Sold = Sold.Alone,
    /** As an add-on, at most one for each single item. */
    @SerialName("one_only") val oneOnly: Boolean = false,
    /** What can be taken with it, in the owner's order. */
    @SerialName("add_ons") val addOns: List<@Serializable(OfferedAddOnShape::class) OfferedAddOn> = emptyList(),
    /** Of a variant only: the id of its [Family], and of one value of each option, in their order (025). */
    val family: String? = null,
    val values: List<String> = emptyList(),
    /** What one of it takes from the shelf beside itself. */
    val uses: List<ItemUse> = emptyList(),
    /** Of a package only. */
    @SerialName("left_out") val leftOut: List<LeftOut> = emptyList(),
    /** Of a [tracked] one; null for the queue that the shop started with. */
    @SerialName("queue_id") val queueId: String? = null,
)

/** [notFor] are the values of this variant that it is not offered for; with none it can be taken. */
@Serializable
data class OfferedAddOn(val id: String, @SerialName("not_for") val notFor: List<String> = emptyList())

/** An answer that was kept by the app of 024 has only the ids. */
private object OfferedAddOnShape : JsonTransformingSerializer<OfferedAddOn>(OfferedAddOn.serializer()) {
    override fun transformDeserialize(element: JsonElement): JsonElement =
        if (element is JsonPrimitive) buildJsonObject { put("id", element) } else element
}

/** An item that comes in variants, each of them a [CatalogueItem] of its own. */
@Serializable
data class Family(val id: String, val name: String, val options: List<FamilyOption>)

/** "Size", with only those of its [values] that a variant on sale has. */
@Serializable
data class FamilyOption(val id: String, val name: String, val values: List<Ref>)

/** Which variant was sold, in the words of then. */
@Serializable
data class SoldVariant(val name: String, val values: List<VariantValue>)

@Serializable
data class VariantValue(val option: String, val value: String)

/** Of the [items] one is in the package; with a [name] the attendant may pick another than the [usual]. */
@Serializable
data class PackagePart(val quantity: Long, val name: String? = null, val items: List<String>, val usual: String)

@Serializable
data class Machine(val id: String, val name: String, val kind: MachineKind)

/** What stands behind the shop's icon. */
@Serializable
enum class IconBackground {
    @SerialName("white") White,
    @SerialName("black") Black,
    @SerialName("transparent") Transparent,
}

/** The icon that the shop has now; the picture of [version] is a call of its own. */
@Serializable
data class ShopIcon(val version: String, val background: IconBackground)

@Serializable
data class Catalogue(
    val items: List<CatalogueItem>,
    val machines: List<Machine>,
    /** Null without an icon, and from a server that knows of none. */
    @SerialName("shop_icon") val shopIcon: ShopIcon? = null,
    val families: List<Family> = emptyList(),
    val queues: List<ShopQueue> = emptyList(),
    /** In the owner's order. */
    val kinds: List<ItemKind> = USUAL_KINDS,
)

/** Of a shop that set no other order. */
val USUAL_KINDS = listOf(ItemKind.Washer, ItemKind.Dryer, ItemKind.Package, ItemKind.Service, ItemKind.Product)

@Serializable
data class MachineRunning(val id: String, val running: Boolean)

@Serializable
data class MachineStatesAnswer(val machines: List<MachineRunning>)

@Serializable
data class OpenShiftRequest(@SerialName("float_minor") val floatMinor: Long)

@Serializable
data class Shift(
    val id: String,
    /** The key of the record that opened it, when a tablet did. */
    val key: String? = null,
    @SerialName("opened_ms") val openedMs: Long,
    @SerialName("opened_by") val openedBy: Ref,
    @SerialName("float_minor") val floatMinor: Long,
    @SerialName("closed_ms") val closedMs: Long? = null,
    @SerialName("counted_minor") val countedMinor: Long? = null,
    @SerialName("expected_minor") val expectedMinor: Long? = null,
    /** What each method used had taken at the closing. */
    val methods: List<MethodTotal> = emptyList(),
    val sales: List<Sale> = emptyList(),
    /** Its orders that nobody paid: now, or once closed, when it closed. */
    @SerialName("not_paid") val notPaid: List<UnpaidOrder> = emptyList(),
    /** Money it took for sales of other shifts. */
    val earlier: List<LaterPayment> = emptyList(),
)

@Serializable
data class CloseShiftRequest(@SerialName("counted_minor") val countedMinor: Long)

@Serializable
data class ShiftSummary(
    @SerialName("expected_minor") val expectedMinor: Long,
    @SerialName("difference_minor") val differenceMinor: Long,
    val methods: List<MethodTotal> = emptyList(),
    @SerialName("pending_voids") val pendingVoids: List<String> = emptyList(),
    @SerialName("not_paid") val notPaid: List<UnpaidOrder> = emptyList(),
    val earlier: List<LaterPayment> = emptyList(),
)

@Serializable
data class ShiftClosing(val shift: Shift, val summary: ShiftSummary)

/** A photo of the single item [piece], from 1, which goes to the server after the sale: its hash, and how long before the sale it was taken. */
@Serializable
data class SoldPhoto(val piece: Int, val sha256: String, @SerialName("before_ms") val beforeMs: Long)

@Serializable
data class SaleLineRequest(
    @SerialName("item_id") val itemId: String,
    val quantity: Long,
    @SerialName("shown_minor") val shownMinor: Long,
    val parts: List<SalePartRequest> = emptyList(),
    @SerialName("asks_photo") val asksPhoto: Asks = Asks.No,
    @SerialName("asks_name") val asksName: Asks = Asks.No,
    val tracked: Boolean = false,
    val photos: List<SoldPhoto> = emptyList(),
    @SerialName("no_photo") val noPhoto: NoPhoto? = null,
    @SerialName("add_ons") val addOns: List<SaleAddOnRequest> = emptyList(),
    @SerialName("queue_id") val queueId: String? = null,
)

/** So many of an add-on with the single item [piece] of its line, from 1 (024). */
@Serializable
data class SaleAddOnRequest(
    val piece: Int,
    @SerialName("item_id") val itemId: String,
    val quantity: Long,
    @SerialName("shown_minor") val shownMinor: Long,
    @SerialName("asks_photo") val asksPhoto: Asks = Asks.No,
    @SerialName("asks_name") val asksName: Asks = Asks.No,
    val tracked: Boolean = false,
    @SerialName("no_photo") val noPhoto: NoPhoto? = null,
    @SerialName("queue_id") val queueId: String? = null,
)

/** One that is added to the single item [piece] of [line] of an order's first sale. */
@Serializable
data class ExtraAddOnRequest(
    val line: Int,
    val piece: Int,
    @SerialName("item_id") val itemId: String,
    val quantity: Long,
    @SerialName("shown_minor") val shownMinor: Long,
    @SerialName("asks_photo") val asksPhoto: Asks = Asks.No,
    @SerialName("asks_name") val asksName: Asks = Asks.No,
    val tracked: Boolean = false,
    @SerialName("queue_id") val queueId: String? = null,
)

/** What is in one package, in the order of its parts. */
@Serializable
data class SalePartRequest(
    @SerialName("item_id") val itemId: String,
    val quantity: Long,
    @SerialName("asks_photo") val asksPhoto: Asks = Asks.No,
    @SerialName("asks_name") val asksName: Asks = Asks.No,
    val tracked: Boolean = false,
    val photos: List<SoldPhoto> = emptyList(),
    @SerialName("no_photo") val noPhoto: NoPhoto? = null,
    @SerialName("queue_id") val queueId: String? = null,
)

@Serializable
data class SaleRequest(
    @SerialName("submit_key") val submitKey: String,
    val payment: Payment,
    @SerialName("version_id") val versionId: String? = null,
    val reference: PaymentReference? = null,
    val lines: List<SaleLineRequest>,
)

@Serializable
enum class SaleState {
    @SerialName("recorded") Recorded,
    @SerialName("void_pending") VoidPending,
    @SerialName("voided") Voided,
    @SerialName("void_rejected") VoidRejected,
}

@Serializable
data class SaleLine(
    @SerialName("item_id") val itemId: String,
    @SerialName("item_name") val itemName: String,
    @SerialName("item_kind") val itemKind: ItemKind,
    val quantity: Long,
    @SerialName("unit_price_minor") val unitPriceMinor: Long,
    /** Without its add-ons. */
    @SerialName("line_total_minor") val lineTotalMinor: Long,
    /** Of a package only: what is in one. */
    val parts: List<SalePart> = emptyList(),
    val tracked: Boolean = false,
    val photos: List<ItemPhoto> = emptyList(),
    /** Why a required one is missing. */
    @SerialName("no_photo") val noPhoto: NoPhoto? = null,
    @SerialName("asks_photo") val asksPhoto: Asks = Asks.No,
    @SerialName("add_ons") val addOns: List<SaleAddOn> = emptyList(),
    val variant: SoldVariant? = null,
)

/** As it was sold with the single item [piece] of its line (024). */
@Serializable
data class SaleAddOn(
    val piece: Int,
    @SerialName("item_id") val itemId: String,
    @SerialName("item_name") val itemName: String,
    @SerialName("item_kind") val itemKind: ItemKind,
    val quantity: Long,
    @SerialName("unit_price_minor") val unitPriceMinor: Long,
    val variant: SoldVariant? = null,
) {
    val totalMinor: Long get() = quantity * unitPriceMinor
}

@Serializable
data class SalePart(
    @SerialName("item_id") val itemId: String,
    @SerialName("item_name") val itemName: String,
    @SerialName("item_kind") val itemKind: ItemKind,
    val quantity: Long,
    /** What one cost alone; null in a sale that was kept before the parts had it. */
    @SerialName("unit_price_minor") val unitPriceMinor: Long? = null,
    /** The name of the choice that it was picked in. */
    val choice: String? = null,
    val tracked: Boolean = false,
    val photos: List<ItemPhoto> = emptyList(),
    @SerialName("no_photo") val noPhoto: NoPhoto? = null,
    @SerialName("asks_photo") val asksPhoto: Asks = Asks.No,
    val variant: SoldVariant? = null,
)

@Serializable
data class Sale(
    val id: String,
    @SerialName("ts_ms") val tsMs: Long,
    val payment: Payment,
    /** Null for cash; under the name it had then. */
    val method: Ref? = null,
    val reference: String? = null,
    val photo: PhotoState = PhotoState.None,
    @SerialName("total_minor") val totalMinor: Long,
    val state: SaleState,
    /** Empty in one that [addsTo] an order. */
    val lines: List<SaleLine> = emptyList(),
    @SerialName("on_hand") val onHand: Map<String, Long> = emptyMap(),
    @SerialName("recorded_by") val recordedBy: String = "",
    @SerialName("by_owner") val byOwner: Boolean = false,
    /** The key of the record that made it. */
    val key: String? = null,
    @SerialName("arrived_ms") val arrivedMs: Long? = null,
    val late: Boolean = false,
    @SerialName("time_certain") val timeCertain: Boolean = true,
    /** Only for a sale with a wash, a dry or a tracked service. */
    val order: OrderRef? = null,
    /** On the bag, also without an order. */
    val name: String? = null,
    val paid: PaidWhen = PaidWhen.AtOnce,
    /** The payment that counts of an order paid later, when the sale's own shift took it. */
    val taken: LaterPayment? = null,
    /** On the first sale of an order: those that added to it later (024). */
    @SerialName("order_additions") val orderAdditions: List<ExtraSale> = emptyList(),
    /** On an extra sale, with its [addOns] in place of lines. */
    @SerialName("adds_to") val addsTo: AddsTo? = null,
    @SerialName("add_ons") val addOns: List<ExtraAddOn> = emptyList(),
) {
    /** The order that it made or added to. */
    val ofOrder: OrderRef? get() = order ?: addsTo?.let { OrderRef(it.id, it.number) }
}

/** A sale that added to an order later. */
@Serializable
data class ExtraSale(
    val id: String,
    @SerialName("ts_ms") val tsMs: Long,
    @SerialName("total_minor") val totalMinor: Long,
    val voided: Boolean = false,
)

/** The order [id], and the first sale of it. */
@Serializable
data class AddsTo(val id: String, val number: Long, @SerialName("sale_id") val saleId: String? = null)

/** Added to the single item [piece] of [line] of the first sale, whose name is [with]. */
@Serializable
data class ExtraAddOn(
    val line: Int,
    val with: String,
    val piece: Int,
    @SerialName("item_id") val itemId: String,
    @SerialName("item_name") val itemName: String,
    @SerialName("item_kind") val itemKind: ItemKind,
    val quantity: Long,
    @SerialName("unit_price_minor") val unitPriceMinor: Long,
) {
    val sold: SaleAddOn get() = SaleAddOn(piece, itemId, itemName, itemKind, quantity, unitPriceMinor)
}

@Serializable
data class VoidRequestBody(val reason: String)

@Serializable
data class VoidRequest(
    val id: String,
    @SerialName("sale_id") val saleId: String,
    val reason: String,
    @SerialName("ts_ms") val tsMs: Long,
)

@Serializable
enum class StockEntryType {
    @SerialName("stock_in") StockIn,
    @SerialName("write_off") WriteOff,
    @SerialName("count") Count,
}

@Serializable
data class StockEntryLine(
    @SerialName("item_id") val itemId: String,
    val quantity: Long? = null,
    val counted: Long? = null,
    val reason: String? = null,
    val note: String? = null,
)

@Serializable
data class StockEntriesRequest(
    @SerialName("submit_key") val submitKey: String,
    val type: StockEntryType,
    val entries: List<StockEntryLine>,
)

/** A ledger row; [type] is the server's word (it also writes `opening`, `sold`, `reversal`, ...). */
@Serializable
data class StockEntry(
    val id: String,
    @SerialName("item_id") val itemId: String,
    val type: String,
    val delta: Long,
    val counted: Long? = null,
    val expected: Long? = null,
    val reason: String? = null,
    val note: String? = null,
    @SerialName("ts_ms") val tsMs: Long,
)

@Serializable
data class StockEntries(
    val entries: List<StockEntry>,
    @SerialName("on_hand") val onHand: Map<String, Long>,
)

@Serializable
data class StockItem(
    val id: String,
    val name: String,
    val unit: String,
    @SerialName("on_hand") val onHand: Long,
    val low: Boolean,
    @SerialName("below_zero") val belowZero: Boolean,
    @SerialName("last_count_ms") val lastCountMs: Long? = null,
    @SerialName("low_stock") val lowStock: Long? = null,
    /** Of a variant only: its item, and the names of its values. */
    val family: Ref? = null,
    val values: List<String> = emptyList(),
    val sold: Sold = Sold.Alone,
    /** What it is delivered in. */
    val pack: Pack? = null,
)

@Serializable
data class Stock(val items: List<StockItem>)
