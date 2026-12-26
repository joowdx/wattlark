package app.wattlark.attendant.ui.queue

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.R
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.queue.bags
import app.wattlark.attendant.ui.theme.AppColors

/** How far the opened order is: its stage, or of each part when it has both, and what the other one waits for (021 AS4-4). */
@Composable
fun PartsNow(order: ShownOrder, nowMs: Long, timeZone: String) {
    val hasBoth = order.parts.size > 1
    order.parts.forEach { part ->
        val stage = stringResource(order.now.of(part)!!.stage.label)
        Text(
            if (hasBoth) stringResource(R.string.part_stage, stringResource(part.label), stage.lowercase()) else stage,
            style = MaterialTheme.typography.titleSmall,
        )
        partLines(order, part, nowMs, timeZone).forEach { Text(it.shown, style = MaterialTheme.typography.bodyMedium, color = AppColors.SecondaryText) }
    }
    if (hasBoth) {
        notReady(order)?.let { Text(it, style = MaterialTheme.typography.labelLarge, color = AppColors.Warning) }
    }
}

@Composable
private fun partLines(order: ShownOrder, part: QueuePart, nowMs: Long, timeZone: String): List<Said> = when (part) {
    QueuePart.Laundry -> laundryLines(order, nowMs, withMachines = order.now.bags.size == 1)
    QueuePart.Services -> listOfNotNull(order.now.services?.let { serviceLine(it, nowMs, timeZone) })
}

/** The part that holds up the one that is ready. */
@Composable
private fun notReady(order: ShownOrder): String? = when (Stage.Ready) {
    order.now.stage -> null
    order.now.services?.stage -> stringResource(R.string.queue_laundry_not_ready)
    order.now.laundry?.stage -> openServices(order)
    else -> null
}
