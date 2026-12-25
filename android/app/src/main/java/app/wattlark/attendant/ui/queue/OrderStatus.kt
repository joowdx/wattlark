package app.wattlark.attendant.ui.queue

import androidx.annotation.PluralsRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.R
import app.wattlark.attendant.api.LoadState
import app.wattlark.attendant.api.MachineKind
import app.wattlark.attendant.api.OrderVoid
import app.wattlark.attendant.queue.RunNow
import app.wattlark.attendant.queue.RunState
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.components.formatShopTime
import app.wattlark.attendant.ui.components.formatShopTimeSince
import kotlin.time.Duration.Companion.milliseconds

/** One line for the eye, and the same for a screen reader. */
data class Said(val shown: String, val spoken: String = shown)

@Composable
fun nameOf(order: OrderLabel): String = listOfNotNull(order.number.toString(), order.name).joinToString(" ")

/** What the machines and the steps say of an order: how many are started, where each is, or how long it waits. */
@Composable
fun statusLines(order: ShownOrder, nowMs: Long, timeZone: String): List<Said> {
    if (order.now.stage == Stage.Released) return listOf(Said(stringResource(R.string.queue_released, releasedAt(order.now.sinceMs, nowMs, timeZone))))
    val inside = order.now.runs.filter { it.state == RunState.In }
    val waiting = nowMs - order.now.sinceMs
    return listOfNotNull(
        startedLine(order.now.runs, MachineKind.Washer, R.plurals.queue_washes_started),
        startedLine(order.now.runs, MachineKind.Dryer, R.plurals.queue_dries_started),
    ) + inside.map { machineLine(it, order, nowMs) } + listOfNotNull(
        Said(stringResource(R.string.queue_waiting, shortSpan(waiting)), stringResource(R.string.queue_waiting, spokenSpan(waiting)))
            .takeIf { inside.isEmpty() },
    )
}

/** "1 of 2 washes started", while some are and some are not. */
@Composable
private fun startedLine(runs: List<RunNow>, kind: MachineKind, @PluralsRes text: Int): Said? {
    val all = runs.filter { it.run.kind == kind && it.state != RunState.NotDone }
    val started = all.count { it.state != RunState.Waiting }
    return if (started in 1 until all.size) Said(pluralStringResource(text, all.size, started, all.size)) else null
}

@Composable
private fun machineLine(run: RunNow, order: ShownOrder, nowMs: Long): Said {
    val machine = run.machine ?: return Said("")
    val load = order.machines.find { it.id == machine.id }
    return when {
        load == null || load.oldRunUntilMs.let { it != null && nowMs < it } -> Said(machine.name)
        load.again -> Said(stringResource(R.string.queue_again, machine.name))
        load.state == LoadState.Running -> Said(stringResource(R.string.queue_running, machine.name))
        load.state == LoadState.Finished -> (nowMs - load.sinceMs).let { ago ->
            Said(
                stringResource(R.string.queue_finished, machine.name, shortSpan(ago)),
                stringResource(R.string.queue_finished, machine.name, spokenSpan(ago)),
            )
        }
        else -> Said(machine.name)
    }
}

/** "today, 2:05 PM", or with the date of another day. */
@Composable
fun releasedAt(ms: Long, nowMs: Long, timeZone: String): String {
    val at = formatShopTimeSince(ms, nowMs, timeZone)
    return if (at == formatShopTime(ms, timeZone)) stringResource(R.string.released_today, at) else at
}

/** What needs an eye on the money: not paid, or a void. */
@Composable
fun moneyLines(order: ShownOrder, currency: String): List<String> = listOfNotNull(
    order.order.owedMinor?.let { stringResource(R.string.order_not_paid, formatMoney(it, currency)) },
    when (order.order.void) {
        OrderVoid.Requested -> stringResource(R.string.queue_void_requested)
        OrderVoid.Voided -> stringResource(R.string.queue_voided)
        null -> null
    },
)

/** "0 min", "12 min", "3 h 20 min", "2 d 4 h". */
@Composable
private fun shortSpan(ms: Long): String = ms.coerceAtLeast(0).milliseconds.toComponents { days, hours, minutes, _, _ ->
    when {
        days > 0 -> stringResource(R.string.span_days, days, hours)
        hours > 0 -> stringResource(R.string.span_hours, hours, minutes)
        else -> stringResource(R.string.span_minutes, minutes)
    }
}

/** The same in whole words: "3 hours 20 minutes". */
@Composable
private fun spokenSpan(ms: Long): String = ms.coerceAtLeast(0).milliseconds.toComponents { hours, minutes, _, _ ->
    val said = listOfNotNull(
        hours.toInt().takeIf { it > 0 }?.let { pluralStringResource(R.plurals.span_spoken_hours, it, it) },
        minutes.takeIf { it > 0 || hours == 0L }?.let { pluralStringResource(R.plurals.span_spoken_minutes, it, it) },
    )
    said.joinToString(" ")
}
