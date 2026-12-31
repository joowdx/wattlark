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
import app.wattlark.attendant.queue.ShownOrder
import app.wattlark.attendant.records.ShownShift
import app.wattlark.attendant.ui.camera.BackCamera
import app.wattlark.attendant.ui.camera.InCamera
import app.wattlark.attendant.ui.camera.PhotoFinder
import app.wattlark.attendant.ui.camera.PhotoTaking
import app.wattlark.attendant.ui.camera.ServicePhotoCamera
import app.wattlark.attendant.ui.components.Account
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.Skeleton
import app.wattlark.attendant.ui.components.Status
import app.wattlark.attendant.ui.components.StatusBanner
import app.wattlark.attendant.ui.components.rememberShopPicture
import app.wattlark.attendant.ui.components.topInset
import app.wattlark.attendant.ui.offline.OfflineBar
import app.wattlark.attendant.ui.offline.WithOfflineBar
import app.wattlark.attendant.ui.pay.ReceiptCamera
import app.wattlark.attendant.ui.pay.TakePhoto
import app.wattlark.attendant.ui.queue.AddToOrderScreen
import app.wattlark.attendant.ui.queue.QueueScreen
import app.wattlark.attendant.ui.queue.QueueSheet
import app.wattlark.attendant.ui.queue.QueueViewModel
import app.wattlark.attendant.ui.queue.TakePaymentScreen
import app.wattlark.attendant.ui.sale.NewOrder
import app.wattlark.attendant.ui.sale.OrderNumberScreen
import app.wattlark.attendant.ui.sale.RecordedSale
import app.wattlark.attendant.ui.sale.SaleOverScreen
import app.wattlark.attendant.ui.sale.SaleScreen
import app.wattlark.attendant.ui.sale.SaleViewModel
import app.wattlark.attendant.ui.sale.UndoAndRecorded
import app.wattlark.attendant.ui.sale.inCamera
import app.wattlark.attendant.ui.settings.SettingsScreen
import app.wattlark.attendant.ui.shift.OpenShiftForm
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

/** After sign-in: the tabs. Without a shift only the queue works; the others open one (014 research R18). [camera] photographs receipts, [finder] what is sold. */
@Composable
fun HomeScreen(
    container: AppContainer,
    camera: TakePhoto = { onTaken, onRefused, onBack -> ReceiptCamera(onTaken, onRefused, onBack) },
    finder: PhotoFinder = { enabled, onTaking, onTaken, onRefused -> BackCamera(enabled, onTaking, onTaken, onRefused) },
) {
    val shiftViewModel = viewModel { ShiftViewModel(container) }
    val state by shiftViewModel.state.collectAsStateWithLifecycle()
    // Each screen adds the top inset itself, so its header's colour reaches behind the status bar.
    val insets = WindowInsets.safeDrawing.only(WindowInsetsSides.Horizontal + WindowInsetsSides.Bottom)
    Box(modifier = Modifier.fillMaxSize().windowInsetsPadding(insets)) {
        when (val view = state.view) {
            ShiftView.Loading -> WithOfflineBar { Skeleton(48, 116, 72, 72, modifier = Modifier.topInset().padding(ScreenMargin)) }
            ShiftView.Unreachable -> WithOfflineBar { Unreachable(onRetry = shiftViewModel::load) }
            is ShiftView.Closed -> ShiftClosedScreen(view.closing, view.kept, checkNotNull(state.shop), onDone = shiftViewModel::finishClosed)
            ShiftView.NoShift, is ShiftView.Open -> Home(container, (view as? ShiftView.Open)?.shown, state, shiftViewModel, camera, finder)
        }
    }
}

/** A full screen over the tabs. */
private sealed interface Over {
    data object Sale : Over

    /** From an item of the sale, or of an opened order. */
    data class Photo(val item: InCamera, val taking: PhotoTaking) : Over

    data object Count : Over

    data object Settings : Over

    /** Right after a sale that makes an order. */
    data class Number(val sale: RecordedSale, val order: NewOrder) : Over

    /** Takes what an order of the queue owes, also with no shift, to say that one is needed. */
    data class Payment(val order: ShownOrder, val sheet: QueueSheet.Payment) : Over

    /** Sells what is added to an order of the queue (024 US8). */
    data class AddOns(val order: ShownOrder, val sheet: QueueSheet.PayAddOns) : Over
}

