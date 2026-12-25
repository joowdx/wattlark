package app.wattlark.attendant.ui.queue

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.queue.unmarked
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.theme.AppColors

/** One control: the number, the name, where the clothes are and what is still owed. */
@Composable
fun OrderRow(order: ShownOrder, shop: Shop, nowMs: Long, onOpen: () -> Unit) {
    val names = soldNames(order, order.now.unmarked)
    val lines = statusLines(order, nowMs, shop.timeZone)
    val warnings = moneyLines(order, shop.currency) + listOfNotNull(stringResource(R.string.sale_state_waiting).takeIf { order.unsent.isNotEmpty() })
    val stage = order.now.stage.takeUnless { it == Stage.Released }
    val spoken = listOfNotNull(
        stringResource(R.string.order_spoken, order.order.number),
        order.order.name,
        stage?.let { stringResource(it.label).lowercase() },
    ) + names + lines.map { it.spoken } + warnings
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
        modifier = Modifier
            .fillMaxWidth()
            .clickable(role = Role.Button, onClick = onOpen)
            .semantics { contentDescription = spoken.joinToString(", ") }
            .heightIn(min = 64.dp)
            .padding(horizontal = ScreenMargin, vertical = 8.dp),
    ) {
        Text(
            order.order.number.toString(),
            style = MaterialTheme.typography.headlineLarge,
            modifier = Modifier.widthIn(min = 52.dp).clearAndSetSemantics {},
        )
        Column(modifier = Modifier.weight(1f).clearAndSetSemantics {}) {
            order.order.name?.let { Text(it, style = MaterialTheme.typography.titleMedium) }
            if (names.isNotEmpty()) TwoLines(names)
            lines.forEach { Text(it.shown, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText) }
            warnings.forEach { Text(it, style = MaterialTheme.typography.labelLarge, color = AppColors.Warning) }
        }
    }
}

/** As many of [names] as have room in two lines, and then how many more there are. */
@Composable
private fun TwoLines(names: List<String>) = BoxWithConstraints {
    val style = MaterialTheme.typography.bodyMedium
    val measurer = rememberTextMeasurer()
    val room = Constraints(maxWidth = constraints.maxWidth)
    val shown = (names.size downTo 2).firstOrNull { measurer.measure(names.take(it).joinToString(), style, constraints = room).lineCount <= 2 } ?: 1
    Column {
        Text(names.take(shown).joinToString(), style = style, maxLines = 2, overflow = TextOverflow.Ellipsis)
        if (shown < names.size) Text(stringResource(R.string.queue_more, names.size - shown), style = style)
    }
}
