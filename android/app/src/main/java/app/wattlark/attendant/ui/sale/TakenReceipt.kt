package app.wattlark.attendant.ui.sale

import app.wattlark.attendant.api.PaymentReference
import app.wattlark.attendant.api.PhotoNote
import app.wattlark.attendant.api.ReferenceSource
import app.wattlark.attendant.pay.ReadReceipt
import app.wattlark.attendant.photos.ReceiptPhoto

/** The receipt photographed for the sale on screen, what was read from it, and the number [picked] from that. */
data class TakenReceipt(
    val photo: ReceiptPhoto,
    val read: ReadReceipt,
    val picked: String? = read.numbers.singleOrNull()?.number,
    /** The attendant held the number against the customer's screen. */
    val isCompared: Boolean = false,
) {
    val note: PhotoNote get() = PhotoNote(photo.sha256, read.amountMinor)

    /** The receipt's amount, when it is not the sale's (015 AS8-5). */
    fun otherAmount(totalMinor: Long): Long? = read.amountMinor?.takeIf { it != totalMinor }

    /** How [number] came to be: any number of the receipt is read, another one corrects the picked one. */
    fun referenceOf(number: String): PaymentReference = when {
        read.numbers.any { it.number == number } -> PaymentReference(number, ReferenceSource.Read)
        picked != null -> PaymentReference(number, ReferenceSource.Corrected, read = picked)
        else -> PaymentReference(number, ReferenceSource.Typed)
    }
}
