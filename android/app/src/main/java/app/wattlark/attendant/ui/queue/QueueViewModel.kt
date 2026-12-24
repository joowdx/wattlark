package app.wattlark.attendant.ui.queue

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.api.ApiResult
import app.wattlark.attendant.api.ErrorCode
import app.wattlark.attendant.api.Machine
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.api.Ref
import app.wattlark.attendant.api.Run
import app.wattlark.attendant.queue.RunState
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.ShownOrders
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.queue.isThe
import app.wattlark.attendant.queue.unmarked
import app.wattlark.attendant.records.Entry
import app.wattlark.attendant.records.Entry.OrderMarked.Mark
import app.wattlark.attendant.records.Others
import app.wattlark.attendant.records.Recorded
import app.wattlark.attendant.records.Which
import app.wattlark.attendant.ui.sale.MachineStates
import app.wattlark.attendant.ui.sale.machineStates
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
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.long
import kotlinx.serialization.json.longOrNull

/** How an order is called on the screens. */
data class OrderLabel(val number: Long, val name: String?)

val ShownOrder.label get() = OrderLabel(order.number, order.name)

/** What is open over the queue, about the order [of]. */
sealed interface QueueSheet {
    val of: Which

    data class Steps(override val of: Which) : QueueSheet

    /** Picks the machine that [run] goes in, or that it was in all along when the one marked is [wrong]. */
    data class PickMachine(override val of: Which, val run: Run, val wrong: Boolean, val taken: Taken? = null) : QueueSheet

    data class NotDone(override val of: Which, val run: Run) : QueueSheet

    /** Asks about each of [runs] in turn, for nobody marked them; [answers] are of the first ones. */
    data class Packing(override val of: Which, val runs: List<Run>, val answers: List<Mark> = emptyList(), val notDone: Boolean = false) : QueueSheet {
        val asked: Run get() = runs[answers.size]
    }

    data class Rename(override val of: Which) : QueueSheet

    /** Asks why an order goes back that is not ready. */
    data class Release(override val of: Which) : QueueSheet

    /** Asks why a released order is back in the shop. */
    data class PutBack(override val of: Which) : QueueSheet
}

/** The picked machine holds the clothes of [others]. */
data class Taken(val machine: Ref, val others: List<OrderLabel>)

sealed interface QueueProblem {
    data object OrderChanged : QueueProblem

    data object TabletFull : QueueProblem

    /** Another tablet released it at [ms]. */
    data class AlreadyReleased(val ms: Long, val by: String?) : QueueProblem

    data class Refused(val message: String?) : QueueProblem
}

/** A step that was just recorded; [undo] takes it back. */
data class StepDone(val number: Long, val step: QueueStep, val machine: String?, val undo: Entry.StepUndone?)

/** [orders] are in the shop; [released] went back to their customers in the last 30 days. */
data class QueueScreenState(
    val orders: List<ShownOrder> = emptyList(),
    val released: List<ShownOrder> = emptyList(),
    val search: String = "",
    val machines: List<Machine> = emptyList(),
    val offline: Boolean = false,
    val refreshing: Boolean = false,
    val sheet: QueueSheet? = null,
    val busy: Boolean = false,
    val problem: QueueProblem? = null,
    val done: StepDone? = null,
) {
    /** The order that the sheet is about, as it is now. */
    val open: ShownOrder? get() = sheet?.let { find(it.of) }

    /** The queue, or what is sought in it and among the released. */
    val found: List<ShownOrder> get() = if (search.isBlank()) orders else (orders + released).filter { it.isFound(search) }

    fun find(which: Which): ShownOrder? = (orders + released).find { it.order.isThe(which) }

    /** Whose clothes are in [machine], other than those of [of]. */
    fun othersIn(machine: Machine, of: Which): List<OrderLabel> = orders
        .filter { shown -> !shown.order.isThe(of) && shown.now.runs.any { it.state == RunState.In && it.machine?.id == machine.id } }
        .map { it.label }
}

