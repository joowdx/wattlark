package app.wattlark.attendant.ui.queue

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.Catalogue
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.Machine
import app.wattlark.attendant.api.OrderVoid
import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.api.Running
import app.wattlark.attendant.photos.RecordedWithPhoto
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.ShownOrders
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.queue.canChangeAnyPhotos
import app.wattlark.attendant.queue.owes
import app.wattlark.attendant.queue.salesToPay
import app.wattlark.attendant.queue.unmarked
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Entry.OrderMarked.Mark
import app.wattlark.attendant.records.Others
import app.wattlark.attendant.records.Recorded
import app.wattlark.attendant.records.Shown
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.records.isOnRecord
import app.wattlark.attendant.ui.sale.MachineStates
import app.wattlark.attendant.ui.sale.SalePayment
import app.wattlark.attendant.ui.sale.TakenReceipt
import app.wattlark.attendant.ui.sale.backgroundOf
import app.wattlark.attendant.ui.sale.machineStates
import app.wattlark.attendant.ui.sale.usedReference
import app.wattlark.attendant.ui.theme.PriceListPictures
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long

/** The shop's orders as this tablet knows them, with or without a shift (014 US2). */
class QueueViewModel(private val container: AppContainer) : ViewModel() {
    private val attendantId = container.session.active?.user?.id.orEmpty()
    private val _state = MutableStateFlow(QueueScreenState())
    val state: StateFlow<QueueScreenState> = _state.asStateFlow()
    val photos = OrderPhotos(container, viewModelScope)
    val adding = AddingToOrder(_state)
    val machineStates: Flow<MachineStates> = container.machineStates()

    /** How long things take is said in minutes, so a look at the clock every few seconds is enough. */
    val nowMs: Flow<Long> = flow {
        while (true) {
            emit(container.clock.now().ms)
            delay(10.seconds)
        }
    }

    init {
        viewModelScope.launch { container.queue.orders.collect { orders -> _state.update { it.showing(orders) } } }
        viewModelScope.launch {
            container.figures.prices.collect { prices -> _state.update { it.pricedBy(prices).withAddOnsOfNow() } }
        }
        viewModelScope.launch { container.figures.openShift(attendantId).collect { shift -> _state.update { it.copy(shift = shift).withAddOnsOfNow() } } }
        viewModelScope.launch { container.paymentMethods.methods.collect { methods -> _state.update { it.offering(methods) } } }
        viewModelScope.launch { container.serverIsAway.collect { away -> _state.update { it.copy(offline = away) } } }
    }

    fun refresh() {
        _state.update { it.copy(refreshing = true) }
        viewModelScope.launch {
            try {
                container.refreshQueue()
            } finally {
                _state.update { it.copy(refreshing = false) }
            }
        }
    }

    /** Not while a step is recorded: what comes of it is about the order that is open. */
    fun show(sheet: QueueSheet) {
        photos.forgetProblem()
        _state.update { if (it.busy) it else it.copy(sheet = sheet, problem = null) }
    }

    fun close() = _state.update { it.copy(sheet = null, problem = null) }

    fun search(text: String) = _state.update { it.copy(search = text) }

    fun choose(part: QueuePart) = _state.update { it.copy(chosen = part) }

    fun showEarlier() = _state.update { it.copy(earlier = true) }

    /** Right after the sale, from the screen with the number. */
    fun putInMachine(number: Long) {
        viewModelScope.launch {
            val order = container.queue.orders.first().queue.find { it.order.number == number } ?: return@launch
            order.nextInMachine()?.let(::show)
        }
    }

    fun mark(step: QueueStep, run: Run? = null) = ofOpen { send(it, listOf(Mark(step, run))) }

    /** Asks first when it is in use, as the list showed it. */
    fun pick(picked: PickableMachine) {
        val picking = _state.value.sheet as? QueueSheet.PickMachine ?: return
        val machine = picked.machine.ref
        val taken = Taken(machine, picked.holds, runs = picked.place == Place.Running)
        if (taken.runs || taken.others.isNotEmpty()) show(picking.copy(taken = taken)) else put(picking, machine)
    }

    /** The clothes are in the picked machine already, with what else is in it. */
    fun allIn() = answer(Others.Together, Running.InIt)

    /** What was in the picked machine is done and out of it. */
    fun wasDone() = answer(Others.TakenOut, Running.Stopped)

    /** Says of the picked machine only what was asked about it. */
    private fun answer(others: Others, running: Running) {
        val picking = _state.value.sheet as? QueueSheet.PickMachine ?: return
        val taken = picking.taken ?: return
        put(picking, taken.machine, others.takeUnless { taken.others.isEmpty() }, running.takeIf { taken.runs })
    }

