package app.wattlark.attendant.api

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

// Shapes of 014's contracts/attendant-api.md.

/** One wash or dry that was sold; [no] counts from 1 within its kind. */
@Serializable
data class Run(val kind: MachineKind, val no: Int)

/**
 * One thing of an order that goes on, and is given back, by itself: a wash or a dry, or one single item by its place in
 * the sale (028). [saleId] only when a later sale brought it.
 */
@Serializable
data class Thing(
    val run: MachineKind? = null,
    val no: Int? = null,
    val line: Int? = null,
    val part: Int? = null,
    val piece: Int? = null,
    @SerialName("sale_id") val saleId: String? = null,
) {
    constructor(run: Run) : this(run.kind, run.no)

    val isRun: Boolean get() = run != null
}

/** A queue of the shop, also one that was removed (028). [hasServices] while something on the price list goes to it. */
@Serializable
data class ShopQueue(
    val id: String,
    val name: String,
    val place: Int = 0,
    /** The one that the shop started with, which marks of before mean. */
    val original: Boolean = false,
    @SerialName("has_services") val hasServices: Boolean = false,
    @SerialName("removed_ms") val removedMs: Long? = null,
    /** Without Ready and Released, which every queue has. */
    val steps: List<StepOfQueue> = emptyList(),
)

/** One that was removed stands for the step [beforeId]. */
@Serializable
data class StepOfQueue(
    val id: String,
    val name: String,
    val place: Int = 0,
    @SerialName("created_ms") val createdMs: Long = 0,
    @SerialName("removed_ms") val removedMs: Long? = null,
    @SerialName("before_id") val beforeId: String? = null,
)

/** What was sold, under its name of then, or what came in a package of that sale. */
@Serializable
data class SoldItem(
    val kind: ItemKind,
    val name: String,
    val quantity: Long,
    @SerialName("package") val inPackage: String? = null,
    /** For its picture; null when it was kept before orders had it. */
    @SerialName("item_id") val itemId: String? = null,
    @SerialName("package_line") val packageLine: PackageLine? = null,
    /** A service that is followed in the queue (021). */
    val tracked: Boolean = false,
    val photos: List<ItemPhoto> = emptyList(),
    /** Why a required one is missing. */
    @SerialName("no_photo") val noPhoto: NoPhoto? = null,
    /** Its place in the sale, from 1; [part] only in a package. Null when it was kept before orders had it. */
    val line: Int? = null,
    val part: Int? = null,
    @SerialName("asks_photo") val asksPhoto: Asks = Asks.No,
    /** The owner has not decided yet about a change of one of its photos. */
    @SerialName("change_waiting") val changeWaiting: Boolean = false,
    /** Those of a package are with its first part, and their pieces count its packages. */
    @SerialName("add_ons") val addOns: List<SoldAddOn> = emptyList(),
    val variant: SoldVariant? = null,
    /** The queue of a [tracked] one; null for the one that the shop started with. */
    @SerialName("queue_id") val queueId: String? = null,
) {
    /** What was taken with it and not with its package. */
    val ownAddOns: List<SoldAddOn> get() = if (inPackage == null) addOns else emptyList()

    /** Whether the queue follows it as a service, for itself or for what was taken with it. */
    val isFollowed: Boolean get() = tracked || ownAddOns.any { it.tracked }

    /** Whether it gives the order a service to do, also through the package that it was in. */
    val hasService: Boolean get() = tracked || addOns.any { it.tracked }

    /** The same as it was sold, without what was added later. */
    val hadService: Boolean get() = tracked || addOns.any { it.tracked && it.saleId == null }
}

/** What was sold on top of the single item [piece]; [saleId] only when an extra sale added it (024). */
@Serializable
data class SoldAddOn(
    val piece: Int,
    @SerialName("item_id") val itemId: String,
    @SerialName("item_name") val itemName: String,
    @SerialName("item_kind") val itemKind: ItemKind,
    val quantity: Long,
    @SerialName("sale_id") val saleId: String? = null,
    val tracked: Boolean = false,
    @SerialName("asks_photo") val asksPhoto: Asks = Asks.No,
    /** Why there is no photo, when this requires one and the item itself does not. */
    @SerialName("no_photo") val noPhoto: NoPhoto? = null,
    @SerialName("queue_id") val queueId: String? = null,
)

/** The line of the sale that a package was; [lineNo] tells two lines of one package apart. */
@Serializable
data class PackageLine(
    @SerialName("line_no") val lineNo: Int,
    @SerialName("item_id") val itemId: String,
    val quantity: Long,
    /** Of the package itself, which its add-ons asked for; only with its first part. */
    val photos: List<ItemPhoto> = emptyList(),
)

/** A photo of the single item [piece], from 1; without an [id] while only this tablet knows of its sale. */
@Serializable
data class ItemPhoto(val id: String? = null, val sha256: String, val state: PhotoState, val piece: Int = 1)

@Serializable
enum class QueueStep {
    @SerialName("put_in") PutIn,
    @SerialName("move") Move,
    @SerialName("take_out") TakeOut,
    @SerialName("still_in") StillIn,
    @SerialName("not_done") NotDone,
    @SerialName("packed") Packed,
    @SerialName("started") Started,
    @SerialName("finished") Finished,
    @SerialName("released") Released,
    @SerialName("named") Named,
    @SerialName("undo") Undo,
}

