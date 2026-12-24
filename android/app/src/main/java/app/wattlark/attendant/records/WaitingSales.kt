package app.wattlark.attendant.records

import app.wattlark.attendant.api.RecordKind
import kotlinx.coroutines.flow.first

/** A sale that the server does not have yet. */
data class WaitingSale(val totalMinor: Long, val madeMs: Long)

/** The sales still on this tablet, which the server cannot compare a new one with. */
class WaitingSales(private val store: RecordStore, private val clock: MadeClock) {
    /** The shop's sale with this reference number, by any method and attendant, unless its void was asked for. */
    suspend fun withReference(number: String): WaitingSale? {
        val records = ofThisShop(store.records.first())
        val entries = records.map { it.entry() }
        val voided = entries.filterIsInstance<Entry.VoidAsked>().mapNotNull { it.sale.key }.toSet()
        val at = records.indices.firstOrNull { nth -> records[nth].made.key !in voided && entries[nth]?.reference == number } ?: return null
        return WaitingSale((entries[at] as Entry.SaleMade).totalMinor, clock.timesOf(records)[at].ms)
    }

    /** Those of earlier enrolments too, when they were with the same shop. */
    private suspend fun ofThisShop(records: List<KeptRecord>): List<KeptRecord> {
        val enrolments = store.enrolments()
        val shop = enrolments.lastOrNull()?.shop?.id
        val same = enrolments.filter { it.shop.id == shop }.map { it.id }.toSet()
        return records.filter { it.enrolmentId in same && it.made.kind in KINDS }
    }

    private companion object {
        val KINDS = setOf(RecordKind.Sale, RecordKind.VoidRequest)
    }
}

private val Entry.reference: String? get() = ((this as? Entry.SaleMade)?.paid as? Paid.By)?.reference?.number
