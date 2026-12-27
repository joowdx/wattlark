package app.wattlark.attendant.ui.queue

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.formatShopDay
import app.wattlark.attendant.ui.components.shopDay
import app.wattlark.attendant.ui.theme.AppColors
import java.time.LocalDate

/** Below all others what went back to its customers, the last first: today's, or by day with the earlier ones (021 FR-020). */
fun LazyListScope.releasedGroup(state: QueueScreenState, nowMs: Long, timeZone: String, onEarlier: () -> Unit, row: @Composable (ShownOrder) -> Unit) {
    val days = state.releasedByDay(nowMs, timeZone)
    item(key = Stage.Released) {
        StageHead({ StageSign(Stage.Released) }, stringResource(if (state.earlier) R.string.stage_released else R.string.released_today_title), days.sumOf { it.second.size })
    }
    if (days.isEmpty()) item(key = "none released") { NoneReleased(state.earlier) }
    days.forEach { (day, orders) ->
        if (state.earlier) item(key = "released on $day") { DayHead(day, isToday = day == shopDay(nowMs, timeZone)) }
        items(orders, key = { "out ${it.rowKey}" }) { row(it) }
    }
    if (!state.earlier) {
        item(key = "earlier") {
            OutlinedPill(stringResource(R.string.released_show_earlier), onEarlier, Modifier.fillMaxWidth().padding(horizontal = ScreenMargin, vertical = 12.dp))
        }
    }
}

@Composable
private fun NoneReleased(earlier: Boolean) = Text(
    stringResource(if (earlier) R.string.released_none_earlier else R.string.released_none_today),
    style = MaterialTheme.typography.bodyLarge,
    color = AppColors.SecondaryText,
    modifier = Modifier.padding(horizontal = ScreenMargin, vertical = 8.dp),
)

@Composable
private fun DayHead(day: LocalDate, isToday: Boolean) = Text(
    if (isToday) stringResource(R.string.released_day_today) else formatShopDay(day),
    style = MaterialTheme.typography.titleSmall,
    color = AppColors.SecondaryText,
    modifier = Modifier.padding(horizontal = ScreenMargin).padding(top = 12.dp, bottom = 4.dp).semantics { heading() },
)
