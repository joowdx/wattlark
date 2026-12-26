package app.wattlark.attendant.pay

import app.wattlark.attendant.api.ReceiptStanding

/** What a receipt says of its payment, in a short line: a long one tells what to do if it fails. */
internal object ReceiptState {
    fun of(lines: List<TextLine>): ReceiptStanding? =
        lines.filter { it.text.trim().split(' ').size <= MOST_WORDS }.mapNotNull { standing(it.text) }.distinct().singleOrNull()

    private fun standing(text: String): ReceiptStanding? = when {
        ReceiptLabels.OTHER_MONEY.containsMatchIn(text) -> null
        ReceiptLabels.FAILED.containsMatchIn(text) -> ReceiptStanding.Failed
        ReceiptLabels.PROCESSING.containsMatchIn(text) -> ReceiptStanding.Processing
        ReceiptLabels.COMPLETE.containsMatchIn(text) -> ReceiptStanding.Complete
        else -> null
    }

    private const val MOST_WORDS = 6
}
