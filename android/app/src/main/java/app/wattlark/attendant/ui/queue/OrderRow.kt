package app.wattlark.attendant.ui.queue

import androidx.compose.foundation.border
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
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.photos.ShownPhotos
import app.wattlark.attendant.queue.AddOnNames
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.Stage
import app.wattlark.attendant.queue.singlesOf
import app.wattlark.attendant.ui.components.PillButton
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.largeFont
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.LocalTablet
import app.wattlark.attendant.ui.theme.PillShape
import app.wattlark.attendant.ui.theme.PriceListPictures

/**
 * The number, the name, how it is and what is still owed, all one control. [listed] is what of it the row is about; one that
 * was sought says where it is found when there are several lists ([saysWhere]). In a queue its next step is a button of its own.
 */
@Composable
fun OrderRow(
    order: ShownOrder,
    listed: Listed,
    shop: Shop,
    nowMs: Long,
    pictures: PriceListPictures,
    photos: ShownPhotos,
    saysWhere: Boolean,
    onOpen: () -> Unit,
    onServe: (queueId: String, step: String) -> Unit,
) {
    val said = orderWords(order, listed, shop, nowMs)
    val where = if (saysWhere) partNames(order).joinToString(stringResource(R.string.part_and)) else null
    val pictured = order.pictured(listed)
    val counted = pictured.photosToShow.size.takeIf { it > 0 }?.let { pluralStringResource(R.plurals.queue_photos, it, it) }
    val warnings = moneyLines(order, shop.currency) + listOfNotNull(stringResource(R.string.sale_state_waiting).takeIf { order.unsent.isNotEmpty() })
    val spoken = listOfNotNull(stringResource(R.string.order_spoken, order.order.number), order.order.name, where) + said.spoken + warnings + listOfNotNull(counted)
    WithNext(order, listed, onServe) { modifier ->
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
                said.tags.forEach { Tag(it) }
                warnings.forEach { Text(it, style = MaterialTheme.typography.labelLarge, color = AppColors.Warning) }
            }
            if (pictured.isNotEmpty()) SoldPicture(pictured, pictures, photos, Modifier.clearAndSetSemantics {})
        }
    }
}

private val NumberWidth = 52.dp

@Composable
private fun Tag(text: String) = Text(
    text,
    style = MaterialTheme.typography.labelLarge,
    modifier = Modifier.padding(top = 4.dp).border(1.dp, AppColors.Edge, PillShape).padding(horizontal = 10.dp, vertical = 2.dp),
)

@Composable
private fun partNames(order: ShownOrder): List<String> =
    listOfNotNull(order.now.laundry?.let { stringResource(R.string.part_laundry) }) + order.now.queues.map { it.queue.name }

/** Only what the row is about, each with its own photos. */
private fun ShownOrder.pictured(listed: Listed): List<SoldItem> {
    val things = when (listed) {
        Listed.Laundry -> return order.photographedLaundry
        Listed.Whole -> now.things
        is Listed.In -> now.partOf(listed.queueId)?.things.orEmpty().filter { !it.isHere || listed.step == null || it.step == listed.step }
            .let { all -> all.filter { it.isHere }.ifEmpty { all } }.map { it.thing }
    }
    return order.singlesOf(things).map { it.pictured }.ifEmpty { order.photographedLaundry }
}

/** The next step of what is at one step of a queue: at the end of [row] on a tablet, and otherwise below its text. */
@Composable
private fun WithNext(order: ShownOrder, listed: Listed, onServe: (String, String) -> Unit, row: @Composable (Modifier) -> Unit) {
    val at = listed as? Listed.In
    val queue = at?.let { order.now.partOf(it.queueId)?.queue }
    if (queue == null || at.step == null) return row(Modifier)
    val label = nextLabel(queue, at.step)
    val spoken = stringResource(R.string.order_for_number, label, order.order.number)
    val button = @Composable { modifier: Modifier ->
        PillButton(label, { onServe(at.queueId, at.step) }, modifier.semantics { contentDescription = spoken })
    }
    if (LocalTablet.current && !largeFont()) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            row(Modifier.weight(1f))
            button(Modifier.padding(end = ScreenMargin).widthIn(min = 144.dp, max = 240.dp))
        }
    } else {
        Column {
            row(Modifier)
            button(Modifier.padding(start = ScreenMargin + NumberWidth + 16.dp, end = ScreenMargin, bottom = 8.dp))
        }
    }
}

/** An order is once in the queue; a released one may have a number that is in use again. */
internal val ShownOrder.rowKey: Any get() = if (now.stage == Stage.Released) "released ${order.id}" else order.number

/** "Sole Unyellowing, New laces and 2 more". */
@Composable
private fun addOnsText(names: AddOnNames): String =
    names.shown.joinToString().let { if (names.more == 0) it else stringResource(R.string.queue_add_ons_more, it, names.more) }

/** As many of [names] as have room in two lines, but the first one whole, and then how many more there are. */
@Composable
private fun TwoLines(names: List<String>) = BoxWithConstraints {
    val style = MaterialTheme.typography.bodyMedium
    val measurer = rememberTextMeasurer()
    val room = Constraints(maxWidth = constraints.maxWidth)
    val shown = (names.size downTo 2).firstOrNull { measurer.measure(names.take(it).joinToString(), style, constraints = room).lineCount <= 2 } ?: 1
    Column {
        Text(names.take(shown).joinToString(), style = style)
        if (shown < names.size) Text(stringResource(R.string.queue_more, names.size - shown), style = style)
    }
}
