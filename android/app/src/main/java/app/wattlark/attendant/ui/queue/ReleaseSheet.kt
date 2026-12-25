package app.wattlark.attendant.ui.queue

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.queue.RunState
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.queue.unfinishedServices
import app.wattlark.attendant.queue.unmarked
import app.wattlark.attendant.ui.components.ConfirmSheet
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.quantityOf
import app.wattlark.attendant.ui.theme.AppColors

/** An order that goes back before it is ready: says what is not done and asks why (014 AS3-3, 021 FR-019). */
@Composable
fun ReleaseSheet(order: ShownOrder, busy: Boolean, problem: String?, onRelease: (String) -> Unit, onBack: () -> Unit) {
    ConfirmSheet(
        title = listOfNotNull(openLaundry(order), openServices(order)).joinToString(" "),
        confirmLabel = stringResource(R.string.release_anyway),
        cancelLabel = stringResource(R.string.order_back),
        reasonLabel = stringResource(R.string.release_why),
        busy = busy,
        problem = problem,
        onConfirm = { reason -> reason?.let(onRelease) },
        onDismiss = onBack,
    )
}

/** Null when it is packed, or none was sold. */
@Composable
private fun openLaundry(order: ShownOrder): String? {
    if ((order.now.laundry?.stage ?: Stage.Ready) >= Stage.Ready) return null
    val open = order.now.unmarked
    return if (open.isEmpty()) stringResource(R.string.release_not_packed) else stringResource(R.string.release_open, soldNames(order, open).joinToString())
}

/** "Not finished yet: Shoe cleaning." */
@Composable
fun openServices(order: ShownOrder): String? =
    order.unfinishedServices.map { quantityOf(it.quantity, it.name) }.takeIf { it.isNotEmpty() }?.let { stringResource(R.string.release_not_finished, it.joinToString()) }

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
            notDone.takeIf { it.isNotEmpty() }?.let { stringResource(R.string.released_not_done, soldNames(order, it).joinToString()) },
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