    fun notDone(reason: String) {
        val sheet = _state.value.sheet as? QueueSheet.NotDone ?: return
        ofOpen { send(it, listOf(Mark(QueueStep.NotDone, sheet.run, reason = reason))) }
    }

    /** Asks first where the washes and dries were that nobody marked. */
    fun pack() = ofOpen { order ->
        val unmarked = order.now.unmarked.map { it.run }
        if (unmarked.isEmpty()) send(order, listOf(Mark(QueueStep.Packed))) else show(QueueSheet.Packing(order.which, unmarked))
    }

    /** The clothes are out by now, so another order in the same machine is no question. */
    fun wasIn(asked: Run, machine: Machine) = answer(asked) { run ->
        val others = Others.Together.takeIf { _ -> _state.value.othersIn(machine.id, of).isNotEmpty() }
        Mark(QueueStep.PutIn, run, machine.ref, others = others)
    }

    fun wasNotDone(asked: Run, reason: String) = answer(asked) { run -> Mark(QueueStep.NotDone, run, reason = reason) }

    /** The next step of its services, also from its row. */
    fun serve(order: ShownOrder) = when (order.nextService) {
        ServiceAction.Start -> send(order, listOf(Mark(QueueStep.Started)))
        ServiceAction.Done -> send(order, listOf(Mark(QueueStep.Finished)))
        ServiceAction.Release, ServiceAction.ReleaseNow -> release(order)
        null -> Unit
    }

    fun release() = ofOpen(::release)

    /** At once when nothing is left to do; otherwise the reason is asked for. */
    private fun release(order: ShownOrder) =
        if (order.now.stage == Stage.Ready) release(order, Mark(QueueStep.Released)) else show(QueueSheet.Release(order.which))

    fun releaseEarly(reason: String) = ofOpen { release(it, Mark(QueueStep.Released, reason = reason)) }

    /** Nobody's clothes go back unpaid (014 AS8-5, AS8-6). */
    private fun release(order: ShownOrder, mark: Mark) = if (order.order.owedMinor == null) send(order, listOf(mark)) else askPayment(order, mark)

    fun takePayment() = ofOpen { askPayment(it, release = null) }

    private fun askPayment(order: ShownOrder, release: Mark?) {
        val owed = order.order.owedMinor ?: return
        show(QueueSheet.Payment(order.which, owed, release, SalePayment(_state.value.methods), order.order.salesToPay))
        viewModelScope.launch { container.paymentMethods.refresh() }
    }

    /** From the new add-ons to how they are paid. */
    fun payAddOns() {
        adding.goOn()
        viewModelScope.launch { container.paymentMethods.refresh() }
    }

    fun pay(change: SalePayment.() -> SalePayment) = _state.update { state ->
        val sheet = state.sheet as? QueueSheet.Paying
        if (sheet == null || state.busy) state else state.copy(sheet = sheet.with(sheet.payment.change()), problem = null).withAddOnsOfNow()
    }

    /** Replaces an earlier photo. */
    fun photographed(receipt: TakenReceipt) {
        pay { with(receipt) }
        viewModelScope.launch {
            val background = container.backgroundOf(receipt)
            _state.update { state ->
                val sheet = state.sheet as? QueueSheet.Paying
                if (sheet == null) state else state.copy(sheet = sheet.with(sheet.payment.knowing(receipt.photo, background)))
            }
        }
    }

    /** Records the money first: it is in the drawer, whatever becomes of the release behind it (014 research R14). */
    fun take() = ofOpen { order ->
        val sheet = _state.value.sheet as? QueueSheet.Payment ?: return@ofOpen
        val shift = _state.value.shift ?: return@ofOpen
        val paid = sheet.payment.paid ?: return@ofOpen
        recording {
            val money = Entry.OrderPaid(order.which, order.order.number, shift.which, paid, sheet.owedMinor, sheet.sales)
            val (result, photoLost) = recordPaid(money, sheet.payment) ?: return@recording
            if (result.isOnRecord && sheet.release != null) {
                val marks = listOf(sheet.release)
                val step = order.marked(marks)
                settle(order, step, container.record(step), photoLost) { stepped(order, order.done(marks).copy(photoLost = photoLost)) }
            } else {
                settle(order, money, result) { copy(sheet = QueueSheet.Steps(order.which), problem = QueueProblem.PhotoLost.takeIf { photoLost }) }
            }
        }
    }

    /** Sells the new add-ons, and the order is shown again with them. */
    fun add() = ofOpen { order ->
        val sheet = _state.value.sheet as? QueueSheet.PayAddOns ?: return@ofOpen
        val shift = _state.value.shift ?: return@ofOpen
        val paid = sheet.payment.paid ?: return@ofOpen
        recording {
            val added = Entry.AddedToOrder(shift.which, paid, order.which, order.order.number, sheet.from.draft.toLines())
            val (result, photoLost) = recordPaid(added, sheet.payment) ?: return@recording
            settle(order, added, result) { copy(sheet = QueueSheet.Steps(order.which), problem = QueueProblem.PhotoLost.takeIf { photoLost }) }
        }
    }

