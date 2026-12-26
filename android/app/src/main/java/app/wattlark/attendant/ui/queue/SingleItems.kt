package app.wattlark.attendant.ui.queue

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.SoldAddOn
import app.wattlark.attendant.api.SoldItem
import app.wattlark.attendant.queue.Bought
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.queue.canChangePhotos
import app.wattlark.attendant.queue.onesOf
import app.wattlark.attendant.ui.components.PhotoChange
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.RowAddOns
import app.wattlark.attendant.ui.components.SoldPhotos
import app.wattlark.attendant.ui.components.largeFont
import app.wattlark.attendant.ui.components.quantityOf
import app.wattlark.attendant.ui.sale.AddOnRow
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.PriceListPictures

/** Opens the add-ons of one single item, by its number; null where nothing can be added (024 AS8-1). */
internal typealias OpenAddOns = ((piece: Int) -> Unit)?

/** The one indent of all that is under a thing that was bought; large text needs the width. */
@Composable
internal fun Modifier.underBought() = fillMaxWidth().padding(start = if (largeFont()) 0.dp else 40.dp)

/** A row for each single one of [item] that has photos or add-ons, or can get them. */
@Composable
internal fun SingleItems(item: SoldItem, order: ShownOrder, photos: OrderPhotos, problem: OrderPhotoProblem?, pictures: PriceListPictures, onAddOns: OpenAddOns) {
    val isOpen = order.canChangePhotos(item)
    val addOns = item.ownAddOns.groupBy { it.piece }
    val ones = order.order.onesOf(item).mapIndexed { at, one -> at + 1 to one }.filter { (piece, one) ->
        onAddOns != null || piece in addOns || one.saysAnything || one.place != null && (isOpen || one.place == problem?.place)
    }
    if (ones.isEmpty() && !item.changeWaiting) return
    Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.underBought().padding(vertical = 4.dp)) {
        ones.forEach { (piece, one) ->
            Column {
                val change = PhotoChange({ photos.take(order, one) }, { photos.take(order, one, replacing = it) }, { photos.remove(order, one, it) })
                SoldPhotos(one, photos.shown, change.takeIf { isOpen && one.place != null }, rowAddOns(piece, addOns[piece].orEmpty(), pictures, onAddOns))
                problem?.takeIf { it.place == one.place }?.let { ProblemText(photoProblemText(it.why)) }
            }
        }
        if (item.changeWaiting) Text(stringResource(R.string.order_photo_waiting), style = MaterialTheme.typography.bodySmall, color = AppColors.Warning)
    }
}

/** The add-ons of the packages themselves, which are with the first item of each. */
@Composable
internal fun PackageAddOns(bought: Bought, pictures: PriceListPictures, onAddOns: OpenAddOns) {
    val name = bought.inPackage?.name ?: return
    val addOns = bought.items.flatMap { it.addOns }.groupBy { it.piece }
    val count = bought.inPackage.quantity?.toInt() ?: addOns.keys.maxOrNull() ?: 0
    val pieces = (1..count).filter { onAddOns != null || it in addOns }
    if (pieces.isEmpty()) return
    Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.underBought().padding(vertical = 4.dp)) {
        pieces.forEach { piece ->
            rowAddOns(piece, addOns[piece].orEmpty(), pictures, onAddOns)?.let { PlainRow(name, piece.takeIf { count > 1 }, it) }
        }
    }
}

/** Null when it has none and cannot get any. */
private fun rowAddOns(piece: Int, had: List<SoldAddOn>, pictures: PriceListPictures, onAddOns: OpenAddOns): RowAddOns? =
    if (had.isEmpty() && onAddOns == null) null else RowAddOns(onAddOns?.let { open -> { open(piece) } }) { AddOnsHad(had, pictures) }

/** Without amounts, and one that was sold twice counts together: it matters what is to be done. */
@Composable
private fun AddOnsHad(had: List<SoldAddOn>, pictures: PriceListPictures) = Column {
    had.groupBy { it.itemId }.values.forEach { same ->
        val one = same.first()
        AddOnRow(pictures.of(one.itemId, one.itemKind), quantityOf(same.sumOf { it.quantity }, one.itemName))
    }
}

@Composable
private fun photoProblemText(why: OrderPhotoProblem.Why): String = when (why) {
    OrderPhotoProblem.Why.Closed -> stringResource(R.string.order_photo_started)
    OrderPhotoProblem.Why.ChangedElsewhere -> stringResource(R.string.order_photo_changed)
    OrderPhotoProblem.Why.AreAll -> stringResource(R.string.order_photo_most)
    OrderPhotoProblem.Why.Needed -> stringResource(R.string.order_photo_needed)
    OrderPhotoProblem.Why.TabletFull -> stringResource(R.string.problem_tablet_full)
    is OrderPhotoProblem.Why.Refused -> why.message ?: stringResource(R.string.queue_not_recorded)
}
