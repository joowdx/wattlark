package app.wattlark.attendant.ui.offline

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.contact.ServerState
import app.wattlark.attendant.records.Answer
import app.wattlark.attendant.records.MadeTime
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SheetHead
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.components.formatShopTimeSince
import app.wattlark.attendant.ui.theme.AppColors
import kotlinx.coroutines.flow.combine

/** What the sheet shows; [since] is null when the server is there. */
private data class Waiting(val rows: List<WaitingRow>, val since: MadeTime?, val nowMs: Long, val shop: Shop?)

private fun AppContainer.waitingToSend() =
    combine(records.records, contact.state, cache.watch(Answer.ThisShop)) { records, state, shop ->
        Waiting(
            rows = waitingRows(records, clock.timesOf(records), session.active?.user?.id),
            since = (state as? ServerState.Away)?.let { clock.at(it.sinceMs) },
            nowMs = clock.now().ms,
            shop = shop?.value,
        )
    }

/** Every record that the server does not have yet, oldest first. There is nothing to press: all go by themselves. */
@Composable
fun WaitingSheet(container: AppContainer, onDismiss: () -> Unit) {
    val waiting by remember(container) { container.waitingToSend() }.collectAsStateWithLifecycle(null)
    // Read here: a sheet that is still opening can miss a change that only its content reads, and stay empty.
    val now = waiting
    AppSheet(onDismiss) {
        val shown = now ?: return@AppSheet
        val byItself = stringResource(R.string.waiting_by_itself)
        val since = shown.since?.let { stringResource(R.string.waiting_since, timeText(it, shown)) }
        SheetHead(stringResource(R.string.waiting_title), listOfNotNull(since, byItself).joinToString(" "))
        if (shown.rows.isEmpty()) {
            Text(
                stringResource(R.string.waiting_nothing),
                style = MaterialTheme.typography.bodyLarge,
                modifier = Modifier.padding(horizontal = ScreenMargin, vertical = 12.dp),
            )
        }
        LazyColumn { items(shown.rows, key = { it.key }) { WaitingLine(it, shown) } }
    }
}

@Composable
private fun WaitingLine(row: WaitingRow, shown: Waiting) {
    val what = stringResource(row.what)
    val time = timeText(row.time, shown)
    val amount = row.amountMinor?.let { minor -> shown.shop?.let { formatMoney(minor, it.currency) } }
    val spoken = listOfNotNull(what, time, row.attendant, amount).joinToString()
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        modifier = Modifier
            .fillMaxWidth()
            .clearAndSetSemantics { contentDescription = spoken }
            .heightIn(min = 56.dp)
            .padding(horizontal = ScreenMargin, vertical = 6.dp),
    ) {
        Column(modifier = Modifier.weight(1f)) {
            Text(what, style = MaterialTheme.typography.titleSmall)
            Text("$time · ${row.attendant}", style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText)
        }
        amount?.let { Text(it, style = MaterialTheme.typography.titleSmall) }
    }
}

/** With the date when it is not today, and "about" when the tablet cannot be sure. */
@Composable
private fun timeText(time: MadeTime, shown: Waiting): String {
    val text = formatShopTimeSince(time.ms, shown.nowMs, shown.shop?.timeZone.orEmpty())
    return if (time.certain) text else stringResource(R.string.time_about, text)
}
