package app.wattlark.attendant.ui.sale

import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarResult
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.res.stringResource
import app.wattlark.attendant.R
import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.api.Shop
import app.wattlark.attendant.photos.ServicePhoto
import app.wattlark.attendant.sale.DraftLine
import app.wattlark.attendant.sale.Shortage
import app.wattlark.attendant.sale.singleItems
import app.wattlark.attendant.ui.components.LargePhoto
import app.wattlark.attendant.ui.components.LinePhotos
import app.wattlark.attendant.ui.components.SaleSheet
import app.wattlark.attendant.ui.components.SaleSheetActions
import app.wattlark.attendant.ui.components.SaleSheetModel
import app.wattlark.attendant.ui.components.ShopPicture
import app.wattlark.attendant.ui.components.Status
import app.wattlark.attendant.ui.components.changeText
import app.wattlark.attendant.ui.components.formatMoney
import app.wattlark.attendant.ui.pay.PayActions
import app.wattlark.attendant.ui.pay.PayModel
import app.wattlark.attendant.ui.pay.PayScreen
import app.wattlark.attendant.ui.pay.TakePhoto
import app.wattlark.attendant.ui.pay.doubts
import app.wattlark.attendant.ui.pay.facts

/** The sale in full screen, in place of the tabs; once a method is chosen, what the customer pays by. */
@Composable
fun SaleOverScreen(state: SaleScreenState, viewModel: SaleViewModel, shop: Shop, icon: ShopPicture?, snackbar: SnackbarHostState, camera: TakePhoto) {
    val method = state.payment.method
    if (method == null) {
        var opened by rememberSaveable { mutableStateOf<Pair<Int, Int>?>(null) }
        val line = state.lines.firstOrNull { it.id == opened?.first }
        val choice = opened?.let { (_, place) -> line?.parts?.getOrNull(place) }?.takeIf { it.choice != null }
        var photo by remember { mutableStateOf<ServicePhoto?>(null) }
        photo?.let { large ->
            val item = state.lines.flatMap { it.singleItems }.firstOrNull { large in it.photos.taken } ?: return@let
            LargePhoto(
                large,
                item,
                onOpen = { photo = it },
                onTakeAgain = { viewModel.photos.again(item.place, large) },
                onRemove = { viewModel.photos.remove(item.place, large) },
                onBack = { photo = null },
            )
            return
        }
        val photos = LinePhotos(
            state.photoNeeded,
            remember { BringIntoViewRequester() },
            onTake = { viewModel.photos.open(it.place) },
            onOpen = { photo = it },
            onRemove = { viewModel.takeOff(it.place) },
        )
        SaleSheet(state.sheetModel(shop, photos), viewModel.sheetActions(onChoice = { of, place -> opened = of.id to place }), snackbar)
        if (line != null && choice != null) {
            ChoiceTiles(
                choice,
                line.item,
                state.unitsAreOwn,
                canPick = { state.canPick(line, line.parts.indexOf(choice), it) },
                onPick = {
                    opened?.let { (_, place) -> viewModel.pick(line, place, it) }
                    opened = null
                },
                onDismiss = { opened = null },
            )
        }
        OpenVariants(state, viewModel, shop.currency)
        state.addOnsOf?.let { AddOnTiles(it, state.addOnsOpen?.piece, shop.currency, state.unitsAreOwn, state::roomFor, viewModel.addOns.actions()) }
        state.erasing?.let { ErasingQuestion(it, viewModel::erasePhotos, viewModel::keepPhotos) }
    } else {
        PayScreen(state.payModel(method, shop, icon), viewModel.payActions(), camera)
    }
}

/** The undo message after something is taken off, and the confirmation after a sale without an order is recorded. */
@Composable
fun UndoAndRecorded(state: SaleScreenState, viewModel: SaleViewModel, currency: String, snackbar: SnackbarHostState) {
    val removedText = state.removed?.let { stringResource(R.string.sale_removed, it.name) }
    val undo = stringResource(R.string.sale_undo)
    LaunchedEffect(state.removed) {
        removedText ?: return@LaunchedEffect
        val result = snackbar.showSnackbar(removedText, actionLabel = undo, duration = SnackbarDuration.Short)
        if (result == SnackbarResult.ActionPerformed) viewModel.undoRemove() else viewModel.forgetRemoved()
    }
    val recorded = state.recorded?.takeIf { it.order == null }
    val recordedText = recorded?.let {
        val said = if (it.kept) stringResource(R.string.saved_on_tablet) else stringResource(R.string.sale_recorded, formatMoney(it.totalMinor, currency))
        val lost = listOfNotNull(
            if (it.photoLost) stringResource(R.string.photo_not_saved) else null,
            if (it.servicePhotosLost) stringResource(R.string.service_photo_tablet_full) else null,
        )
        if (lost.isEmpty()) said else "$said. ${lost.joinToString(" ")}"
    }
    LaunchedEffect(recorded) {
        recordedText ?: return@LaunchedEffect
        snackbar.showSnackbar(recordedText, duration = SnackbarDuration.Short)
        viewModel.dismissRecorded()
    }
}

