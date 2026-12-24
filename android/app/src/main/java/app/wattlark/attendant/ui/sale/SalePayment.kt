package app.wattlark.attendant.ui.sale

import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.api.PaymentReference
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.ReferenceSource
import app.wattlark.attendant.records.Paid

/** How the sale on screen is paid: in cash until one of the shop's methods is chosen (015). */
data class SalePayment(
    private val offered: List<PaymentMethod>? = null,
    private val methodId: String? = null,
    val reference: String = "",
    val receipt: TakenReceipt? = null,
) {
    /** False until the tablet has received once what the shop takes. */
    val isKnown: Boolean get() = offered != null

    val methods: List<PaymentMethod> get() = offered.orEmpty()

    val isCash: Boolean get() = methodId == null

    /** The chosen method as it is now; null for cash, and when the method is no longer offered. */
    val method: PaymentMethod? get() = methods.find { it.id == methodId }

    /** False when the shop takes only cash. */
    val hasChoice: Boolean get() = methods.isNotEmpty() || !isCash

    val isComplete: Boolean get() = isCash || method?.let { !it.asksReference || reference.isNotBlank() } ?: false

    /** Null while the payment is not complete. */
    val paid: Paid? get() = if (isCash) Paid.Cash else method?.takeIf { isComplete }?.let { by(it) }

    /** What the shop takes now; the choice stays. */
    fun offering(methods: List<PaymentMethod>) = copy(offered = methods)

    fun cash() = copy(methodId = null)

    fun by(methodId: String) = copy(methodId = methodId)

    /** The number found is filled in; of several the attendant picks one (015 AS8-1, AS8-2). */
    fun with(receipt: TakenReceipt) = copy(receipt = receipt, reference = receipt.picked.orEmpty())

    fun picking(number: String) = receipt?.let { with(it.copy(picked = number)) } ?: this

    /** A number beside a photo goes with it: alone it would pass for a typed one. */
    fun withoutReceipt() = if (receipt == null) this else copy(receipt = null, reference = "")

    fun forNextSale() = SalePayment(offered)

    private fun by(method: PaymentMethod): Paid.By {
        val paid = Paid.By(Ref(method.id, method.name), method.versionId)
        if (!method.asksReference) return paid
        val number = reference.trim()
        return paid.copy(
            reference = receipt?.referenceOf(number) ?: PaymentReference(number, ReferenceSource.Typed),
            photo = receipt?.note,
        )
    }
}
