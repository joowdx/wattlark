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
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.photos.ShownPhotos
import app.wattlark.attendant.queue.AddOnNames
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.queue.services
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.largeFont
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.LocalTablet
import app.wattlark.attendant.ui.theme.PriceListPictures

/**
 * The number, the name, how it is and what is still owed, all one control. [part] is the list that it is in; one that
 * was sought says where it is found when there are two lists ([saysWhere]). In the services its next step is a button of its own.
 */
@Composable
fun OrderRow(
    order: ShownOrder,
    part: QueuePart?,
    shop: Shop,
    nowMs: Long,
    pictures: PriceListPictures,
    photos: ShownPhotos,
    saysWhere: Boolean,
    onOpen: () -> Unit,
    onServe: () -> Unit,
) {
    val said = orderWords(order, part, shop, nowMs)
    val where = if (saysWhere) order.parts.map { stringResource(it.label) }.joinToString(stringResource(R.string.part_and)) else null
    val pictured = if (part == QueuePart.Laundry) order.order.photographedLaundry else order.order.services.ifEmpty { order.order.photographedLaundry }
    val counted = pictured.photosToShow.size.takeIf { it > 0 }?.let { pluralStringResource(R.plurals.queue_photos, it, it) }
    val warnings = moneyLines(order, shop.currency) + listOfNotNull(stringResource(R.string.sale_state_waiting).takeIf { order.unsent.isNotEmpty() })
    val spoken = listOfNotNull(stringResource(R.string.order_spoken, order.order.number), order.order.name, where) + said.spoken + warnings + listOfNotNull(counted)
    WithService(order.takeIf { part == QueuePart.Services }, onServe) { modifier ->
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(16.dp),
            modifier = modifier
                .fillMaxWidth()
                .clickable(role = Role.Button, onClick = onOpen)
                .semantics { contentDescription = spoken.joinToString(", ") }
                .heightIn(min = 64.dp)
                .padding(horizontal = ScreenMargin, vertical = 8.dp),
        ) {
            Text(
                order.order.number.toString(),
                style = MaterialTheme.typography.headlineLarge,
                modifier = Modifier.widthIn(min = NumberWidth).clearAndSetSemantics {},
            )
            Column(modifier = Modifier.weight(1f).clearAndSetSemantics {}) {
                order.order.name?.let { Text(it, style = MaterialTheme.typography.titleMedium) }
                where?.let { Text(it, style = MaterialTheme.typography.labelLarge, color = AppColors.SecondaryOnColor) }
                if (said.names.isNotEmpty()) TwoLines(said.names)
                if (said.addOns.all.isNotEmpty()) Text(addOnsText(said.addOns), style = MaterialTheme.typography.bodyMedium, fontWeight = FontWeight.SemiBold)
                said.lines.forEach { Text(it.shown, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryText) }
                warnings.forEach { Text(it, style = MaterialTheme.typography.labelLarge, color = AppColors.Warning) }
            }
            if (pictured.isNotEmpty()) SoldPicture(pictured, pictures, photos, Modifier.clearAndSetSemantics {})
        }
    }
}

private val NumberWidth = 52.dp

/** The next step of the services of [order]: at the end of [row] on a tablet, and otherwise below its text. */
@Composable
private fun WithService(order: ShownOrder?, onServe: () -> Unit, row: @Composable (Modifier) -> Unit) {
    val next = order?.nextService
    when {
        next == null -> row(Modifier)
        LocalTablet.current && !largeFont() -> Row(verticalAlignment = Alignment.CenterVertically) {
            row(Modifier.weight(1f))
            ServiceButton(order, next, onServe, Modifier.padding(end = ScreenMargin).widthIn(min = 144.dp))
        }
        else -> Column {
            row(Modifier)
            ServiceButton(order, next, onServe, Modifier.padding(start = ScreenMargin + NumberWidth + 16.dp, end = ScreenMargin, bottom = 8.dp))
        }
    }
}

/** An order is once in the queue; a released one may have a number that is in use again. */
internal val ShownOrder.rowKey: Any get() = if (now.stage == Stage.Released) "released ${order.id}" else order.number

/** "Sole Unyellowing, New laces and 2 more". */
@Composable
private fun addOnsText(names: AddOnNames): String =
    names.shown.joinToString().let { if (names.more == 0) it else stringResource(R.string.queue_add_ons_more, it, names.more) }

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
