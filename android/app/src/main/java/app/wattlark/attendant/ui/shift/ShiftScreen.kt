package app.wattlark.attendant.ui.shift

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Sale
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.records.ShownShift
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.PillButton
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.components.formatShopTime
import app.wattlark.attendant.ui.components.headerFade
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.HeaderColors
import app.wattlark.attendant.ui.theme.PriceListPictures

/** The Shift tab: the shift's facts, Close shift and Sign out, the orders paid or owed, then own sales with their state. */
@Composable
fun ShiftScreen(shown: ShownShift, state: ShiftScreenState, viewModel: ShiftViewModel) {
    val shop = state.shop ?: return
    val shift = shown.shift
    var menuFor by rememberSaveable { mutableStateOf<String?>(null) }
    val closeMenu = { menuFor = null }
    val menu = { id: String -> { menuFor = id } }
    LazyColumn(modifier = Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = 16.dp)) {
        item { ShiftHead(shown, state, shop, viewModel) }
        if (shift.earlier.isNotEmpty()) item { ListHead(stringResource(R.string.shift_earlier)) }
        items(shift.earlier, key = { it.id }) { PaymentRow(it, state.names[it.order.id], it.id in shown.waiting, shop, onOpen = { viewModel.showSold(it) }, onMenu = menu(it.id)) }
        if (shift.notPaid.isNotEmpty()) {
            item { ListHead(stringResource(R.string.shift_not_paid)) }
            items(shift.notPaid, key = { "unpaid ${it.order.id}" }) { UnpaidRow(it, state.names[it.order.id], shop, onOpen = { viewModel.showSold(it) }) }
        }
        if (shift.sales.isNotEmpty() && (shift.earlier.isNotEmpty() || shift.notPaid.isNotEmpty())) {
            item { ListHead(stringResource(R.string.shift_sales)) }
        }
        if (shift.sales.isEmpty()) {
            item { Text(stringResource(R.string.shift_no_sales), style = MaterialTheme.typography.bodyLarge, modifier = Modifier.padding(ScreenMargin)) }
        }
        items(shift.sales, key = { it.id }) { sale ->
            SaleRow(sale, sale.order?.let { state.names[it.id] }, sale.id in shown.waiting, shop, state.pictures, onOpen = { viewModel.showSold(sale) }, onMenu = menu(sale.id))
        }
    }
    shift.sales.find { it.id == menuFor }?.let { sale ->
        SaleActions(
            sale,
            shop,
            state.pictures,
            onPhoto = {
                closeMenu()
                sale.taken?.let(viewModel::showPhoto) ?: viewModel.showPhoto(sale)
            },
            onUndo = {
                closeMenu()
                sale.taken?.let { viewModel.show(ShiftSheet.UndoPayment(it)) }
            },
            onVoid = {
                closeMenu()
                viewModel.show(ShiftSheet.Void(sale))
            },
            onDismiss = closeMenu,
        )
    }
    shift.earlier.find { it.id == menuFor }?.let { payment ->
        PaymentActions(
            payment,
            shop,
            onPhoto = {
                closeMenu()
                viewModel.showPhoto(payment)
            },
            onUndo = {
                closeMenu()
                viewModel.show(ShiftSheet.UndoPayment(payment))
            },
            onDismiss = closeMenu,
        )
    }
}

@Composable
private fun ShiftHead(shown: ShownShift, state: ShiftScreenState, shop: Shop, viewModel: ShiftViewModel) {
    val shift = shown.shift
    val waiting = shown.waiting.size
    val sales = shift.sales.size
    val photosToSend = state.photosToSend
    Column(modifier = Modifier.headerFade(HeaderColors.Shift).topInset().padding(horizontal = ScreenMargin).padding(top = 32.dp)) {
        Mosaic(shift.sales, state.pictures, Modifier.align(Alignment.CenterHorizontally))
        Text(
            stringResource(R.string.shift_title),
            style = MaterialTheme.typography.headlineLarge,
            modifier = Modifier.padding(top = 16.dp, bottom = 6.dp).semantics { heading() },
        )
        Fact(stringResource(R.string.shift_opened, shift.openedBy.name, formatShopTime(shift.openedMs, shop.timeZone)))
        Fact(pluralStringResource(R.plurals.shift_float_and_sales, sales, formatMoney(shift.floatMinor, shop.currency), sales))
        val expected = stringResource(R.string.shift_expected_cash, formatMoney(shown.expectedMinor, shop.currency))
        Fact((listOf(expected) + shown.methods.map { "${it.name} ${formatMoney(it.totalMinor, shop.currency)}" }).joinToString(" · "))
        if (waiting > 0) Fact(pluralStringResource(R.plurals.shift_includes_waiting, waiting, waiting))
        if (photosToSend > 0) Fact(pluralStringResource(R.plurals.shift_photos_waiting, photosToSend, photosToSend))
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
            modifier = Modifier.fillMaxWidth().padding(top = 14.dp, bottom = 10.dp),
        ) {
            PillButton(stringResource(R.string.shift_close), { viewModel.show(ShiftSheet.Close) })
            OutlinedPill(stringResource(R.string.sign_out), { viewModel.show(ShiftSheet.SignOut) })
        }
    }
}

@Composable
private fun Fact(text: String) = Text(text, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryOnColor)

/** Decoration: the last four different items sold; other kinds fill the gaps. */
@Composable
private fun Mosaic(sales: List<Sale>, pictures: PriceListPictures, modifier: Modifier = Modifier) {
    val tiles = mosaicTiles(sales)
    Column(modifier = modifier.width(184.dp).clip(MaterialTheme.shapes.small)) {
        tiles.chunked(2).forEach { row ->
            Row {
                row.forEach { (kind, id) -> Picture(pictures.of(id, kind), Modifier.weight(1f)) }
            }
        }
    }
}

internal fun mosaicTiles(sales: List<Sale>): List<Pair<ItemKind, String>> {
    val sold = sales.sortedByDescending { it.tsMs }.flatMap { it.lines }.distinctBy { it.itemId }.take(4).map { it.itemKind to it.itemId }
    val order = listOf(ItemKind.Washer, ItemKind.Dryer, ItemKind.Product, ItemKind.Service)
    val (present, missing) = order.partition { kind -> sold.any { it.first == kind } }
    return (sold + (missing + present).map { it to "" }).take(4)
}
