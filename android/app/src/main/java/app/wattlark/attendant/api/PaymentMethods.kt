package app.wattlark.attendant.api

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

// Shapes of 015's contracts/attendant-api.md.

@Serializable
enum class Payment {
    @SerialName("cash") Cash,
    @SerialName("method") Method,
    /** Nothing was taken at the sale; only for one with an order. */
    @SerialName("later") Later,
}

/** The methods that are on, by name; cash is not one of them. [revision] rises with every change to them. */
@Serializable
data class PaymentMethods(val revision: Long, val methods: List<PaymentMethod>)

/** A sale names [versionId]: the method as the customer saw it, whatever the owner changes afterwards. */
@Serializable
data class PaymentMethod(
    val id: String,
    @SerialName("version_id") val versionId: String,
    val name: String,
    @SerialName("asks_reference") val asksReference: Boolean,
    val code: PaymentCode? = null,
    /** What the customer types to pay, exactly as the owner wrote it; there is one when there is no code. */
    val number: String? = null,
)

/** The content of the method's QR code, with the name in it and the name that the owner typed; one is always there. */
@Serializable
data class PaymentCode(
    val content: String,
    val kind: CodeKind,
    @SerialName("account_name") val accountName: String? = null,
    @SerialName("full_name") val fullName: String? = null,
    @SerialName("takes_amount") val takesAmount: Boolean,
)

@Serializable
enum class CodeKind {
    @SerialName("personal") Personal,
    @SerialName("business") Business,
}

@Serializable
data class PaymentReference(
    val number: String,
    val source: ReferenceSource,
    /** What the photo said, when the number was corrected. */
    val read: String? = null,
)

/** The photo of a sale's receipt, which goes to the server after the sale: its hash, and the amount read from it. */
@Serializable
data class PhotoNote(val sha256: String, @SerialName("amount_minor") val amountMinor: Long? = null)

/** Typed by the attendant, read from the receipt's photo, or read and then corrected. */
@Serializable
enum class ReferenceSource {
    @SerialName("typed") Typed,
    @SerialName("read") Read,
    @SerialName("corrected") Corrected,
}

/** Where the photo of a sale's receipt is: with the server, or not yet, never, or no longer. */
@Serializable
enum class PhotoState {
    @SerialName("none") None,
    @SerialName("waiting") Waiting,
    @SerialName("here") Here,
    @SerialName("missing") Missing,
    @SerialName("erased") Erased,
}

/** What one method took, under the name of its newest sale. */
@Serializable
data class MethodTotal(val id: String, val name: String, @SerialName("total_minor") val totalMinor: Long)
