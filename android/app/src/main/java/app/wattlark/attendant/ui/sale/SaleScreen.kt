package app.wattlark.attendant.ui.sale

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyGridScope
import androidx.compose.foundation.lazy.grid.LazyGridState
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.wattlark.attendant.R
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.sale.lineOf
import app.wattlark.attendant.ui.components.Account
import app.wattlark.attendant.ui.components.ItemCard
import app.wattlark.attendant.ui.components.KindChips
import app.wattlark.attendant.ui.components.MachineServiceCard
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.PackageCard
import app.wattlark.attendant.ui.components.SaleBar
import app.wattlark.attendant.ui.components.ScreenHeader
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.Skeleton
import app.wattlark.attendant.ui.components.StatusBanner
import app.wattlark.attendant.ui.components.formatShopTimeSince
import app.wattlark.attendant.ui.components.headerFade
import app.wattlark.attendant.ui.components.largeFont
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.HeaderColors
import app.wattlark.attendant.ui.theme.ItemPicture
import app.wattlark.attendant.ui.theme.LocalMotionAllowed
import app.wattlark.attendant.ui.theme.LocalPictureSet
import app.wattlark.attendant.ui.theme.LocalTablet
import app.wattlark.attendant.ui.theme.MOTION_MS
import kotlin.time.Duration.Companion.minutes
import app.wattlark.attendant.ui.update.UpdateBanner
import app.wattlark.attendant.update.AppUpdate
import kotlinx.coroutines.delay

/** The Sell tab: the search and what it finds, or chips and the items of each kind in the owner's order, and the sale bar. */
@Composable
fun SaleScreen(viewModel: SaleViewModel, update: AppUpdate, shop: Shop, account: Account, grid: LazyGridState, snackbar: SnackbarHostState) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val states by viewModel.machineStates.collectAsStateWithLifecycle(MachineStates.NotKnown)
    val motion = LocalMotionAllowed.current
    val currency = shop.currency
    val found = state.found

    Column(modifier = Modifier.fillMaxSize()) {
        Box(modifier = Modifier.weight(1f)) {
            LazyVerticalGrid(
                columns = columns(),
                state = grid,
                contentPadding = PaddingValues(start = ScreenMargin, end = ScreenMargin, bottom = ScreenMargin),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalArrangement = Arrangement.spacedBy(if (found == null) 16.dp else 4.dp),
                modifier = Modifier.fillMaxSize(),
            ) {
                wide("head") { Head(state, viewModel, update, shop, account) }
                if (found == null) {
                    state.sections.forEach { kinds ->
                        when (val kind = kinds.first()) {
                            ItemKind.Washer, ItemKind.Dryer -> wide("machines $kind") { ServiceCards(kinds, state, states, viewModel, currency) }
                            ItemKind.Package -> wide(kind.name) { PackageCards(state, viewModel, currency) }
                            ItemKind.Service -> section(R.string.kind_services, kind, state, viewModel, currency)
                            ItemKind.Product -> section(R.string.kind_products, kind, state, viewModel, currency)
                        }
                    }
                } else {
                    found(found, state, viewModel, currency)
                }
            }
            SnackbarHost(snackbar, modifier = Modifier.align(Alignment.BottomCenter))
        }
        AnimatedVisibility(
            visible = state.lines.isNotEmpty(),
            enter = if (motion) fadeIn(tween(MOTION_MS)) else EnterTransition.None,
            exit = if (motion) fadeOut(tween(MOTION_MS)) else ExitTransition.None,
        ) {
            SaleBar(state.lines, state.count, state.totalMinor, currency, viewModel::openSheet, Modifier.padding(8.dp))
        }
    }
    if (!state.sheetOpen) OpenVariants(state, viewModel, currency)
}

/** Three cards in a row on a phone, two from 150 % font size, more on a tablet. */
@Composable
private fun columns(): GridCells = when {
    LocalTablet.current -> GridCells.Adaptive(if (largeFont()) 220.dp else 150.dp)
    largeFont() -> GridCells.Fixed(2)
    else -> GridCells.Adaptive(98.dp)
}

private fun LazyGridScope.wide(key: String, content: @Composable () -> Unit) =
    item(key = key, span = { GridItemSpan(maxLineSpan) }) { content() }

private fun LazyGridScope.section(title: Int, kind: ItemKind, state: SaleScreenState, viewModel: SaleViewModel, currency: String) {
    val cards = state.sellCards.filter { it.item.kind == kind }
    wide(kind.name) { SectionTitle(title) }
    items(cards, key = { it.familyId ?: it.item.id }) { card ->
        val hasOne = card.familyId != null || state.oneOf(card.item) != null
        ItemCard(state.shown(card), currency, state.inSale(card), state.unitsAreOwn, enabled = hasOne, onClick = { viewModel.tap(card) })
    }
}

