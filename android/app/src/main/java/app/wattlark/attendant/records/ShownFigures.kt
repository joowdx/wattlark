package app.wattlark.attendant.records

import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.LaterPayment
import app.wattlark.attendant.api.MethodTotal
import app.wattlark.attendant.api.OrderRef
import app.wattlark.attendant.api.PaidWhen
import app.wattlark.attendant.api.Payment
import app.wattlark.attendant.api.PhotoState
import app.wattlark.attendant.api.RecordKind
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.SaleAddOn
import app.wattlark.attendant.api.SaleLine
import app.wattlark.attendant.api.SalePart
import app.wattlark.attendant.api.SaleState
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.api.Stock
import app.wattlark.attendant.api.StockEntryType
import app.wattlark.attendant.api.UndoState
import app.wattlark.attendant.queue.shown
import app.wattlark.attendant.queue.stillOf
import app.wattlark.attendant.queue.with
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.first

/** [own] when this tablet changed the server's figures by what it has not sent. */
data class Shown<T>(val value: T, val receivedMs: Long, val own: Boolean)

/** An open shift with this tablet's records in it; [waiting] are the ids of the sales still to be sent. */
data class ShownShift(val shift: Shift, val waiting: Set<String> = emptySet(), val which: Which = Which(id = shift.id)) {
    val cashMinor: Long get() = taken.filter { it.method == null }.sumOf { it.minor }

    /** What each method used took, by the name it had last. */
    val methods: List<MethodTotal>
        get() = taken.filter { it.method != null }
            .groupBy { it.method!!.id }
            .map { (id, all) -> MethodTotal(id, all.maxBy { it.ms }.method!!.name, all.sumOf { it.minor }) }
            .sortedBy { it.name.lowercase() }
    val expectedMinor: Long get() = shift.floatMinor + cashMinor
    val pendingVoids: List<String> get() = shift.sales.filter { it.state == SaleState.VoidPending }.map { it.id }

    fun which(sale: Sale) = if (sale.id in waiting) Which(key = sale.id) else Which(id = sale.id)

    /** The order that [sale] made; a void of one that added to it is not of the order. */
    fun whichOrder(sale: Sale) = sale.order?.takeIf { sale.addsTo == null }?.let { if (sale.id in waiting) Which(key = sale.id) else Which(id = it.id) }

    fun which(payment: LaterPayment) = if (payment.id in waiting) Which(key = payment.id) else Which(id = payment.id)

    /** The money of the shift: of its sales, and of the orders that were paid in it later. */
    private val taken: List<Taken>
        get() {
            val counted = shift.sales.filter { it.state != SaleState.Voided }
            val atOnce = counted.filter { it.payment != Payment.Later }.map { Taken(it.method, it.totalMinor, it.tsMs) }
            val later = counted.mapNotNull { it.taken } + shift.earlier
            return atOnce + later.filter { it.undo != UndoState.Undone }.map { Taken(it.method, it.amountMinor, it.tsMs) }
        }
}

/** Null when the product has no low-stock level. */
private fun Long?.reachedBy(left: Long): Boolean? = this?.let { left <= it }

/** With so many units on hand. */
internal fun CatalogueItem.having(units: Long) = copy(onHand = units, low = lowStock.reachedBy(units) ?: low, belowZero = units < 0)

/** Null is cash. */
private data class Taken(val method: Ref?, val minor: Long, val ms: Long)

/**
 * What the screens show: the server's last answers with the effect of the records that they do not
 * include yet, so nothing counts twice while records are being sent (data-model.md "Shown units and cash").
 */
class ShownFigures(private val cache: ShopCache, private val store: RecordStore, private val clock: MadeClock) {
    val prices: Flow<Shown<Catalogue>?> = shown(Answer.Prices) { catalogue, entries, _ ->
        catalogue.copy(
            items = catalogue.items.map { item -> item.onHand?.after(item.id, entries)?.let(item::having) ?: item },
        )
    }

    val units: Flow<Shown<Stock>?> = shown(Answer.Units) { stock, entries, times ->
        Stock(
            stock.items.map { item ->
                val left = item.onHand.after(item.id, entries)
                val counted = entries.zip(times).lastOrNull { (entry, _) -> entry.counts(item.id) }?.second?.ms
                item.copy(onHand = left, low = item.lowStock.reachedBy(left) ?: item.low, belowZero = left < 0, lastCountMs = counted ?: item.lastCountMs)
            },
        )
    }