    /** With the photo of its receipt; null when its reference was used before, which is said. */
    private suspend fun recordPaid(entry: Entry, payment: SalePayment): RecordedWithPhoto? {
        val used = container.usedReference(payment) ?: return container.record(entry, payment.receipt?.photo)
        _state.update { it.copy(busy = false, problem = QueueProblem.ReferenceUsed(used)) }
        return null
    }

    fun requestVoid(reason: String) = ofOpen { order -> record(order, Entry.VoidAsked(order.whichSale, reason, order.which), done = null) }

    fun putBack(reason: String) = ofOpen { order -> order.undo(order.mainPart, reason)?.let { record(order, it, done = null) } }

    fun rename(name: String) = ofOpen { order -> record(order, Entry.OrderNamed(order.which, name.trim()), done = null) }

    fun undoLast(part: QueuePart) = ofOpen { order -> order.undo(part)?.let { record(order, it, done = null) } }

    fun undo(done: StepDone) {
        val undo = done.undo ?: return
        val order = _state.value.find(undo.order) ?: return
        record(order, undo, done = null)
    }

    /** Unless another step was recorded in the meantime. */
    fun forgetDone(done: StepDone) = _state.update { if (it.done === done) it.copy(done = null) else it }

    /** Only while [asked] is the question: a second tap must not answer the next one. */
    private fun answer(asked: Run, mark: QueueSheet.Packing.(Run) -> Mark) {
        val packing = _state.value.sheet as? QueueSheet.Packing ?: return
        if (packing.asked != asked) return
        val answers = packing.answers + packing.mark(asked)
        if (answers.size < packing.runs.size) {
            show(packing.copy(answers = answers, notDone = false))
        } else {
            ofOpen { send(it, answers + Mark(QueueStep.Packed)) }
        }
    }

    private fun put(picking: QueueSheet.PickMachine, machine: Ref, others: Others? = null, running: Running? = null) = ofOpen { order ->
        val step = if (picking.wrong) QueueStep.Move else QueueStep.PutIn
        send(order, listOf(Mark(step, picking.run, machine, others = others, running = running)))
    }

    private fun send(order: ShownOrder, marks: List<Mark>) = record(order, order.marked(marks), order.done(marks))

    private fun ofOpen(does: (ShownOrder) -> Unit) = _state.value.open?.let(does) ?: Unit

    private fun record(order: ShownOrder, entry: Entry, done: StepDone?) = recording {
        settle(order, entry, container.record(entry)) { stepped(order, done) }
    }

    private fun recording(does: suspend () -> Unit) {
        if (_state.value.busy) return
        _state.update { it.copy(busy = true, problem = null) }
        viewModelScope.launch { does() }
    }

    /**
     * Shows what became of [entry], with the orders as they are after it; [onRecord] when it is recorded.
     * [photoLost] is about the payment before it.
     */
    private suspend fun settle(
        order: ShownOrder,
        entry: Entry,
        result: Recorded,
        photoLost: Boolean = false,
        onRecord: QueueScreenState.() -> QueueScreenState,
    ) {
        // Its answer has only the order that was put in, not those that were taken out for it.
        if (result is Recorded.Stored && entry is Entry.OrderMarked && entry.steps.any { it.others == Others.TakenOut }) container.refreshInQueue()
        if (result is Recorded.Refused && result.why.isNotWhatIsOwed(entry)) container.refreshInQueue()
        if (entry is Entry.AddedToOrder && result.isAboutPrices) (container.call { catalogue() } as? ApiResult.Ok)?.let { container.cache.keep(Answer.Prices, it) }
        val orders = container.queue.orders.first()
        val prices = container.figures.prices.first()
        _state.update { state ->
            val now = state.pricedBy(prices).copy(orders = orders.queue, released = orders.released, busy = false)
            val settled = when (result) {
                is Recorded.Stored, Recorded.Kept -> now.onRecord()
                Recorded.Full -> now.copy(sheet = now.sheetAfter(entry, order.which), problem = QueueProblem.TabletFull)
                is Recorded.Refused -> now.refused(result.why, order.which, entry)
            }
            if (photoLost) settled.copy(problem = settled.problem?.let(QueueProblem::AndPhotoLost)) else settled
        }
        if ((result as? Recorded.Refused)?.why?.code == ErrorCode.AlreadyPaid) container.refreshQueue()
    }

    private fun QueueScreenState.stepped(order: ShownOrder, done: StepDone?) =
        find(order.which).let { now ->
            val closed = sheet != null && order.canChangeAnyPhotos && now?.canChangeAnyPhotos == false
            copy(sheet = null, done = done?.copy(undo = now?.undo(now.partOf(done.step)), closedPhotos = closed))
        }