/** The shop's orders as this tablet knows them, with or without a shift (014 US2). */
class QueueViewModel(private val container: AppContainer) : ViewModel() {
    private val _state = MutableStateFlow(QueueScreenState())
    val state: StateFlow<QueueScreenState> = _state.asStateFlow()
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
            container.figures.prices.collect { prices -> _state.update { it.copy(machines = prices?.value?.machines.orEmpty()) } }
        }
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

    fun show(sheet: QueueSheet) = _state.update { it.copy(sheet = sheet, problem = null) }

    fun close() = _state.update { it.copy(sheet = null, problem = null) }

    fun search(text: String) = _state.update { it.copy(search = text) }

    /** Right after the sale, from the screen with the number. */
    fun putInMachine(number: Long) {
        viewModelScope.launch {
            val order = container.queue.orders.first().queue.find { it.order.number == number } ?: return@launch
            order.now.unmarked.firstOrNull()?.let { show(QueueSheet.PickMachine(order.which, it.run, wrong = false)) }
        }
    }

    fun mark(step: QueueStep, run: Run? = null) = ofOpen { send(it, listOf(Mark(step, run))) }

    fun pick(machine: Machine) {
        val picking = _state.value.sheet as? QueueSheet.PickMachine ?: return
        val others = _state.value.othersIn(machine, picking.of)
        if (others.isEmpty()) put(picking, machine.ref, others = null) else show(picking.copy(taken = Taken(machine.ref, others)))
    }

    /** What became of the clothes that were in the picked machine. */
    fun others(others: Others) {
        val picking = _state.value.sheet as? QueueSheet.PickMachine ?: return
        picking.taken?.let { put(picking, it.machine, others) }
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
    fun wasIn(machine: Machine) = answer { run ->
        val others = Others.Together.takeIf { _ -> _state.value.othersIn(machine, of).isNotEmpty() }
        Mark(QueueStep.PutIn, run, machine.ref, others = others)
    }

    fun wasNotDone(reason: String) = answer { run -> Mark(QueueStep.NotDone, run, reason = reason) }

    /** At once when nothing is left to do; otherwise the reason is asked for. */
    fun release() = ofOpen { order ->
        if (order.now.stage == Stage.Ready) send(order, listOf(Mark(QueueStep.Released))) else show(QueueSheet.Release(order.which))
    }

    fun releaseEarly(reason: String) = ofOpen { send(it, listOf(Mark(QueueStep.Released, reason = reason))) }

    fun putBack(reason: String) = ofOpen { order -> order.undo(reason)?.let { record(order, it, done = null) } }

    fun rename(name: String) = ofOpen { order -> record(order, Entry.OrderNamed(order.which, name.trim()), done = null) }

    fun undoLast() = ofOpen { order -> order.undo()?.let { record(order, it, done = null) } }

    fun undo(done: StepDone) {
        val undo = done.undo ?: return
        val order = _state.value.find(undo.order) ?: return
        record(order, undo, done = null)
    }

    /** Unless another step was recorded in the meantime. */
    fun forgetDone(done: StepDone) = _state.update { if (it.done === done) it.copy(done = null) else it }

    private fun answer(mark: QueueSheet.Packing.(Run) -> Mark) {
        val packing = _state.value.sheet as? QueueSheet.Packing ?: return
        val answers = packing.answers + packing.mark(packing.asked)
        if (answers.size < packing.runs.size) {
            show(packing.copy(answers = answers, notDone = false))
        } else {
            ofOpen { send(it, answers + Mark(QueueStep.Packed)) }
        }
    }

    private fun put(picking: QueueSheet.PickMachine, machine: Ref, others: Others?) = ofOpen { order ->
        val step = if (picking.wrong) QueueStep.Move else QueueStep.PutIn
        send(order, listOf(Mark(step, picking.run, machine, others = others)))
    }

    private fun send(order: ShownOrder, marks: List<Mark>) {
        val last = marks.last()
        val done = StepDone(order.order.number, last.step, (last.machine ?: order.machineOf(last.run))?.name, undo = null)
        record(order, Entry.OrderMarked(order.which, order.after, marks), done)
    }

    private fun ofOpen(does: (ShownOrder) -> Unit) = _state.value.open?.let(does) ?: Unit

    private fun record(order: ShownOrder, entry: Entry, done: StepDone?) {
        if (_state.value.busy) return
        _state.update { it.copy(busy = true, problem = null) }
        viewModelScope.launch {
            val result = container.record(entry)
            val orders = container.queue.orders.first()
            _state.update { state ->
                val now = state.showing(orders).copy(busy = false)
                when (result) {
                    is Recorded.Stored, Recorded.Kept -> now.copy(sheet = null, done = done?.copy(undo = now.find(order.which)?.undo()))
                    Recorded.Full -> now.copy(sheet = now.sheet ?: QueueSheet.Steps(order.which), problem = QueueProblem.TabletFull)
                    is Recorded.Refused -> now.refused(result.why, order.which, entry)
                }
            }
        }
    }

    private fun QueueScreenState.showing(orders: ShownOrders) = copy(orders = orders.queue, released = orders.released)

    private fun QueueScreenState.refused(why: ApiResult.Refused, of: Which, entry: Entry): QueueScreenState {
        val picking = sheet as? QueueSheet.PickMachine
        val picked = (entry as? Entry.OrderMarked)?.steps?.last()?.machine
        val other = why.body?.get("number")?.jsonPrimitive?.longOrNull
        val released = why.body?.get("released") as? JsonObject
        return when {
            why.code == ErrorCode.OrderChanged -> copy(sheet = QueueSheet.Steps(of), problem = QueueProblem.OrderChanged)
            // Another tablet put them in there, and this one has not heard of it yet.
            why.code == ErrorCode.MachineTaken && picking != null && picked != null && other != null ->
                copy(sheet = picking.copy(taken = Taken(picked, listOf(OrderLabel(other, why.body["name"]?.jsonPrimitive?.contentOrNull)))))
            why.code == ErrorCode.AlreadyReleased && released != null -> copy(sheet = QueueSheet.Steps(of), problem = released.already())
            else -> copy(
                sheet = sheet ?: QueueSheet.Steps(of),
                problem = QueueProblem.Refused(why.errors.values.flatten().firstOrNull() ?: why.message),
            )
        }
    }
}

private val Machine.ref get() = Ref(id, name)

private fun JsonObject.already() =
    QueueProblem.AlreadyReleased(getValue("ts_ms").jsonPrimitive.long, get("by")?.jsonPrimitive?.contentOrNull)

/**
 * Takes back everything that was recorded with the last step; null when there is nothing to take back.
 * A release needs a [reason], also right after it.
 */
private fun ShownOrder.undo(reason: String? = BY_MISTAKE.takeIf { now.stage == Stage.Released }): Entry.StepUndone? =
    now.undoesNext?.let { Entry.StepUndone(which, after, which(it), reason) }

private const val BY_MISTAKE = "Tapped by mistake"

private fun ShownOrder.machineOf(run: Run?) = now.runs.find { it.run == run }?.machine
