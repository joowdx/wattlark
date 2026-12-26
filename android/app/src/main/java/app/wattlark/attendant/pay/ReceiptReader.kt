package app.wattlark.attendant.pay

import app.wattlark.attendant.api.ReceiptDetails

/** What a receipt says. All of it is a suggestion that the attendant checks (015 FR-031). */
data class ReadReceipt(
    val numbers: List<FoundNumber>,
    val amountMinor: Long?,
    /** Without the reference, which the attendant may still pick among [numbers]. */
    val details: ReceiptDetails = ReceiptDetails(),
)

/**
 * Finds what the lines of any receipt say by general words (015 research R11, 026 research R14). It knows no bank.
 * Each detail has a reader of its own, which gives none when it is not sure.
 */
object ReceiptReader {
    fun read(lines: List<TextLine>): ReadReceipt {
        val inOrder = lines.inReadingOrder()
        val date = ReceiptDate.of(inOrder)
        val payee = PaidTo.read(inOrder)
        return ReadReceipt(
            ReceiptNumbers.references(inOrder),
            ReceiptAmount.paid(inOrder),
            ReceiptDetails(
                instapay = ReceiptNumbers.instaPay(inOrder),
                day = date?.day?.toString(),
                time = date?.time?.toString(),
                account = payee.account,
                accountName = payee.name,
                feeMinor = ReceiptAmount.fee(inOrder),
                state = ReceiptState.of(inOrder),
            ),
        )
    }
}