    fun openShift(userId: String): Flow<ShownShift?> = combine(cache.watch(Answer.OpenShift(userId)), store.records) { last, records ->
        val missing = store.notIn(last?.through ?: 0, records)
        val times = clock.timesOf(missing)
        missing.zip(times).filter { (record, _) -> record.made.attendant.id == userId }
            .fold(last?.let { ShownShift(it.value) }) { shift, (record, time) -> shift.after(record, time) }
    }

    /** Whose shift is open as far as this tablet knows, null when none. */
    suspend fun shiftHolder(): Ref? {
        val last = cache.last(Answer.ShiftInShop)
        return store.notIn(last?.through ?: 0, store.records.first()).fold(last?.value?.attendant) { holder, record ->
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
            val missing = store.notIn(last.through, records)
            val (entries, times) = missing.zip(clock.timesOf(missing)).mapNotNull { (record, time) -> record.entry()?.let { it to time } }.unzip()
            Shown(
                change(last.value, entries, times),
                last.receivedMs,
                own = entries.any { it is Entry.StockMoved || it is Entry.SaleMade && it.sellsProducts || it is Entry.AddedToOrder && it.sellsProducts },
            )
        }
}

private val Entry.SaleMade.sellsProducts: Boolean get() = lines.any { line -> line.contents.any { it.kind == ItemKind.Product } || line.addOns.any { it.kind == ItemKind.Product } }

/** Those of [records] made in this enrolment that an answer does not include, which goes [through] the last it does. */
internal suspend fun RecordStore.notIn(through: Long, records: List<KeptRecord>): List<KeptRecord> {
    if (records.isEmpty()) return records
    val enrolment = enrolments().lastOrNull()?.id
    return records.filter { it.enrolmentId == enrolment && it.seq > through }
}

private fun Entry.counts(itemId: String) = this is Entry.StockMoved && move == StockEntryType.Count && lines.any { it.itemId == itemId }

/** How many of an item went with the line, also as an add-on. */
private fun Entry.SaleMade.Line.unitsOf(itemId: String): Long =
    contents.filter { it.item.id == itemId }.sumOf { it.quantity } + addOns.filter { it.item.id == itemId }.sumOf { it.quantity }

private fun Long.after(itemId: String, entries: List<Entry>): Long = entries.fold(this) { units, entry ->
    when (entry) {
        is Entry.SaleMade -> units - entry.lines.sumOf { it.unitsOf(itemId) }
        is Entry.AddedToOrder -> units - entry.unitsOf(itemId)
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
        is Entry.SaleMade -> this?.copy(shift = shift.withSale(entry.sale(made, time)), waiting = waiting + made.key)
        is Entry.AddedToOrder -> this?.copy(shift = shift.withSale(entry.sale(made, time, shift)), waiting = waiting + made.key)
        is Entry.VoidAsked -> this?.copy(shift = shift.withVoidAsked(entry.sale))
        is Entry.OrderPaid -> this?.copy(shift = shift.withPayment(entry.payment(made, time, shift), entry.sales), waiting = waiting + made.key)
        is Entry.UndoAsked -> this?.copy(shift = shift.withUndoAsked(entry.payment))
        is Entry.PhotoChanged -> this?.copy(shift = shift.with(entry))
        is Entry.StockMoved, is Entry.OrderMarked, is Entry.OrderNamed, is Entry.StepUndone, null -> this
    }
}

internal fun Shift.withSale(sale: Sale): Shift {
    val owed = sale.ofOrder?.takeIf { sale.paid == PaidWhen.NotPaid }
    return copy(sales = listOf(sale) + sales.filterNot { it.id == sale.id }, notPaid = if (owed == null) notPaid else notPaid.owing(owed, sale.totalMinor))
}

/**
 * The money goes with the sales of the order that this shift made, each its share, and the rest is of earlier shifts.
 * [of] are the sales that it pays; the first one when empty. Of two payments the first made counts (014 research R11).
 */
internal fun Shift.withPayment(payment: LaterPayment, of: List<Which> = emptyList()): Shift {
    val own = salesPaid(payment.order, of)
    val rest = payment.amountMinor - own.sumOf { it.totalMinor }
    val paid = own.filter { it.isPaidBy(payment) }.map { it.id }.toSet()
    if (own.isNotEmpty() && paid.isEmpty()) return this
    val shared = copy(sales = sales.map { if (it.id in paid) it.copy(paid = PaidWhen.Later, taken = payment.shareOf(it, of)) else it })
    return if (own.size < maxOf(of.size, 1)) {
        shared.withEarlier(if (own.isEmpty()) payment else payment.copy(amountMinor = rest))
    } else {
        shared.copy(notPaid = notPaid.filterNot { it.order.id == payment.order.id })
    }
}

private fun Sale.isPaidBy(payment: LaterPayment): Boolean {
    val before = taken?.takeIf { it.undo != UndoState.Undone }
    val paidElsewhere = paid == PaidWhen.Later && taken == null
    return !paidElsewhere && (before == null || before.tsMs > payment.tsMs)
}

/** The owner's order was not paid until now, and what was sold is known from there. */
private fun Shift.withEarlier(payment: LaterPayment): Shift {
    val (paid, owed) = notPaid.partition { it.order.id == payment.order.id }
    val sold = payment.copy(sale = payment.sale ?: paid.firstOrNull()?.sale)
    return copy(earlier = listOf(sold) + earlier.filterNot { it.id == payment.id }, notPaid = owed)
}

/** Counted until the owner agrees. */
internal fun Shift.withUndoAsked(which: Which): Shift {
    fun LaterPayment.asked() = if (id == which.id || which.key != null && key == which.key) copy(undo = UndoState.Requested) else this
    return copy(sales = sales.map { it.copy(taken = it.taken?.asked()) }, earlier = earlier.map { it.asked() })
}

internal fun Shift.with(change: Entry.PhotoChanged) = copy(
    sales = sales.map { sale ->
        val (id, key) = change.order
        if (id != null && sale.order?.id == id || key != null && sale.key == key) sale.with(change) else sale
    },
)

private fun Sale.with(change: Entry.PhotoChanged) = copy(
    lines = lines.mapIndexed { at, line ->
        val part = change.place.part
        when {
            at + 1 != change.place.line -> line
            part == null -> line.photos.with(change).let { line.copy(photos = it, noPhoto = line.noPhoto.stillOf(it, line.quantity)) }
            else -> line.copy(parts = line.parts.mapIndexed { i, it -> if (i + 1 == part) it.with(change, line.quantity) else it })
        }
    },
)

private fun SalePart.with(change: Entry.PhotoChanged, packages: Long) =
    photos.with(change).let { copy(photos = it, noPhoto = noPhoto.stillOf(it, packages * quantity)) }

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
    totalMinor = totalMinor,
    state = SaleState.Recorded,
    recordedBy = made.attendant.name,
    order = number?.let { OrderRef(made.key, it) },
    name = name,
    paid = if (paid == Paid.Later) PaidWhen.NotPaid else PaidWhen.AtOnce,
    lines = lines.map { it.shown() },
)

private fun Entry.SaleMade.Line.shown() = SaleLine(
    itemId = item.id,
    itemName = item.name,
    itemKind = kind,
    quantity = quantity,
    unitPriceMinor = priceMinor,
    lineTotalMinor = quantity * priceMinor,
    parts = parts.map { SalePart(it.item.id, it.item.name, it.kind, it.quantity, it.priceMinor, it.choice, it.tracked, it.photos.shown, it.noPhoto, it.asksPhoto) },
    tracked = tracked,
    photos = photos.shown,
    noPhoto = noPhoto,
    asksPhoto = asksPhoto,
    addOns = addOns.map { SaleAddOn(it.piece, it.item.id, it.item.name, it.kind, it.quantity, it.priceMinor) },
)

/** Under the id that its order has in [shift], which the server may have given after the payment was made. */
private fun Entry.OrderPaid.payment(made: NewRecord, time: MadeTime, shift: Shift) = LaterPayment(
    id = made.key,
    key = made.key,
    order = shift.refOf(order, number),
    tsMs = time.ms,
    amountMinor = amountMinor,
    method = (paid as? Paid.By)?.method,
    reference = (paid as? Paid.By)?.reference?.number,
    photo = if (photo == null) PhotoState.None else PhotoState.Waiting,
)
