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
import app.wattlark.attendant.photos.ShownPhotos
import app.wattlark.attendant.queue.BoughtPackage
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

/** What opens the add-ons of one single item, by its number; null where nothing can be added, as to one that went home (024 AS8-1). */
internal typealias OpenAddOns = (piece: Int) -> (() -> Unit)?

/** The one indent of all that is under a thing that was bought; large text needs the width. */
@Composable
internal fun Modifier.underBought() = fillMaxWidth().padding(start = if (largeFont()) 0.dp else 40.dp)

/** A row for each single one of [item] that has photos or add-ons, or can get them. */
@Composable
internal fun SingleItems(item: SoldItem, order: ShownOrder, photos: OrderPhotos, problem: OrderPhotoProblem?, pictures: PriceListPictures, onAddOns: OpenAddOns) {
    val addOns = item.ownAddOns.groupBy { it.piece }
    val ones = order.order.onesOf(item).mapIndexed { at, one -> at + 1 to one }.filter { (piece, one) ->
        onAddOns(piece) != null || piece in addOns || one.saysAnything || one.place != null && (order.canChangePhotos(item, one) || one.place == problem?.place)
    }
    if (ones.isEmpty() && !item.changeWaiting) return
    Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.underBought().padding(vertical = 4.dp)) {
        ones.forEach { (piece, one) ->
            Column {
                val change = PhotoChange({ photos.take(order, one) }, { photos.take(order, one, replacing = it) }, { photos.remove(order, one, it) })
                SoldPhotos(one, photos.shown, change.takeIf { order.canChangePhotos(item, one) }, rowAddOns(piece, addOns[piece].orEmpty(), pictures, onAddOns))
                problem?.takeIf { it.place == one.place }?.let { ProblemText(photoProblemText(it.why)) }
            }
        }
        if (item.changeWaiting) Text(stringResource(R.string.order_photo_waiting), style = MaterialTheme.typography.bodySmall, color = AppColors.Warning)
    }
}

/** A row for each single package that has photos or add-ons of its own, or can get add-ons. */
@Composable
internal fun SinglePackages(bought: BoughtPackage, pictures: PriceListPictures, photos: ShownPhotos, onAddOns: OpenAddOns) {
    val addOns = bought.addOns.groupBy { it.piece }
    val ones = bought.ones.mapIndexed { at, one -> at + 1 to one }.filter { (piece, one) -> onAddOns(piece) != null || piece in addOns || one.saysAnything }
    if (ones.isEmpty()) return
    Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.underBought().padding(vertical = 4.dp)) {
        ones.forEach { (piece, one) -> SoldPhotos(one, photos, addOns = rowAddOns(piece, addOns[piece].orEmpty(), pictures, onAddOns)) }
    }
}

/** Null when it has none and cannot get any. */
private fun rowAddOns(piece: Int, had: List<SoldAddOn>, pictures: PriceListPictures, onAddOns: OpenAddOns): RowAddOns? =
    onAddOns(piece).let { open -> if (had.isEmpty() && open == null) null else RowAddOns(open) { AddOnsHad(had, pictures) } }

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
