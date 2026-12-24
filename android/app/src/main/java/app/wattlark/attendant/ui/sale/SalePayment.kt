package app.wattlark.attendant.ui.sale

import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.api.PaymentReference
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.ReferenceSource
import app.wattlark.attendant.pay.ReferenceNumber
import app.wattlark.attendant.pay.ShownCode
import app.wattlark.attendant.pay.shownFor
import app.wattlark.attendant.records.Paid

/** How the sale on screen is paid: in cash until one of the shop's methods is chosen (015). */
data class SalePayment(
    private val offered: List<PaymentMethod>? = null,
    private val methodId: String? = null,
    val reference: String = "",
    val receipt: TakenReceipt? = null,
    /** The version whose code the customer's app refused with the amount in it. */
    private val refusedVersion: String? = null,
) {
    /** False until the tablet has received once what the shop takes. */
    val isKnown: Boolean get() = offered != null

    val methods: List<PaymentMethod> get() = offered.orEmpty()

    val isCash: Boolean get() = methodId == null

    /** The chosen method as it is now; null for cash, and when the method is no longer offered. */
    val method: PaymentMethod? get() = methods.find { it.id == methodId }

    /** False when the shop takes only cash. */
    val hasChoice: Boolean get() = methods.isNotEmpty() || !isCash

    val isComplete: Boolean get() = isCash || method?.let { !it.asksReference || number != null } ?: false

    /** The reference without its spaces, once it has the form of one. */
    val number: String? get() = ReferenceNumber.of(reference)

    /** What the customer scans to pay [totalMinor]; null when the method has no code. */
    fun code(totalMinor: Long): ShownCode? = method?.let { it.code?.shownFor(totalMinor, customerTypes = it.versionId == refusedVersion) }

    /** Null while the payment is not complete. */
    val paid: Paid? get() = if (isCash) Paid.Cash else method?.takeIf { isComplete }?.let { by(it) }

    /** What the shop takes now; the choice stays. */
    fun offering(methods: List<PaymentMethod>) = copy(offered = methods)

    /** Leaves the method that was on screen, with its photo and what its code went through. */
    fun cash() = withoutReceipt().copy(methodId = null, refusedVersion = null)

    fun by(methodId: String) = copy(methodId = methodId)

    /** From now on the customer types the amount (015 AS2-5). */
    fun codeRefused() = copy(refusedVersion = method?.versionId)

    /** The number found is filled in; of several the attendant picks one (015 AS8-1, AS8-2). */
    fun with(receipt: TakenReceipt) = copy(receipt = receipt, reference = receipt.picked.orEmpty())

    fun picking(number: String) = receipt?.let { with(it.copy(picked = number)) } ?: this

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