/** What was said about a machine that ran: the clothes were in it already, or it had stopped (017). */
@Serializable
enum class Running {
    @SerialName("in_it") InIt,
    @SerialName("stopped") Stopped,
}

/**
 * One step of an order. Those recorded together have one [key]. Without [things] it is of the whole order, or of all that
 * was at that step of its queue (028).
 */
@Serializable
data class OrderEntry(
    val id: String,
    val key: String,
    val step: QueueStep,
    val run: Run? = null,
    val machine: Ref? = null,
    /** The id of the entry that an undo takes back. */
    val undoes: String? = null,
    @SerialName("ts_ms") val tsMs: Long,
    val reason: String? = null,
    val by: String? = null,
    @SerialName("queue_id") val queueId: String? = null,
    @SerialName("from_step_id") val fromStepId: String? = null,
    @SerialName("to_step_id") val toStepId: String? = null,
    /** Of the step that it goes to, as it was called then. */
    @SerialName("step_name") val stepName: String? = null,
    val things: List<Thing>? = null,
)

@Serializable
enum class OrderVoid {
    @SerialName("requested") Requested,
    @SerialName("voided") Voided,
}

@Serializable
enum class LoadState {
    @SerialName("running") Running,
    @SerialName("finished") Finished,
}

/** The machine that [run] is in, by its [id]; without a [state] its meter does not say. [again] when it started once more. */
@Serializable
data class Load(
    val run: Run,
    val id: String,
    val state: LoadState? = null,
    @SerialName("since_ms") val sinceMs: Long,
    val again: Boolean,
    /** Until then what it does can be of the run that was going when somebody said that it had stopped. */
    @SerialName("old_run_until_ms") val oldRunUntilMs: Long? = null,
)

/** One sale of an order: the first, or one that added to it (024). While only this tablet has it, [id] is its [key]. */
@Serializable
data class OrderSale(
    val id: String,
    val key: String? = null,
    @SerialName("total_minor") val totalMinor: Long,
    val paid: Boolean,
    val voided: Boolean = false,
)

/** When something was added to an order, and whether that gives its services more to do (024). */
@Serializable
data class Addition(@SerialName("ts_ms") val tsMs: Long, val tracked: Boolean)

/** [entries] are in the order that a replay uses; [machines] is absent once the order left the queue. */
@Serializable
data class Order(
    val id: String,
    /** Null while its sale is only on this tablet. */
    @SerialName("sale_id") val saleId: String? = null,
    /** The key of the sale's record, when this tablet made it. */
    val key: String? = null,
    val number: Long,
    val name: String? = null,
    @SerialName("sold_ms") val soldMs: Long,
    /** In the order of the sale; its washes and its dries are numbered in it. */
    val items: List<SoldItem>,
    /** For all its sales; null when they are paid. */
    @SerialName("owed_minor") val owedMinor: Long? = null,
    /** The first one first; empty from a server that knows of only one. */
    val sales: List<OrderSale> = emptyList(),
    val additions: List<Addition> = emptyList(),
    val void: OrderVoid? = null,
    val entries: List<OrderEntry> = emptyList(),
    val machines: List<Load>? = null,
)

/** Every order in the queue; [revision] rises with every change to them. */
@Serializable
data class Queue(val revision: Long, val orders: List<Order>, val queues: List<ShopQueue> = emptyList())

/** The orders released in the last 30 days. */
@Serializable
data class ReleasedOrders(@SerialName("released_revision") val releasedRevision: Long, val orders: List<Order>)

/** This tablet's unused order numbers, in the order to use them. */
@Serializable
data class OrderNumberList(val numbers: List<Long>)

@Serializable
data class OrderRef(val id: String, val number: Long)

/** An order sold in a shift that nobody has paid. */
@Serializable
data class UnpaidOrder(
    val order: OrderRef,
    @SerialName("total_minor") val totalMinor: Long,
    /** Only when the shift's own sales do not have it. */
    val sale: Sale? = null,
)

@Serializable
enum class UndoState {
    @SerialName("requested") Requested,
    @SerialName("undone") Undone,
    @SerialName("rejected") Rejected,
}

/** Money taken for an order after it was sold. */
@Serializable
data class LaterPayment(
    val id: String,
    val key: String,
    val order: OrderRef,
    @SerialName("ts_ms") val tsMs: Long,
    @SerialName("amount_minor") val amountMinor: Long,
    /** Null for cash. */
    val method: Ref? = null,
    val reference: String? = null,
    val photo: PhotoState = PhotoState.None,
    /** What became of the last request to take it back. */
    val undo: UndoState? = null,
    /** What was sold, for an order of an earlier shift. */
    val sale: Sale? = null,
) {
    /** One request at a time, and again after one was rejected. */
    val canBeTakenBack: Boolean get() = undo == null || undo == UndoState.Rejected
}

@Serializable
enum class PaidWhen {
    @SerialName("at_once") AtOnce,
    @SerialName("later") Later,
    @SerialName("not_paid") NotPaid,
}
