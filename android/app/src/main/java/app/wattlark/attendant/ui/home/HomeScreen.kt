package app.wattlark.attendant.ui.home

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Shift
import app.wattlark.attendant.ui.components.Status
import app.wattlark.attendant.ui.components.StatusBanner
import app.wattlark.attendant.ui.sale.SaleScreen
import app.wattlark.attendant.ui.sale.SaleViewModel
import app.wattlark.attendant.ui.shift.OpenShiftScreen
import app.wattlark.attendant.ui.shift.ShiftClosedScreen
import app.wattlark.attendant.ui.shift.ShiftScreen
import app.wattlark.attendant.ui.shift.ShiftScreenState
import app.wattlark.attendant.ui.shift.ShiftView
import app.wattlark.attendant.ui.shift.ShiftViewModel
import app.wattlark.attendant.ui.stock.StockScreen
import app.wattlark.attendant.ui.stock.StockViewModel

enum class Tab { Sell, Shift, Stock }

/** After sign-in: open a shift if there is none, then the Sell, Shift and Stock tabs. */
@Composable
fun HomeScreen(container: AppContainer) {
    val shiftViewModel = viewModel { ShiftViewModel(container) }
    val state by shiftViewModel.state.collectAsStateWithLifecycle()
    Box(modifier = Modifier.fillMaxSize().safeDrawingPadding()) {
        when (val view = state.view) {
            ShiftView.Loading -> Skeleton()
            ShiftView.Unreachable -> Unreachable(onRetry = shiftViewModel::load)
            ShiftView.NoShift -> OpenShiftScreen(state, shiftViewModel)
            is ShiftView.Closed -> ShiftClosedScreen(view.closing, checkNotNull(state.shop), onDone = shiftViewModel::finishClosed)
            is ShiftView.Open -> Tabs(container, view.shift, state, shiftViewModel)
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun Tabs(container: AppContainer, shift: Shift, state: ShiftScreenState, shiftViewModel: ShiftViewModel) {
    var tab by rememberSaveable { mutableStateOf(Tab.Sell) }
    val saleViewModel = viewModel { SaleViewModel(container) }
    val stockViewModel = viewModel { StockViewModel(container) }
    val saleState by saleViewModel.state.collectAsStateWithLifecycle()
    val stockState by stockViewModel.state.collectAsStateWithLifecycle()
    val shop = state.shop ?: return
    LaunchedEffect(tab) {
        when (tab) {
            Tab.Sell -> Unit
            Tab.Shift -> shiftViewModel.load()
            Tab.Stock -> stockViewModel.load()
        }
    }

    Scaffold(
        contentWindowInsets = WindowInsets(0),
        bottomBar = {
            NavigationBar(windowInsets = WindowInsets(0)) {
                TabItem(Tab.Sell, tab, R.string.tab_sell, R.drawable.ic_tab_sell) { tab = it }
                TabItem(Tab.Shift, tab, R.string.tab_shift, R.drawable.ic_tab_shift) { tab = it }
                TabItem(Tab.Stock, tab, R.string.tab_stock, R.drawable.ic_tab_stock) { tab = it }
            }
        },
    ) { padding ->
        PullToRefreshBox(
            isRefreshing = when (tab) {
                Tab.Sell -> saleState.refreshing
                Tab.Shift -> state.refreshing
                Tab.Stock -> stockState.refreshing
            },
            onRefresh = {
                when (tab) {
                    Tab.Sell -> saleViewModel.refresh()
                    Tab.Shift -> shiftViewModel.refresh()
                    Tab.Stock -> stockViewModel.refresh()
                }
            },
            modifier = Modifier.padding(padding).fillMaxSize(),
        ) {
            when (tab) {
                Tab.Sell -> SaleScreen(saleViewModel, shop.currency)
                Tab.Shift -> ShiftScreen(shift, state, shiftViewModel)
                Tab.Stock -> StockScreen(stockViewModel, shop.timeZone)
            }
        }
    }
}

@Composable
private fun RowScope.TabItem(tab: Tab, selected: Tab, label: Int, icon: Int, onSelect: (Tab) -> Unit) {
    NavigationBarItem(
        selected = tab == selected,
        onClick = { onSelect(tab) },
        icon = { Icon(painterResource(icon), contentDescription = null) },
        label = { Text(stringResource(label), style = MaterialTheme.typography.labelLarge) },
        colors = NavigationBarItemDefaults.colors(
            selectedIconColor = MaterialTheme.colorScheme.onPrimary,
            indicatorColor = MaterialTheme.colorScheme.primary,
            selectedTextColor = MaterialTheme.colorScheme.primary,
        ),
    )
}

@Composable
private fun Skeleton() {
    val loading = stringResource(R.string.loading)
    Column(
        modifier = Modifier.fillMaxSize().padding(16.dp).semantics { contentDescription = loading },
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        repeat(4) {
            Box(modifier = Modifier.fillMaxWidth().height(72.dp).background(MaterialTheme.colorScheme.surfaceContainerHigh, MaterialTheme.shapes.medium))
        }
    }
}

@Composable
private fun Unreachable(onRetry: () -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
        StatusBanner(Status.Unreachable)
        TextButton(onClick = onRetry, modifier = Modifier.padding(horizontal = 16.dp)) { Text(stringResource(R.string.try_again)) }
    }
}
