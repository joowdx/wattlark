package app.wattlark.attendant.queue

import app.wattlark.attendant.api.MachineKind

/**
 * A bag of an order on its way through the machines: a dry follows the wash of its number, and the last
 * dry every wash above it (014 research R3). [sharesDry] when an earlier bag has the steps for that dry.
 */
data class Bag(val no: Int, val wash: RunNow?, val dry: RunNow?, private val sharesDry: Boolean) {
    val runs: List<RunNow> = listOfNotNull(wash, dry)

    /** Both went home, with or without the rest of the order. */
    val isReleased: Boolean = runs.all { it.released != null }

    /** The run that is in a machine now. */
    val inside: RunNow? = listOfNotNull(wash, dry.takeUnless { sharesDry }).find { it.state == RunState.In }

    /** The next run that waits for a machine. */
    val waiting: RunNow? = runs.find { it.state == RunState.Waiting }
}

val OrderNow.bags: List<Bag>
    get() {
        val (washes, dries) = runs.sortedBy { it.run.no }.partition { it.run.kind == MachineKind.Washer }
        return List(maxOf(washes.size, dries.size)) { Bag(it + 1, washes.getOrNull(it), dries.getOrNull(it) ?: dries.lastOrNull(), it >= dries.size) }
    }

/** The sold washes and dries that nobody marked, washes first. */
val OrderNow.unmarked: List<RunNow> get() = runs.filter { it.state == RunState.Waiting }