@Composable
private fun SaleScreenState.sheetModel(shop: Shop, photos: LinePhotos) = SaleSheetModel(
    lines = lines,
    fullLines = lines.filterNot { hasOneMoreOf(it) }.map { it.id }.toSet(),
    shortSupplies = shortSupplies,
    payment = payment,
    totalMinor = totalMinor,
    currency = shop.currency,
    busy = busy,
    canConfirm = canConfirm,
    problem = copy(problem = problem.takeUnless { it is SaleProblem.NameNeeded || it is SaleProblem.PhotoNeeded }).problemText(shop),
    makesOrder = makesOrder,
    name = name,
    asksName = asksName,
    nameNeeded = (problem as? SaleProblem.NameNeeded)?.takeIf { lack is SaleProblem.NameNeeded },
    offeredNames = offeredNames,
    photos = photos,
)

@Composable
private fun SaleScreenState.payModel(method: PaymentMethod, shop: Shop, icon: ShopPicture?) = PayModel(
    shopName = shop.name,
    icon = icon,
    method = method,
    code = code,
    amount = formatMoney(totalMinor, shop.currency),
    back = stringResource(R.string.pay_back),
    record = stringResource(R.string.pay_record, formatMoney(totalMinor, shop.currency)),
    reference = payment.reference,
    busy = busy,
    canRecord = canConfirm,
    problem = missingPick?.let { stringResource(R.string.pay_choose_first, it.lowercase()) } ?: problemText(shop),
    receipt = payment.receipt,
    facts = payment.receipt?.facts(shop).orEmpty(),
    doubts = payment.receipt?.doubts(totalMinor, method, shop).orEmpty(),
    changes = lines.flatMap { line -> line.changes.map { stringResource(R.string.package_changed, line.item.name, changeText(it, shop.currency)) } },
)

@Composable
private fun notEnoughText(of: Shortage) =
    if (of.onHand > 0) stringResource(R.string.sale_only_left, of.onHand, of.name) else stringResource(R.string.sale_none_left, of.name)

/** What is wrong with the sale; else the banner on Sell, which the sale hides. */
@Composable
private fun SaleScreenState.problemText(shop: Shop): String? =
    problem?.let {
        when (it) {
            SaleProblem.NoOpenShift -> stringResource(R.string.sale_problem_no_open_shift)
            SaleProblem.TabletFull -> stringResource(R.string.problem_tablet_full)
            is SaleProblem.NameNeeded -> stringResource(R.string.sale_name_needed)
            is SaleProblem.PhotoNeeded -> stringResource(R.string.sale_photo_needed, it.item)
            is SaleProblem.NotEnough -> notEnoughText(it.of)
            is SaleProblem.ReferenceUsed -> usedReferenceText(it.used, shop)
            is SaleProblem.Refused -> it.message ?: stringResource(R.string.problem_refused)
        }
    } ?: banner?.let {
        when (it) {
            Status.Unreachable -> stringResource(R.string.status_unreachable)
            Status.PricesChanged -> stringResource(R.string.status_prices_changed)
            Status.NoNumbers -> stringResource(R.string.status_no_numbers)
        }
    }

private fun SaleViewModel.sheetActions(onChoice: (DraftLine, Int) -> Unit) = SaleSheetActions(
    onLess = ::oneLess,
    onMore = ::oneMore,
    onRemove = ::remove,
    onChoice = onChoice,
    onVariant = variants::change,
    onAddOns = { addOns.open(it.place) },
    onCash = ::payCash,
    onMethod = ::payBy,
    onLater = ::payLater,
    onName = ::nameChanged,
    onConfirm = ::confirm,
    onDismiss = ::closeSheet,
)

private fun SaleAddOns.actions() = AddOnActions(onWho = ::lookAt, onTap = ::tap, onMore = ::more, onLess = ::less, onDone = ::close)

private fun SaleViewModel.payActions() = PayActions(
    onBack = ::payCash,
    onCodeNotAccepted = ::codeNotAccepted,
    onReference = ::referenceChanged,
    onRecord = ::confirm,
    onReceipt = { photographed(it.photo, it.read) },
    onPick = ::pickNumber,
    onUseNumber = ::useNumber,
    onDropReceipt = ::dropReceipt,
)
