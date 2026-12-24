package app.wattlark.attendant.ui.home

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.grid.rememberLazyGridState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.material3.pulltorefresh.PullToRefreshDefaults
import androidx.compose.material3.pulltorefresh.rememberPullToRefreshState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import app.wattlark.attendant.AppContainer
import app.wattlark.attendant.R
import app.wattlark.attendant.records.ShownShift
import app.wattlark.attendant.ui.components.Account
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.Skeleton
import app.wattlark.attendant.ui.components.Status
import app.wattlark.attendant.ui.components.StatusBanner
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.offline.OfflineBar
import app.wattlark.attendant.ui.offline.WithOfflineBar
import app.wattlark.attendant.ui.sale.SaleOverScreen
import app.wattlark.attendant.ui.sale.SaleScreen
import app.wattlark.attendant.ui.sale.SaleViewModel
import app.wattlark.attendant.ui.sale.UndoAndRecorded
import app.wattlark.attendant.ui.shift.OpenShiftScreen
import app.wattlark.attendant.ui.shift.ShiftClosedScreen
import app.wattlark.attendant.ui.shift.ShiftScreen
import app.wattlark.attendant.ui.shift.ShiftScreenState
import app.wattlark.attendant.ui.shift.ShiftSheet
import app.wattlark.attendant.ui.shift.ShiftSheets
import app.wattlark.attendant.ui.shift.ShiftView
import app.wattlark.attendant.ui.shift.ShiftViewModel
import app.wattlark.attendant.ui.stock.CountScreen
import app.wattlark.attendant.ui.stock.StockScreen
import app.wattlark.attendant.ui.stock.StockViewModel
import app.wattlark.attendant.ui.theme.LocalMotionAllowed
import app.wattlark.attendant.ui.theme.MOTION_MS

/** After sign-in: open a shift if there is none, then the Sell, Shift and Stock tabs. */
@Composable
fun HomeScreen(container: AppContainer) {
    val shiftViewModel = viewModel { ShiftViewModel(container) }
    val state by shiftViewModel.state.collectAsStateWithLifecycle()
    // Each screen adds the top inset itself, so its header's colour reaches behind the status bar.
    val insets = WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal + WindowInsetsSides.Bottom)
    Box(modifier = Modifier.fillMaxSize().windowInsetsPadding(insets)) {
        when (val view = state.view) {
            ShiftView.Loading -> WithOfflineBar { Skeleton(48, 116, 72, 72, modifier = Modifier.topInset().padding(ScreenMargin)) }
            ShiftView.Unreachable -> WithOfflineBar { Unreachable(onRetry = shiftViewModel::load) }
            ShiftView.NoShift -> OpenShiftScreen(state, shiftViewModel)
            is ShiftView.Closed -> ShiftClosedScreen(view.closing, view.kept, checkNotNull(state.shop), onDone = shiftViewModel::finishClosed)
            is ShiftView.Open -> OpenShiftHome(container, view.shown, state, shiftViewModel)
        }
    }
}

/** A full screen over the tabs. */
private enum class Over { Sale, Count }

/** The tabs, or the sale or a count over all of them; nothing behind an open one reads or moves. */
@Composable
private fun OpenShiftHome(container: AppContainer, shown: ShownShift, state: ShiftScreenState, shiftViewModel: ShiftViewModel) {
    val shop = state.shop ?: return
    val saleViewModel = viewModel { SaleViewModel(container) }
    val sale by saleViewModel.state.collectAsStateWithLifecycle()
    val stockViewModel = viewModel { StockViewModel(container) }
    val stock by stockViewModel.state.collectAsStateWithLifecycle()
    val snackbar = remember { SnackbarHostState() }
    val grid = rememberLazyGridState()
    val products = rememberLazyListState()
    var tab by rememberSaveable { mutableStateOf(Tab.Sell) }
    var accountOpen by rememberSaveable { mutableStateOf(false) }
    val motion = LocalMotionAllowed.current
    UndoAndRecorded(sale, saleViewModel, shop.currency, snackbar)

    AnimatedContent(
        targetState = when {
            sale.sheetOpen -> Over.Sale
            stock.counting -> Over.Count
            else -> null
        },
        transitionSpec = {
            when {
                !motion -> EnterTransition.None togetherWith ExitTransition.None
                targetState != null -> slideInVertically(tween(MOTION_MS)) { it } togetherWith ExitTransition.KeepUntilTransitionsFinished
                else -> (EnterTransition.None togetherWith slideOutVertically(tween(MOTION_MS)) { it }).apply { targetContentZIndex = -1f }
            }
        },
        label = "over the tabs",
    ) { over ->
        when (over) {
            Over.Sale -> WithOfflineBar { SaleOverScreen(sale, saleViewModel, shop.currency, snackbar) }
            Over.Count -> WithOfflineBar { CountScreen(stock, stockViewModel) }
            null -> Tabs(tab, onTab = { tab = it }, state, shiftViewModel, saleViewModel, stockViewModel) {
                val account = Account(shown.shift.openedBy.name) { accountOpen = true }
                when (tab) {
                    Tab.Sell -> SaleScreen(saleViewModel, shop, account, grid, snackbar)
                    Tab.Shift -> ShiftScreen(shown, state, shiftViewModel)
                    Tab.Stock -> StockScreen(stockViewModel, shop.timeZone, account, products)
                }
            }
        }
    }
    if (accountOpen) {
        HomeAccountSheet(
            container,
            onSignOut = {
                accountOpen = false
                shiftViewModel.show(ShiftSheet.SignOut)
            },
            onDismiss = { accountOpen = false },
        )
    }
    ShiftSheets(state, shop, shiftViewModel)
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun Tabs(
    tab: Tab,
    onTab: (Tab) -> Unit,
    shift: ShiftScreenState,
    shiftViewModel: ShiftViewModel,
    saleViewModel: SaleViewModel,
    stockViewModel: StockViewModel,
    content: @Composable () -> Unit,
) {
    val sale by saleViewModel.state.collectAsStateWithLifecycle()
    val stock by stockViewModel.state.collectAsStateWithLifecycle()
    LaunchedEffect(tab) {
        when (tab) {
            Tab.Sell -> Unit
            Tab.Shift -> shiftViewModel.load()
            Tab.Stock -> stockViewModel.load()
        }
    }
    val refreshing = when (tab) {
        Tab.Sell -> sale.refreshing
        Tab.Shift -> shift.refreshing
        Tab.Stock -> stock.refreshing
    }
    val pull = rememberPullToRefreshState()
    Scaffold(contentWindowInsets = WindowInsets(0), bottomBar = { BarAndTabs(tab, onTab) }) { padding ->
        PullToRefreshBox(
            isRefreshing = refreshing,
            onRefresh = {
                when (tab) {
                    Tab.Sell -> saleViewModel.refresh()
                    Tab.Shift -> shiftViewModel.refresh()
                    Tab.Stock -> stockViewModel.refresh()
                }
            },
            state = pull,
            indicator = {
                PullToRefreshDefaults.Indicator(pull, refreshing, Modifier.align(Alignment.TopCenter).topInset())
            },
            modifier = Modifier.padding(padding).fillMaxSize(),
        ) {
            content()
        }
    }
}

@Composable
private fun BarAndTabs(tab: Tab, onTab: (Tab) -> Unit) = Column {
    OfflineBar()
    TabBar(tab, onTab)
}

@Composable
private fun Unreachable(onRetry: () -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(16.dp), modifier = Modifier.topInset().padding(ScreenMargin)) {
        StatusBanner(Status.Unreachable)
        OutlinedPill(stringResource(R.string.try_again), onRetry)
    }
}
