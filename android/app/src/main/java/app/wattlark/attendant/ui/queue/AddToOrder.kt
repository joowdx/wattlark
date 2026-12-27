package app.wattlark.attendant.ui.queue

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.R
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.queue.ExtraDraft
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.ItemPhotos
import app.wattlark.attendant.ui.components.ItemRow
import app.wattlark.attendant.ui.components.PaymentChoice
import app.wattlark.attendant.ui.components.PickTiles
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.RowAddOns
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SheetHead
import app.wattlark.attendant.ui.components.ShopPicture
import app.wattlark.attendant.ui.components.Tile
import app.wattlark.attendant.ui.components.TileMark
import app.wattlark.attendant.ui.components.TileSteps
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.changeText
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.components.largeFont
import app.wattlark.attendant.ui.pay.TakePhoto
import app.wattlark.attendant.ui.sale.AddOnsTaken
import app.wattlark.attendant.ui.sale.ForWhich
import app.wattlark.attendant.ui.sale.ShortSupplies
import app.wattlark.attendant.ui.sale.TilesFoot
import app.wattlark.attendant.ui.sale.reasonText
import app.wattlark.attendant.ui.sale.refusedTile
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.picture

// Adding to an order that was sold already (024 US8): what is added, then how it is paid.

/** As at a sale, with what each single item has from before; its foot goes on to the payment. */
@Composable
internal fun AddOnsToOrder(sheet: QueueSheet.AddOns, currency: String, ownUnits: Boolean, problem: String?, adding: AddingToOrder, onGoOn: () -> Unit, onBack: () -> Unit) =
    AppSheet(onBack) {
        val draft = sheet.draft
        SheetHead(stringResource(R.string.add_ons), draft.of.name) { Picture(draft.item.picture, it) }
        if (draft.places.size > 1) ForWhich(draft.of.name, draft.places.map { it.number }, sheet.piece, adding::lookAt)
        Column(modifier = Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState()).padding(horizontal = ScreenMargin, vertical = 8.dp)) {
            WhatChanged(draft, currency, problem)
            PickTiles(draft.addOns.offered.map { tileOf(it, draft, sheet.piece, currency, adding) } + draft.addOns.refused.map { refusedTile(it) }, ownUnits)
        }
        TilesFoot(
            stringResource(R.string.add_ons_new),
            formatMoney(draft.totalMinor, currency),
            stringResource(R.string.add_ons_go_on),
            onGoOn,
            enabled = !draft.isEmpty,
        )
    }

@Composable
private fun tileOf(addOn: CatalogueItem, draft: ExtraDraft, piece: Int?, currency: String, adding: AddingToOrder): Tile {
    val isNew = draft.isNew(addOn, piece)
    val had = draft.had(addOn, piece)
    val each = draft.each(addOn)
    val counts = isNew && piece != null && !addOn.oneOnly
    return Tile(
        addOn,
        onTap = { adding.tap(addOn) },
        mark = when {
            counts -> TileMark.Taken(each.have(piece))
            isNew -> TileMark.Picked
            had -> TileMark.Had
            piece == null && draft.have(addOn) > 0 -> TileMark.Some(draft.have(addOn), draft.places.size)
            else -> TileMark.Free
        },
        price = formatMoney(addOn.priceMinor, currency),
        reason = draft.whyNotTapped(addOn, piece)?.let { reasonText(it, addOn) },
        note = if (had) stringResource(R.string.add_ons_had) else null,
        canTap = draft.free(addOn, piece).isNotEmpty(),
        steps = if (counts && piece != null) {
            TileSteps(onLess = { adding.less(addOn) }, onMore = { adding.more(addOn) }, canAdd = draft.canAdd(addOn, piece))
        } else {
            null
        },
    )
}

/** The new ones only, what they cost, and how they are paid; nothing of what the order had. */
@Composable
fun AddToOrderScreen(
    order: ShownOrder,
    sheet: QueueSheet.PayAddOns,
    state: QueueScreenState,
    viewModel: QueueViewModel,
    shop: Shop,
    icon: ShopPicture?,
    camera: TakePhoto,
) {
    val nowMs by viewModel.nowMs.collectAsStateWithLifecycle(order.order.soldMs)
    val draft = sheet.from.draft
    val payment = sheet.payment
    val amount = formatMoney(draft.totalMinor, shop.currency)
    val confirm = stringResource(R.string.sale_confirm, amount)
    val problem = state.problem?.let { queueProblemText(it, nowMs, shop) }
    val method = payment.method
    if (method != null) {
        PayByMethod(
            payment, method, draft.totalMinor, confirm, state.busy, problem, shop, icon, camera, viewModel::pay, viewModel::photographed, viewModel::add,
            changes = draft.addOns.changes.map { changeText(it, shop.currency) },
        )
        return
    }
    PaymentPage(
        stringResource(R.string.order_add_to, order.order.number),
        onBack = viewModel.adding::back,
        button = { WideButton(if (payment.isLater) stringResource(R.string.order_add_pay_later) else confirm, viewModel::add, it, busy = state.busy) },
    ) {
        ShortSupplies(state.shortSupplies)
        AmountOf(stringResource(R.string.sale_total), amount)
        WhatChanged(draft, shop.currency, problem)
        NewOnes(draft, shop.currency)
        PaymentChoice(payment, onCash = { viewModel.pay { cash() } }, onMethod = { viewModel.pay { by(it) } }, onLater = { viewModel.pay { later() } })
        if (!payment.isKnown) OnlyCashYet()
    }
}

/** Why it was not recorded, and what the owner changed meanwhile. */
@Composable
private fun WhatChanged(draft: ExtraDraft, currency: String, problem: String?) {
    val changes = draft.addOns.changes
    if (problem == null && changes.isEmpty()) return
    Column {
        problem?.let { ProblemText(it) }
        changes.forEach { Text(changeText(it, currency), style = MaterialTheme.typography.bodyMedium, color = AppColors.Warning) }
    }
}

/** Only the single items that get something new. */
@Composable
private fun NewOnes(draft: ExtraDraft, currency: String) = Column {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
    ) {
        if (!largeFont()) Picture(draft.item.picture, Modifier.size(52.dp))
        Text(draft.of.name, style = MaterialTheme.typography.titleSmall, modifier = Modifier.weight(1f))
    }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.underBought()) {
        draft.places.forEachIndexed { at, place ->
            val new = draft.addOns.ofPiece(at + 1)
            if (new.isNotEmpty()) PlainRow(draft.of.name, place.number.takeIf { draft.places.size > 1 || it > 1 }, RowAddOns(onOpen = null) { AddOnsTaken(new, currency) })
        }
    }
}

/** A single item, or one package, of which no photo is spoken here. */
@Composable
private fun PlainRow(name: String, number: Int?, addOns: RowAddOns) =
    ItemPhotos(ItemRow(listOfNotNull(name, number).joinToString(" "), number, photos = 0, lacksPhoto = false, why = null), onOpen = {}, onTake = null, onRemove = null, addOns = addOns) { _, _ -> }