/** The tabs, or the sale, a payment or a count over all of them; nothing behind an open one reads or moves. */
@Composable
private fun Home(
    container: AppContainer,
    shown: ShownShift?,
    state: ShiftScreenState,
    shiftViewModel: ShiftViewModel,
    camera: TakePhoto,
    finder: PhotoFinder,
) {
    val shop = state.shop ?: return
    val saleViewModel = viewModel { SaleViewModel(container) }
    val sale by saleViewModel.state.collectAsStateWithLifecycle()
    val stockViewModel = viewModel { StockViewModel(container) }
    val stock by stockViewModel.state.collectAsStateWithLifecycle()
    val queueViewModel = viewModel { QueueViewModel(container) }
    val queue by queueViewModel.state.collectAsStateWithLifecycle()
    val keptIcon by container.shopIcons.icon.collectAsStateWithLifecycle(null)
    val icon = rememberShopPicture(keptIcon)
    val snackbar = remember { SnackbarHostState() }
    val grid = rememberLazyGridState()
    val products = rememberLazyListState()
    val orders = rememberLazyListState()
    val attendant = remember { container.session.active?.user?.name.orEmpty() }
    // The shift may still be on its way from the server, so the first tab follows it until one is picked.
    var picked by rememberSaveable { mutableStateOf<Tab?>(null) }
    val tab = picked ?: if (shown == null) Tab.Queue else Tab.Sell
    val updateReady = container.update.ready.collectAsStateWithLifecycle(null).value != null
    var settingsOpen by rememberSaveable { mutableStateOf(false) }
    var accountOpen by rememberSaveable { mutableStateOf(false) }
    val motion = LocalMotionAllowed.current
    val numbered = sale.recorded?.run { order?.let { Over.Number(this, it) } }
    val payment = queue.open?.let { order ->
        when (val sheet = queue.sheet) {
            is QueueSheet.Payment -> Over.Payment(order, sheet)
            is QueueSheet.PayAddOns -> Over.AddOns(order, sheet)
            else -> null
        }
    }
    val orderPhotos by queueViewModel.photos.state.collectAsStateWithLifecycle()
    val photoOfOrder = orderPhotos.inCamera?.let { Over.Photo(it, queueViewModel.photos) }
    val photo = sale.inCamera?.let { Over.Photo(it, saleViewModel.photos) }
    UndoAndRecorded(sale, saleViewModel, shop.currency, snackbar)

    AnimatedContent(
        targetState = when {
            numbered != null -> numbered
            payment != null -> payment
            photoOfOrder != null -> photoOfOrder
            settingsOpen -> Over.Settings
            shown == null -> null
            photo != null -> photo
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
        contentKey = { over -> over?.let { it::class } },
        label = "over the tabs",
    ) { over ->
        when (over) {
            Over.Sale -> WithOfflineBar { SaleOverScreen(sale, saleViewModel, shop, icon, snackbar, camera) }
            is Over.Photo -> WithOfflineBar { ServicePhotoCamera(over.item, over.taking, finder) }
            Over.Count -> WithOfflineBar { CountScreen(stock, stockViewModel) }
            Over.Settings -> WithOfflineBar { SettingsScreen(container, onBack = { settingsOpen = false }) }
            is Over.Payment -> WithOfflineBar {
                TakePaymentScreen(
                    over.order,
                    over.sheet,
                    queue,
                    queueViewModel,
                    shop,
                    icon,
                    onOpenShift = {
                        picked = Tab.Shift
                        queueViewModel.close()
                    },
                    camera = camera,
                )
            }
            is Over.AddOns -> WithOfflineBar { AddToOrderScreen(over.order, over.sheet, queue, queueViewModel, shop, icon, camera) }
            is Over.Number -> WithOfflineBar {
                OrderNumberScreen(
                    over.sale,
                    over.order,
                    shop.currency,
                    onPutIn = {
                        picked = Tab.Queue
                        queueViewModel.putInMachine(over.order.number)
                        saleViewModel.dismissRecorded()
                    },
                    onLeave = saleViewModel::dismissRecorded,
                )
            }
            null -> {
                val asking = when {
                    tab == Tab.Queue -> Asking(queue.refreshing, queueViewModel::refresh)
                    shown == null || tab == Tab.Shift -> Asking(state.refreshing, shiftViewModel::refresh, shiftViewModel::load)
                    tab == Tab.Stock -> Asking(stock.refreshing, stockViewModel::refresh, stockViewModel::load)
                    else -> Asking(sale.refreshing, saleViewModel::refresh)
                }
                Tabs(tab, onTab = { picked = it }, asking) {
                    val account = Account(attendant, updateReady) { accountOpen = true }
                    when {
                        tab == Tab.Queue -> QueueScreen(queue, queueViewModel, shop, account, orders, snackbar)
                        shown == null -> OpenShiftForm(state, shiftViewModel)
                        tab == Tab.Shift -> ShiftScreen(shown, state, shiftViewModel)
                        tab == Tab.Stock -> StockScreen(stockViewModel, shop.timeZone, account, products)
                        else -> SaleScreen(saleViewModel, container.update, shop, account, grid, snackbar)
                    }
                }
            }
        }
    }
    if (accountOpen) {
        HomeAccountSheet(
            container,
            icon,
            updateReady,
            onSettings = {
                accountOpen = false
                settingsOpen = true
            },
            onSignOut = {
                accountOpen = false
                shiftViewModel.show(ShiftSheet.SignOut)
            },
            onDismiss = { accountOpen = false },
        )
    }
    ShiftSheets(
        state,
        shop,
        shiftViewModel,
        onOrder = { order ->
            shiftViewModel.dismissSheet()
            picked = Tab.Queue
            queueViewModel.show(QueueSheet.Steps(order))
        },
    )
}

/** How a tab asks the server again: when it is [pulled] down, and each time it is [opened]. */
private class Asking(val now: Boolean, val pulled: () -> Unit, val opened: () -> Unit = {})

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun Tabs(tab: Tab, onTab: (Tab) -> Unit, asking: Asking, content: @Composable () -> Unit) {
    LaunchedEffect(tab) { asking.opened() }
    val pull = rememberPullToRefreshState()
    Scaffold(contentWindowInsets = WindowInsets(0), bottomBar = { BarAndTabs(tab, onTab) }) { padding ->
        PullToRefreshBox(
            isRefreshing = asking.now,
            onRefresh = asking.pulled,
            state = pull,
            indicator = {
                PullToRefreshDefaults.Indicator(pull, asking.now, Modifier.align(Alignment.TopCenter).topInset())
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