private fun LazyGridScope.found(items: List<CatalogueItem>, state: SaleScreenState, viewModel: SaleViewModel, currency: String) {
    if (items.isEmpty()) wide("nothing found") { NothingFound(state.searched) }
    items(items, key = { it.id }, span = { GridItemSpan(maxLineSpan) }) { item ->
        FoundRow(state.shown(item), currency, state.inSale(item), state.unitsAreOwn, enabled = state.oneOf(item) != null, onClick = { viewModel.tap(item) })
    }
}

@Composable
private fun SectionTitle(title: Int) = Text(stringResource(title), style = MaterialTheme.typography.titleLarge, modifier = Modifier.semantics { heading() })

@Composable
private fun Head(state: SaleScreenState, viewModel: SaleViewModel, update: AppUpdate, shop: Shop, account: Account) {
    val searching = state.found != null
    Column(verticalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.headerFade(if (searching) HeaderColors.Sell else state.filter.headerColor, bleed = ScreenMargin).topInset()) {
        Column {
            ScreenHeader(stringResource(R.string.sale_title), account = account)
            SearchField(state.searched, viewModel::search)
        }
        UpdateBanner(update)
        if (!searching) KindChips(state.filters, state.filter, viewModel::filter)
        state.pricesFromMs?.let { PricesFrom(it, viewModel, shop.timeZone) }
        state.banner?.let { StatusBanner(it) }
        when {
            state.loading -> {
                Skeleton(116, columns = 2)
                Skeleton(150, 150, columns = 3)
            }
            state.catalogue == null -> OutlinedPill(stringResource(R.string.try_again), { viewModel.loadCatalogue() })
            state.items.isEmpty() -> Text(stringResource(R.string.sale_empty), style = MaterialTheme.typography.bodyLarge)
        }
    }
}

/** How old the prices are while the server is away. */
@Composable
private fun PricesFrom(receivedMs: Long, viewModel: SaleViewModel, timeZone: String) {
    val nowMs by produceState(receivedMs, receivedMs) {
        while (true) {
            value = viewModel.nowMs()
            delay(1.minutes)
        }
    }
    Text(
        stringResource(R.string.prices_from, formatShopTimeSince(receivedMs, nowMs, timeZone)),
        style = MaterialTheme.typography.bodySmall,
        color = AppColors.SecondaryOnColor,
    )
}

@Composable
private fun PackageCards(state: SaleScreenState, viewModel: SaleViewModel, currency: String) {
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        SectionTitle(R.string.kind_packages)
        TwoInARow(state.items.filter { it.kind == ItemKind.Package }) { item, modifier ->
            val parts = remember(state.catalogue, item) { state.catalogue?.lineOf(item)?.parts.orEmpty() }
            PackageCard(item, parts, currency, state.inSale(item), enabled = state.oneOf(item) != null, onClick = { viewModel.tap(item) }, modifier)
        }
    }
}

@Composable
private fun ServiceCards(kinds: List<ItemKind>, state: SaleScreenState, states: MachineStates, viewModel: SaleViewModel, currency: String) {
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        TwoInARow(state.items.filter { it.kind in kinds }) { item, modifier ->
            MachineServiceCard(
                item,
                currency,
                state.inSale(item),
                state.machinesFor(item),
                states,
                onClick = { viewModel.tap(item) },
                modifier = modifier,
            )
        }
    }
}

/** Two side by side, or one under the other from 150 % font size. */
@Composable
private fun TwoInARow(items: List<CatalogueItem>, card: @Composable (CatalogueItem, Modifier) -> Unit) {
    items.chunked(if (largeFont()) 1 else 2).forEach { row ->
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.height(IntrinsicSize.Max)) {
            row.forEach { item -> card(item, Modifier.weight(1f).fillMaxHeight()) }
        }
    }
}

private fun SaleScreenState.inSale(item: CatalogueItem): Long = lines.filter { it.item.id == item.id }.sumOf { it.quantity }

private val KindFilter.headerColor: Color
    @Composable get() = when (this) {
        KindFilter.All -> HeaderColors.Sell
        KindFilter.Wash -> plainColor(ItemKind.Washer)
        KindFilter.Dry -> plainColor(ItemKind.Dryer)
        KindFilter.Packages -> plainColor(ItemKind.Package)
        KindFilter.Products -> plainColor(ItemKind.Product)
        KindFilter.Services -> plainColor(ItemKind.Service)
    }

@Composable
private fun plainColor(kind: ItemKind) = LocalPictureSet.current.colors(ItemPicture(kind)).dark
