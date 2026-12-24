package app.wattlark.attendant.records

import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.MethodTotal
import app.wattlark.attendant.api.Payment
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.api.RecordKind
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.SaleLine
import app.wattlark.attendant.api.SaleState
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.api.Stock
import app.wattlark.attendant.api.StockEntryType
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.first

/** [own] when this tablet changed the server's figures by what it has not sent. */
data class Shown<T>(val value: T, val receivedMs: Long, val own: Boolean)

/** An open shift with this tablet's records in it; [waiting] are the ids of the sales still to be sent. */
data class ShownShift(val shift: Shift, val waiting: Set<String> = emptySet(), val which: Which = Which(id = shift.id)) {
    val cashMinor: Long get() = counted.filter { it.payment == Payment.Cash }.sumOf { it.totalMinor }

    /** What each method used took, by name; the sales are newest first, so the first one names it. */
    val methods: List<MethodTotal>
        get() = counted.mapNotNull { sale -> sale.method?.let { it to sale.totalMinor } }
            .groupBy({ (method, _) -> method.id })
            .map { (id, sales) -> MethodTotal(id, sales.first().first.name, sales.sumOf { (_, minor) -> minor }) }
            .sortedBy { it.name.lowercase() }
    val expectedMinor: Long get() = shift.floatMinor + cashMinor
    val pendingVoids: List<String> get() = shift.sales.filter { it.state == SaleState.VoidPending }.map { it.id }

    fun which(sale: Sale) = if (sale.id in waiting) Which(key = sale.id) else Which(id = sale.id)

    private val counted get() = shift.sales.filter { it.state != SaleState.Voided }
}

/**
 * What the screens show: the server's last answers with the effect of the records that they do not
 * include yet, so nothing counts twice while records are being sent (data-model.md "Shown units and cash").
 */
class ShownFigures(private val cache: ShopCache, private val store: RecordStore, private val clock: MadeClock) {
    val prices: Flow<Shown<Catalogue>?> = shown(Answer.Prices) { catalogue, entries, _ ->
        catalogue.copy(
            items = catalogue.items.map { item -> item.onHand?.after(item.id, entries)?.let { item.copy(onHand = it, belowZero = it < 0) } ?: item },
        )
    }

    val units: Flow<Shown<Stock>?> = shown(Answer.Units) { stock, entries, times ->
        Stock(
            stock.items.map { item ->
                val left = item.onHand.after(item.id, entries)
                val counted = entries.zip(times).lastOrNull { (entry, _) -> entry.counts(item.id) }?.second?.ms
                item.copy(onHand = left, belowZero = left < 0, lastCountMs = counted ?: item.lastCountMs)
            },
        )
    }

    fun openShift(userId: String): Flow<ShownShift?> = combine(cache.watch(Answer.OpenShift(userId)), store.records) { last, records ->
        val missing = missing(records, last?.through ?: 0)
        val times = clock.timesOf(missing)
        missing.zip(times).filter { (record, _) -> record.made.attendant.id == userId }
            .fold(last?.let { ShownShift(it.value) }) { shift, (record, time) -> shift.after(record, time) }
    }

    /** Whose shift is open as far as this tablet knows, null when none. */
    suspend fun shiftHolder(): Ref? {
        val last = cache.last(Answer.ShiftInShop)
        return missing(store.records.first(), last?.through ?: 0).fold(last?.value?.attendant) { holder, record ->
            when (record.made.kind) {
                RecordKind.ShiftOpen -> record.made.attendant
                RecordKind.ShiftClose -> null
                else -> holder
            }
        }
    }

    private fun <T : Any> shown(answer: Answer<T>, change: (T, List<Entry>, List<MadeTime>) -> T): Flow<Shown<T>?> =
        combine(cache.watch(answer), store.records) { last, records ->
            last ?: return@combine null
            val missing = missing(records, last.through)
            val (entries, times) = missing.zip(clock.timesOf(missing)).mapNotNull { (record, time) -> record.entry()?.let { it to time } }.unzip()
            Shown(
                change(last.value, entries, times),
                last.receivedMs,
                own = entries.any { it is Entry.StockMoved || it is Entry.SaleMade && it.lines.any { line -> line.kind == ItemKind.Product } },
            )
        }

    /** The records of this enrolment that an answer does not include. */
    private suspend fun missing(records: List<KeptRecord>, through: Long): List<KeptRecord> {
        if (records.isEmpty()) return records
        val enrolment = store.enrolments().lastOrNull()?.id
        return records.filter { it.enrolmentId == enrolment && it.seq > through }
    }
}

private fun Entry.counts(itemId: String) = this is Entry.StockMoved && move == StockEntryType.Count && lines.any { it.itemId == itemId }

private fun Long.after(itemId: String, entries: List<Entry>): Long = entries.fold(this) { units, entry ->
    when (entry) {
        is Entry.SaleMade -> units - entry.lines.filter { it.item.id == itemId }.sumOf { it.quantity }
        is Entry.StockMoved -> entry.lines.filter { it.itemId == itemId }.fold(units) { left, line ->
            when (entry.move) {
                StockEntryType.StockIn -> left + (line.quantity ?: 0)
                StockEntryType.WriteOff -> left - (line.quantity ?: 0)
                StockEntryType.Count -> line.counted ?: left
            }
        }
        else -> units
    }
}

private fun ShownShift?.after(record: KeptRecord, time: MadeTime): ShownShift? {
    val made = record.made
    return when (val entry = record.entry()) {
        is Entry.ShiftOpened -> this ?: ShownShift(
            Shift(id = made.key, key = made.key, openedMs = time.ms, openedBy = made.attendant, floatMinor = entry.floatMinor),
            which = Which(key = made.key),
        )
        is Entry.ShiftClosed -> null
        is Entry.SaleMade -> this?.copy(shift = shift.copy(sales = listOf(entry.sale(made, time)) + shift.sales), waiting = waiting + made.key)
        is Entry.VoidAsked -> this?.copy(shift = shift.withVoidAsked(entry.sale))
        is Entry.StockMoved, null -> this
    }
}

internal fun Shift.withVoidAsked(which: Which) = copy(
    sales = sales.map { if (it.id == which.id || which.key != null && it.key == which.key) it.copy(state = SaleState.VoidPending) else it },
)

private fun Entry.SaleMade.sale(made: NewRecord, time: MadeTime) = Sale(
    id = made.key,
    key = made.key,
    tsMs = time.ms,
    timeCertain = time.certain,
    payment = paid.payment,
    method = (paid as? Paid.By)?.method,
    reference = (paid as? Paid.By)?.reference?.number,
    photo = if (photo == null) PhotoState.None else PhotoState.Waiting,
    totalMinor = lines.sumOf { it.quantity * it.priceMinor },
    state = SaleState.Recorded,
    recordedBy = made.attendant.name,
    lines = lines.map { SaleLine(it.item.id, it.item.name, it.kind, it.machine, it.quantity, it.priceMinor, it.quantity * it.priceMinor) },
)
