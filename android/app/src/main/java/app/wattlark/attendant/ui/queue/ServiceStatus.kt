package app.wattlark.attendant.ui.queue

import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import app.wattlark.attendant.R
import app.wattlark.attendant.queue.PartNow
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.queue.services
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.PillButton
import app.wattlark.attendant.ui.components.formatShopTimeSince
import app.wattlark.attendant.ui.components.quantityOf

/** "2 × Shoe cleaning", each name once. */
@Composable
fun serviceNames(order: ShownOrder): List<String> = order.order.services.map { quantityOf(it.quantity, it.name) }

/** "Shoe cleaning · To do", for where the laundry is told. */
@Composable
fun servicesBeside(order: ShownOrder, services: PartNow): String = "${serviceNames(order).joinToString()} · ${stringResource(services.stage.label)}"

/** Since when the services are at their stage. */
@Composable
fun serviceLine(services: PartNow, nowMs: Long, timeZone: String): Said {
    val since = formatShopTimeSince(services.sinceMs, nowMs, timeZone)
    return Said(
        when (services.stage) {
            Stage.InProgress -> stringResource(R.string.service_started_at, since)
            Stage.Ready -> stringResource(R.string.service_ready_since, since)
            else -> stringResource(R.string.service_since, since)
        },
    )
}

@get:StringRes
val ServiceAction.label: Int
    get() = when (this) {
        ServiceAction.Start -> R.string.service_start
        ServiceAction.Done -> R.string.service_done
        ServiceAction.Release -> R.string.order_release
        ServiceAction.ReleaseNow -> R.string.order_release_now
    }

/** What is next about the services of [order]; it says of which order, for several rows have the same button. */
@Composable
fun ServiceButton(order: ShownOrder, action: ServiceAction, onClick: () -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true) {
    val label = stringResource(action.label)
    val spoken = stringResource(R.string.order_for_number, label, order.order.number)
    val said = modifier.semantics { contentDescription = spoken }
    if (action == ServiceAction.ReleaseNow) OutlinedPill(label, onClick, said, enabled) else PillButton(label, onClick, said, enabled)
}
