package app.wattlark.attendant.ui.offline

import androidx.annotation.StringRes
import app.wattlark.attendant.R
import app.wattlark.attendant.api.RecordKind
import app.wattlark.attendant.api.StockEntryType
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.KeptRecord
import app.wattlark.attendant.records.MadeTime
import app.wattlark.attendant.records.entry
import app.wattlark.attendant.records.moneyMinor

/** One record in "Waiting to send"; [amountMinor] only for a sale or a payment of the attendant who looks. */
data class WaitingRow(
    val key: String,
    @StringRes val what: Int,
    val time: MadeTime,
    val attendant: String,
    val amountMinor: Long?,
)

/** [times] go with [records], one each. */
fun waitingRows(records: List<KeptRecord>, times: List<MadeTime>, attendantId: String?): List<WaitingRow> =
    records.zip(times) { record, time ->
        val entry = record.entry()
        WaitingRow(
            key = record.made.key,
            what = record.made.kind.words(entry),
            time = time,
            attendant = record.made.attendant.name,
            amountMinor = entry?.moneyMinor?.takeIf { record.made.attendant.id == attendantId },
        )
    }

@StringRes
private fun RecordKind.words(entry: Entry?): Int = when (this) {
    RecordKind.ShiftOpen -> R.string.waiting_shift_opened
    RecordKind.ShiftClose -> R.string.waiting_shift_closed
    RecordKind.Sale -> R.string.waiting_sale
    RecordKind.VoidRequest -> R.string.waiting_void_request
    RecordKind.Queue -> R.string.waiting_order_step
    RecordKind.Payment -> R.string.waiting_payment
    RecordKind.Photos -> R.string.waiting_photo_change
    RecordKind.PaymentUndo -> R.string.waiting_undo_payment
    RecordKind.Stock -> when ((entry as? Entry.StockMoved)?.move) {
        StockEntryType.StockIn -> R.string.waiting_stock_in
        StockEntryType.WriteOff -> R.string.waiting_write_off
        StockEntryType.Count -> R.string.waiting_count
        null -> R.string.waiting_stock
    }
}
