package app.wattlark.attendant.records

import app.wattlark.attendant.api.ReceiptDetails
import app.wattlark.attendant.api.RecordKind
import app.wattlark.attendant.pay.ReferenceNumber
import kotlinx.coroutines.flow.first

/** A sale, also one that added to an order, or the later payment of one, that the server does not have yet. */
data class WaitingSale(val totalMinor: Long, val madeMs: Long)

/** The money taken that is still on this tablet, which the server cannot compare a new one with. */
class WaitingSales(private val store: RecordStore, private val clock: MadeClock) {
    /** The one of the shop with this reference number, by any method and attendant, unless it was asked to be taken back. */
    suspend fun withReference(number: String): WaitingSale? =
        first { paid -> paid.reference?.let { ReferenceNumber.isSame(it.number, number) } == true }

    /** The one whose receipt has the same InstaPay number; such a number is short and comes again on another day (026 AS6-5). */
    suspend fun withInstaPayOf(receipt: ReceiptDetails): WaitingSale? =
        first { paid -> paid.photo?.receipt?.let { it.hasInstaPayOf(receipt) } == true }

    private suspend fun first(matches: (Paid.By) -> Boolean): WaitingSale? {
        val records = ofThisShop(store.records.first())
        val entries = records.map { it.entry() }
        val takenBack = entries.mapNotNull { (it as? Entry.VoidAsked)?.sale?.key ?: (it as? Entry.UndoAsked)?.payment?.key }.toSet()
        val voided = entries.mapNotNull { (it as? Entry.VoidAsked)?.order }.toSet()
        val at = records.indices.firstOrNull { nth ->
            val entry = entries[nth]
            val paid = entry?.paid as? Paid.By
            paid != null && matches(paid) && records[nth].made.key !in takenBack && entry.laterOrder !in voided
        } ?: return null
        return WaitingSale(entries[at]?.moneyMinor ?: 0, clock.timesOf(records)[at].ms)
    }

    /** Those of earlier enrolments too, when they were with the same shop. */
    private suspend fun ofThisShop(records: List<KeptRecord>): List<KeptRecord> {
        val enrolments = store.enrolments()
        val shop = enrolments.lastOrNull()?.shop?.id
        val same = enrolments.filter { it.shop.id == shop }.map { it.id }.toSet()
        return records.filter { it.enrolmentId in same && it.made.kind in KINDS }
    }

    private companion object {
        val KINDS = setOf(RecordKind.Sale, RecordKind.VoidRequest, RecordKind.Payment, RecordKind.PaymentUndo)
    }
}

/** The order that it came to after the sale, whose void covers it. */
private val Entry.laterOrder: Which? get() = (this as? Entry.OrderPaid)?.order ?: (this as? Entry.AddedToOrder)?.order
