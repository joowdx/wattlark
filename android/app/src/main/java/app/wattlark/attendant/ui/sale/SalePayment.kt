package app.wattlark.attendant.ui.sale

import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.api.PaymentReference
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.ReferenceSource
import app.wattlark.attendant.records.Paid

/** How the sale on screen is paid: in cash until one of the shop's [methods] is chosen (015). */
data class SalePayment(val methods: List<PaymentMethod> = emptyList(), private val methodId: String? = null, val reference: String = "") {
    val isCash: Boolean get() = methodId == null

    /** The chosen method as it is now; null for cash, and when the method is no longer offered. */
    val method: PaymentMethod? get() = methods.find { it.id == methodId }

    /** False when the shop takes only cash. */
    val hasChoice: Boolean get() = methods.isNotEmpty() || !isCash

    val isComplete: Boolean get() = isCash || method?.let { !it.asksReference || reference.isNotBlank() } ?: false

    /** Null while the payment is not complete. */
    val paid: Paid? get() = if (isCash) Paid.Cash else method?.takeIf { isComplete }?.let { by(it) }

    /** What the shop takes now; the choice stays. */
    fun offering(methods: List<PaymentMethod>) = copy(methods = methods)

    fun cash() = copy(methodId = null)

    fun by(methodId: String) = copy(methodId = methodId)

    fun forNextSale() = SalePayment(methods)

    private fun by(method: PaymentMethod) = Paid.By(
        Ref(method.id, method.name),
        method.versionId,
        PaymentReference(reference.trim(), ReferenceSource.Typed).takeIf { method.asksReference },
    )
}
