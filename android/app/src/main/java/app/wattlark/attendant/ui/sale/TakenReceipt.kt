package app.wattlark.attendant.ui.sale

import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.api.PaymentReference
import app.wattlark.attendant.api.PhotoNote
import app.wattlark.attendant.api.ReceiptDetails
import app.wattlark.attendant.api.ReferenceSource
import app.wattlark.attendant.pay.ReadReceipt
import app.wattlark.attendant.pay.ReferenceNumber
import app.wattlark.attendant.photos.ReceiptPhoto
import app.wattlark.attendant.records.MadeTime
import app.wattlark.attendant.records.WaitingSale

/** The receipt photographed for the sale on screen, what was read from it, and the number [picked] from that. */
data class TakenReceipt(
    val photo: ReceiptPhoto,
    val read: ReadReceipt,
    val picked: String? = read.numbers.singleOrNull()?.number,
    /** The attendant held the number against the customer's screen. */
    val isCompared: Boolean = false,
    /** Null for the moment until the tablet has looked. */
    val background: ReceiptBackground? = null,
) {
    val details: ReceiptDetails
        get() {
            val number = read.numbers.find { it.number == picked } ?: return read.details
            return if (number.isInstaPay) read.details.copy(instapay = number.number) else read.details.copy(reference = number.number)
        }

    val note: PhotoNote get() = PhotoNote(photo.sha256, read.amountMinor, details.takeIf { it != ReceiptDetails() })

    /** How [number] came to be: any number of the receipt is read, another one corrects the picked one. */
    fun referenceOf(number: String): PaymentReference = when {
        read.numbers.any { ReferenceNumber.isSame(it.number, number) } -> PaymentReference(number, ReferenceSource.Read)
        picked != null -> PaymentReference(number, ReferenceSource.Corrected, read = picked)
        else -> PaymentReference(number, ReferenceSource.Typed)
    }
}

/** What the tablet knows beside a receipt: the time it was taken, and a payment that waits here with the same InstaPay number. */
data class ReceiptBackground(val taken: MadeTime, val sameInstaPay: WaitingSale?)

suspend fun AppContainer.backgroundOf(receipt: TakenReceipt) =
    ReceiptBackground(clock.now(), waitingSales.withInstaPayOf(receipt.read.details))
