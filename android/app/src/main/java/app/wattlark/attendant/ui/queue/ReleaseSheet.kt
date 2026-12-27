package app.wattlark.attendant.ui.queue

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.Thing
import app.wattlark.attendant.queue.LoadNow
import app.wattlark.attendant.queue.READY
import app.wattlark.attendant.queue.RunState
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.queue.singles
import app.wattlark.attendant.queue.unmarked
import app.wattlark.attendant.ui.components.ConfirmSheet
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.theme.AppColors

/** Something goes back before it is ready: says what is not done and asks why (014 AS3-3, 028 AS4-7). */
@Composable
fun ReleaseSheet(order: ShownOrder, from: QueueSheet.ReleaseSome?, busy: Boolean, problem: String?, onRelease: (String) -> Unit, onBack: () -> Unit) {
    val going = order.now.left.filter { from == null || it in from.ticked }
    ConfirmSheet(
        title = openLaundry(order).takeIf { from == null } ?: stringResource(R.string.release_not_ready, notReady(order, going).joinToString()),
        confirmLabel = stringResource(R.string.release_anyway),
        cancelLabel = stringResource(R.string.order_back),
        reasonLabel = stringResource(R.string.release_why),
        busy = busy,
        problem = problem,
        onConfirm = { reason -> reason?.let(onRelease) },
        onDismiss = onBack,
    )
}

/** Of the only load that is left; null when that is not the laundry. */
@Composable
private fun openLaundry(order: ShownOrder): String? {
    if ((order.now.laundry?.stage ?: Stage.Ready) >= Stage.Ready) return null
    val open = order.now.unmarked
    return if (open.isEmpty()) stringResource(R.string.release_not_packed) else stringResource(R.string.release_open, soldNames(order, open).joinToString())
}

/** "Load 1 (Drying)", "Shoe Cleaning 2 (Drying)". */
@Composable
private fun notReady(order: ShownOrder, things: List<Thing>): List<String> {
    val loads = order.now.loads
    val laundry = if (order.now.laundry?.stage == Stage.Ready) emptyList() else loads.filter { load -> load.things.any { it in things } }
    val items = order.order.singles.filter { it.thing in things && !order.now.isReady(it.thing) }
    return laundry.map { stringResource(R.string.release_thing_at, loadName(it.no.takeIf { loads.size > 1 }), stringResource(loadStage(order, it).label)) } +
        items.map { single ->
            val steps = order.now.queues.flatMap { part -> part.things.filter { it.thing == single.thing && it.step != READY }.map { part.queue to it.step } }
            stringResource(R.string.release_thing_at, single.label, steps.map { (queue, step) -> stepName(queue, step) }.joinToString())
        }
}

/** How far one load is by itself; the order is packed as a whole. */
internal fun loadStage(order: ShownOrder, load: LoadNow): Stage {
    if (order.now.laundry?.stage == Stage.Ready) return Stage.Ready
    fun has(kind: MachineKind, state: RunState) = load.runs.any { it.run.kind == kind && it.state == state }
    return when {
        has(MachineKind.Washer, RunState.Waiting) -> Stage.ToWash
        has(MachineKind.Washer, RunState.In) -> Stage.Washing
        has(MachineKind.Dryer, RunState.Waiting) -> Stage.ToDry
        has(MachineKind.Dryer, RunState.In) -> Stage.Drying
        else -> Stage.ToFold
    }
}

/** A released order that is in the shop after all (014 AS3-5). */
@Composable
fun PutBackSheet(busy: Boolean, problem: String?, onPutBack: (String) -> Unit, onBack: () -> Unit) = ConfirmSheet(
    title = stringResource(R.string.put_back_why),
    confirmLabel = stringResource(R.string.put_back),
    cancelLabel = stringResource(R.string.order_back),
    reasonLabel = stringResource(R.string.void_reason),
    busy = busy,
    problem = problem,
    onConfirm = { reason -> reason?.let(onPutBack) },
    onDismiss = onBack,
)

/** Each release that stands, with its own way back (028 AS4-9). */
@Composable
fun Releases(order: ShownOrder, nowMs: Long, timeZone: String, enabled: Boolean, onNotReleased: (OrderEntry) -> Unit) {
    val isWhole = order.now.stage == Stage.Released
    val notDone = if (isWhole) order.now.runs.filter { it.state == RunState.NotDone } else emptyList()
    order.now.releases.forEach { release ->
        val entry = release.entry
        val names = if (isWhole && order.now.releases.size == 1) null else namesOf(order, release.things).joinToString()
        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
            names?.let { Text(it, style = MaterialTheme.typography.titleSmall) }
            listOfNotNull(
                releasedText(entry.tsMs, entry.by, nowMs, timeZone),
                entry.reason?.let { stringResource(R.string.released_reason, it) },
            ).forEach { Text(it, style = MaterialTheme.typography.bodyMedium, color = AppColors.SecondaryText) }
            val label = stringResource(R.string.order_not_released)
            val spoken = names?.let { stringResource(R.string.order_for, label, it) } ?: label
            OutlinedPill(label, { onNotReleased(entry) }, Modifier.fillMaxWidth().semantics { contentDescription = spoken }, enabled = enabled)
        }
    }
    if (notDone.isNotEmpty()) {
        Text(stringResource(R.string.released_not_done, soldNames(order, notDone).joinToString()), style = MaterialTheme.typography.bodyMedium, color = AppColors.SecondaryText)
    }
}

/** "Released today, 2:05 PM, by Ana." */
@Composable
fun releasedText(ms: Long, by: String?, nowMs: Long, timeZone: String): String {
    val at = releasedAt(ms, nowMs, timeZone)
    return by?.let { stringResource(R.string.released_by, at, it) } ?: stringResource(R.string.released_at, at)
}
