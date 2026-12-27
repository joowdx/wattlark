package app.wattlark.attendant.api

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonObject

// Shapes of 013's contracts/device-records.md: what the tablet itself sends, with its own token.

@Serializable
enum class RecordKind {
    @SerialName("shift_open") ShiftOpen,
    @SerialName("shift_close") ShiftClose,
    @SerialName("sale") Sale,
    @SerialName("void_request") VoidRequest,
    @SerialName("stock") Stock,
    @SerialName("queue") Queue,
    @SerialName("payment") Payment,
    @SerialName("payment_undo") PaymentUndo,
    @SerialName("photos") Photos,
}

@Serializable
data class RecordRequest(
    val seq: Long,
    val key: String,
    val kind: RecordKind,
    @SerialName("sign_in_id") val signInId: String,
    val attendant: String,
    @SerialName("made_ms") val madeMs: Long,
    @SerialName("time_certain") val timeCertain: Boolean,
    val data: JsonObject,
    /** The name on an order's bag, beside [data] because the server keeps it apart from the record. */
    val name: String? = null,
)

/** [attended] asks for one record while the attendant looks on; the server may then refuse it. */
@Serializable
data class RecordsRequest(val attended: Boolean, val records: List<RecordRequest>)

@Serializable
enum class RecordOutcome {
    @SerialName("stored") Stored,
    @SerialName("held") Held,
    @SerialName("refused") Refused,
}

/** [body] is 010's answer for the kind, the reason it is held, or 010's error. */
@Serializable
data class RecordResult(val seq: Long, val key: String, val result: RecordOutcome, val body: JsonObject)

@Serializable
data class RecordsAnswer(val results: List<RecordResult>, val through: Long)

@Serializable
data class ContactRequest(
    val waiting: Int,
    @SerialName("on_screen") val onScreen: Boolean,
    @SerialName("sign_in_id") val signInId: String?,
)

/** How this tablet stands on the server; [signIn] and [session] are `live`, `none` or an [ErrorCode]. */
@Serializable
data class Standing(
    val through: Long,
    val revoked: Boolean,
    @SerialName("sign_in") val signIn: String,
    val session: String,
    val recording: Boolean,
    /** That of the shop's [PaymentMethods] now. */
    @SerialName("methods_revision") val methodsRevision: Long,
    /** That of the shop's [Queue] now. */
    @SerialName("queue_revision") val queueRevision: Long = 0,
    /** That of the shop's [ReleasedOrders] now. */
    @SerialName("released_revision") val releasedRevision: Long = 0,
    /** That of the shop's queues and its order of kinds now; null from a server without it (028). */
    @SerialName("setup_revision") val setupRevision: Long? = null,
)
