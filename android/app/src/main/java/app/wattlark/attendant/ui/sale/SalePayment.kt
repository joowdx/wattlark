package app.wattlark.attendant.ui.sale

import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.api.PaymentReference
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.ReferenceSource
import app.wattlark.attendant.pay.ReferenceNumber
import app.wattlark.attendant.pay.ShownCode
import app.wattlark.attendant.pay.shownFor
import app.wattlark.attendant.photos.ReceiptPhoto
import app.wattlark.attendant.records.Paid

/** How the sale on screen is paid: in cash until one of the shop's methods is chosen (015). */
data class SalePayment(
    private val offered: List<PaymentMethod>? = null,
    /** The chosen method as it was then: the customer pays what is on screen (015 FR-024). Null for cash and for later. */
    val method: PaymentMethod? = null,
    val reference: String = "",
    val receipt: TakenReceipt? = null,
    /** The customer's app refused the code with the amount in it. */
    private val customerTypes: Boolean = false,
    /** When the clothes are fetched, or any time before (014 AS8-1). */
    val isLater: Boolean = false,
) {
    /** False until the tablet has received once what the shop takes. */
    val isKnown: Boolean get() = offered != null

    val methods: List<PaymentMethod> get() = offered.orEmpty()

    val isCash: Boolean get() = method == null && !isLater

    /** False when the shop takes only cash. */
    val hasChoice: Boolean get() = methods.isNotEmpty() || !isCash

    val isComplete: Boolean get() = method?.asksReference != true || number != null

    /** The reference as typed, once it has the form of one. */
    val number: String? get() = ReferenceNumber.of(reference)

    /** What the customer scans to pay [totalMinor]; null when the method has no code. */
    fun code(totalMinor: Long): ShownCode? = method?.code?.shownFor(totalMinor, customerTypes)

    /** Null while the payment is not complete. */
    val paid: Paid?
        get() = when {
            isLater -> Paid.Later
            !isComplete -> null
            else -> method?.let { by(it) } ?: Paid.Cash
        }

    /** What the shop takes now; a method that was chosen before stays as it was. */
    fun offering(methods: List<PaymentMethod>) = copy(offered = methods)

    /** Leaves the method that was on screen, with its photo and what its code went through. */
    fun cash() = withoutReceipt().copy(method = null, customerTypes = false, isLater = false)

    fun later() = cash().copy(isLater = true)

    /** Nothing changes when the method was turned off a moment ago. */
    fun by(methodId: String) = methods.find { it.id == methodId }?.let { copy(method = it, customerTypes = false, isLater = false) } ?: this

    /** From now on the customer types the amount (015 AS2-5). */
    fun codeRefused() = copy(customerTypes = true)

    /** The number found is filled in; of several the attendant picks one (015 AS8-1, AS8-2). */
    fun with(receipt: TakenReceipt) = copy(receipt = receipt, reference = receipt.picked.orEmpty())

    fun picking(number: String) = receipt?.let { with(it.copy(picked = number)) } ?: this

    /** Nothing changes when [photo] is no longer the one on screen. */
    fun knowing(photo: ReceiptPhoto, background: ReceiptBackground) =
        if (receipt?.photo === photo) copy(receipt = receipt.copy(background = background)) else this

    /** The number of the photo agrees with the customer's screen, and may be used (015 FR-031). */
    fun compared() = copy(receipt = receipt?.copy(isCompared = true))

    /** A number beside a photo goes with it: alone it would pass for a typed one. */
    fun withoutReceipt() = if (receipt == null) this else copy(receipt = null, reference = "")

    fun forNextSale() = SalePayment(offered)

    private fun by(method: PaymentMethod): Paid.By {
        val paid = Paid.By(Ref(method.id, method.name), method.versionId)
        if (!method.asksReference) return paid
        val number = checkNotNull(number) { "The payment is complete" }
        return paid.copy(
            reference = receipt?.referenceOf(number) ?: PaymentReference(number, ReferenceSource.Typed),
            photo = receipt?.note,
        )
    }
}
