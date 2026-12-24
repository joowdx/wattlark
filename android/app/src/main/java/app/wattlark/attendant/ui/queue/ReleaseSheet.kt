package app.wattlark.attendant.ui.queue

import androidx.annotation.PluralsRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.OrderEntry
import app.wattlark.attendant.api.QueueStep
import app.wattlark.attendant.queue.RunNow
import app.wattlark.attendant.queue.RunState
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.unmarked
import app.wattlark.attendant.ui.components.ConfirmSheet
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.theme.AppColors

/** An order that goes back before it is ready: says what is not done and asks why (014 AS3-3). */
@Composable
fun ReleaseSheet(order: ShownOrder, busy: Boolean, problem: String?, onRelease: (String) -> Unit, onBack: () -> Unit) {
    val open = order.now.unmarked
    ConfirmSheet(
        title = if (open.isEmpty()) stringResource(R.string.release_not_packed) else stringResource(R.string.release_open, soldText(open)),
        confirmLabel = stringResource(R.string.release_anyway),
        cancelLabel = stringResource(R.string.order_back),
        reasonLabel = stringResource(R.string.release_why),
        busy = busy,
        problem = problem,
        onConfirm = { reason -> reason?.let(onRelease) },
        onDismiss = onBack,
    )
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

/** What a released order still says, and its way back into the queue. */
@Composable
fun Released(order: ShownOrder, nowMs: Long, timeZone: String, enabled: Boolean, onNotReleased: () -> Unit) {
    val release = order.release
    val notDone = order.now.runs.filter { it.state == RunState.NotDone }
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        listOfNotNull(
            releasedText(order.now.sinceMs, release?.by, nowMs, timeZone),
            release?.reason?.let { stringResource(R.string.released_reason, it) },
            notDone.takeIf { it.isNotEmpty() }?.let { stringResource(R.string.released_not_done, soldText(it)) },
        ).forEach { Text(it, style = MaterialTheme.typography.bodyMedium, color = AppColors.SecondaryText) }
    }
    OutlinedPill(stringResource(R.string.order_not_released), onNotReleased, Modifier.fillMaxWidth(), enabled = enabled)
}

/** "Released today, 2:05 PM, by Ana." */
@Composable
fun releasedText(ms: Long, by: String?, nowMs: Long, timeZone: String): String {
    val at = releasedAt(ms, nowMs, timeZone)
    return by?.let { stringResource(R.string.released_by, at, it) } ?: stringResource(R.string.released_at, at)
}

/** What was sold of these runs: "Wash, 2 × Dry". */
@Composable
private fun soldText(runs: List<RunNow>): String {
    val (washes, dries) = runs.partition { it.run.kind == MachineKind.Washer }
    return listOfNotNull(countText(washes.size, R.plurals.sold_washes), countText(dries.size, R.plurals.sold_dries)).joinToString()
}

@Composable
private fun countText(count: Int, @PluralsRes text: Int): String? = if (count == 0) null else pluralStringResource(text, count, count)

/** The step that released it; its [OrderEntry.reason] is there when it was early or offline. */
private val ShownOrder.release: OrderEntry? get() = now.undoesNext?.takeIf { it.step == QueueStep.Released }