    /** Another tablet may have taken the money or sold more while the payment is on screen here, or the owner voided the order. */
    private fun QueueScreenState.showing(orders: ShownOrders): QueueScreenState {
        val now = copy(orders = orders.queue, released = orders.released).withAddOnsOfNow()
        val payment = (sheet as? QueueSheet.Payment)?.takeUnless { busy } ?: return now
        val paying = now.open?.takeUnless { it.order.owes(payment.owedMinor, payment.sales) } ?: return now
        val isPaid = paying.order.owedMinor == null && paying.order.void != OrderVoid.Voided
        val problem = if (isPaid) QueueProblem.AlreadyPaid else QueueProblem.OrderChanged
        return now.copy(sheet = QueueSheet.Steps(paying.which), problem = problem)
    }

    private fun QueueScreenState.offering(methods: List<PaymentMethod>?): QueueScreenState {
        val paying = sheet as? QueueSheet.Paying
        return copy(methods = methods, sheet = if (paying == null || methods == null) sheet else paying.with(paying.payment.offering(methods)))
    }

    /** What was typed stays, but not the payment once its money is recorded. */
    private fun QueueScreenState.sheetAfter(entry: Entry, of: Which): QueueSheet =
        sheet?.takeUnless { it is QueueSheet.Payment && entry !is Entry.OrderPaid } ?: QueueSheet.Steps(of)

    private fun QueueScreenState.pricedBy(prices: Shown<Catalogue>?) = copy(
        catalogue = prices?.value,
        ownUnits = prices?.own == true,
        machines = prices?.value?.machines.orEmpty(),
        tracksServices = prices?.value?.items.orEmpty().any(CatalogueItem::tracked),
        pictures = PriceListPictures(prices?.value),
    )

    private fun QueueScreenState.refused(why: ApiResult.Refused, of: Which, entry: Entry): QueueScreenState {
        val picking = sheet as? QueueSheet.PickMachine
        val picked = (entry as? Entry.OrderMarked)?.steps?.last()?.machine
        // All that are in there now: this app may not have heard of what another tablet marked yet.
        val others = (why.body?.get("others") as? JsonArray).orEmpty().map { it.jsonObject.label() }
        val released = why.body?.get("released") as? JsonObject
        return when {
            why.code == ErrorCode.OrderChanged || why.isNotWhatIsOwed(entry) -> copy(sheet = QueueSheet.Steps(of), problem = QueueProblem.OrderChanged)
            why.code == ErrorCode.MachineTaken && picking != null && picked != null && others.isNotEmpty() ->
                copy(sheet = picking.copy(taken = Taken(picked, others, runs = picking.taken?.runs == true)))
            // It started after the list was read.
            why.code == ErrorCode.MachineRunning && picking != null && picked != null ->
                copy(sheet = picking.copy(taken = Taken(picked, others, runs = true)))
            why.code == ErrorCode.AlreadyReleased && released != null -> copy(sheet = QueueSheet.Steps(of), problem = released.already())
            why.code == ErrorCode.AlreadyPaid -> copy(sheet = QueueSheet.Steps(of), problem = QueueProblem.AlreadyPaid)
            entry is Entry.AddedToOrder && why.code == ErrorCode.Released -> copy(sheet = QueueSheet.Steps(of), problem = open?.whyNotAdded ?: why.said)
            entry is Entry.AddedToOrder && why.code == ErrorCode.Voided -> copy(sheet = QueueSheet.Steps(of), problem = QueueProblem.Voided)
            entry is Entry.AddedToOrder -> withAddOnsOfNow(refused = true).run { copy(problem = problem ?: why.said) }
            else -> copy(sheet = sheetAfter(entry, of), problem = why.said)
        }
    }
}

private val Recorded.isAboutPrices get() = (this as? Recorded.Refused)?.why?.code.let { it == ErrorCode.PriceChanged || it == ErrorCode.OutOfStock }

/** Something was sold for the order, or paid, that this tablet had not heard of. */
private fun ApiResult.Refused.isNotWhatIsOwed(entry: Entry) = entry is Entry.OrderPaid && "amount_minor" in errors

private val ApiResult.Refused.said get() = QueueProblem.Refused(errors.values.flatten().firstOrNull() ?: message)

private val Machine.ref get() = Ref(id, name)

private fun JsonObject.label() = OrderLabel(getValue("number").jsonPrimitive.long, get("name")?.jsonPrimitive?.contentOrNull)

private fun JsonObject.already() =
    QueueProblem.AlreadyReleased(getValue("ts_ms").jsonPrimitive.long, get("by")?.jsonPrimitive?.contentOrNull)
