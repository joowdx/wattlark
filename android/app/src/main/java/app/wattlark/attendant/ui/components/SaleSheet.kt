package app.wattlark.attendant.ui.components

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.TextAutoSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.Asks
import app.wattlark.attendant.sale.DraftLine
import app.wattlark.attendant.sale.ShortSupply
import app.wattlark.attendant.sale.SingleItem
import app.wattlark.attendant.ui.sale.SalePayment
import app.wattlark.attendant.ui.sale.SaleProblem
import app.wattlark.attendant.ui.sale.ShortSupplies
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.LocalPictureSet
import app.wattlark.attendant.ui.theme.picture

/** Of the ways to pay other than cash: more would leave the lines no room above them. */
private const val METHODS_IN_PLACE = 3

/** What the sale needs; the view model owns all of it. */
data class SaleSheetModel(
    val lines: List<DraftLine>,
    /** By id: those with no more units on hand. */
    val fullLines: Set<Int>,
    val shortSupplies: List<ShortSupply>,
    val payment: SalePayment,
    val totalMinor: Long,
    val currency: String,
    val busy: Boolean,
    val canConfirm: Boolean,
    val problem: String?,
    val makesOrder: Boolean,
    /** On the bag, as [asksName] says. */
    val name: String,
    val asksName: Asks,
    /** Said at the name, in place of [problem]. */
    val nameNeeded: SaleProblem.NameNeeded?,
    val offeredNames: List<String>,
    val photos: LinePhotos,
)

class SaleSheetActions(
    val onLess: (DraftLine) -> Unit,
    val onMore: (DraftLine) -> Unit,
    val onRemove: (DraftLine) -> Unit,
    /** Opens the products of a choice, by its name. */
    val onChoice: (DraftLine, Int) -> Unit,
    /** Opens the variants of the item of a line. */
    val onVariant: (DraftLine) -> Unit,
    val onAddOns: (SingleItem) -> Unit,
    val onCash: () -> Unit,
    val onMethod: (String) -> Unit,
    val onLater: () -> Unit,
    val onName: (String) -> Unit,
    val onConfirm: () -> Unit,
    val onDismiss: () -> Unit,
)

/** The sale, full screen: total, lines with steppers (swipe to remove), payment and Confirm. */
@Composable
fun SaleSheet(model: SaleSheetModel, actions: SaleSheetActions, snackbar: SnackbarHostState) {
    BackHandler(onBack = actions.onDismiss)
    // With large text or many methods only Confirm stays in place, so the lines keep some room.
    val choices = model.payment.methods.size + if (model.makesOrder) 1 else 0
    val scrolls = largeFont() || choices > METHODS_IN_PLACE
    val list = rememberLazyListState()
    LaunchedEffect(model.nameNeeded) { if (model.nameNeeded != null) list.animateScrollToItem(1 + model.lines.size) }
    LaunchedEffect(model.photos.needed) {
        val needed = model.photos.needed ?: return@LaunchedEffect
        list.animateScrollToItem(1 + model.lines.indexOfFirst { it.id == needed.place.lineId })
        model.photos.neededRow.bringIntoView()
    }
    Column(modifier = Modifier.fillMaxSize().background(saleBackground(model.lines)).topInset()) {
        BackBar(stringResource(R.string.sale_sheet_title), stringResource(R.string.sale_back), actions.onDismiss)
        Box(modifier = Modifier.weight(1f)) {
            LazyColumn(state = list, modifier = Modifier.fillMaxSize()) {
                item {
                    ShortSupplies(model.shortSupplies, Modifier.padding(horizontal = ScreenMargin).padding(top = 8.dp))
                    Total(model)
                }
                items(model.lines, key = { it.id }) { line -> SwipeableLine(line, model.currency, canAdd = line.id !in model.fullLines, model.photos, actions) }
                if (model.asksName != Asks.No) {
                    item { NameOnBag(model, actions.onName, Modifier.padding(horizontal = ScreenMargin, vertical = 12.dp)) }
                }
                if (scrolls) item { Foot(model, actions, Modifier.padding(horizontal = ScreenMargin, vertical = 12.dp)) }
            }
            SnackbarHost(snackbar, modifier = Modifier.align(Alignment.BottomCenter))
        }
        Column(modifier = Modifier.background(AppColors.SaleFoot).padding(horizontal = ScreenMargin).padding(top = 8.dp, bottom = 12.dp)) {
            if (!scrolls) Foot(model, actions, Modifier.padding(bottom = 12.dp))
            WideButton(
                if (model.payment.isLater) stringResource(R.string.pay_later_record) else stringResource(R.string.sale_confirm, formatMoney(model.totalMinor, model.currency)),
                actions.onConfirm,
                enabled = model.canConfirm,
                busy = model.busy,
            )
        }
    }
}

/** The names of customers who have an order in the queue are one tap away. */
@Composable
private fun NameOnBag(model: SaleSheetModel, onName: (String) -> Unit, modifier: Modifier = Modifier) {
    Column(verticalArrangement = Arrangement.spacedBy(4.dp), modifier = modifier) {
        FormField(
            value = model.name,
            onValueChange = onName,
            label = stringResource(if (model.asksName == Asks.Required) R.string.sale_name else R.string.order_name),
            enabled = !model.busy,
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Words, imeAction = ImeAction.Done),
        )
        if (model.nameNeeded != null) ProblemText(stringResource(R.string.sale_name_needed))
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            model.offeredNames.forEach { ChoiceChip(it, selected = false, onSelect = { onName(it) }) }
        }
    }
}

@Composable
private fun saleBackground(lines: List<DraftLine>): Brush {
    val top = lines.lastOrNull()?.item?.let { LocalPictureSet.current.colors(it.picture).dark } ?: AppColors.SaleFoot
    return Brush.verticalGradient(0f to top, 0.58f to AppColors.SaleFoot)
}

@Composable
private fun Total(model: SaleSheetModel) {
    Column(modifier = Modifier.padding(horizontal = ScreenMargin).padding(top = 8.dp, bottom = 12.dp).semantics(mergeDescendants = true) {}) {
        Text(stringResource(R.string.sale_total), style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryOnColor)
        BigFigure(formatMoney(model.totalMinor, model.currency), MaterialTheme.typography.displayMedium)
    }
}

/** One line of money or units that shrinks to fit, never under 28 sp. */
@Composable
fun BigFigure(text: String, style: TextStyle, modifier: Modifier = Modifier, color: Color = Color.Unspecified) {
    Text(
        text,
        style = style,
        color = color,
        maxLines = 1,
        softWrap = false,
        autoSize = TextAutoSize.StepBased(minFontSize = 28.sp, maxFontSize = style.fontSize, stepSize = 1.sp),
        modifier = modifier.fillMaxWidth(),
    )
}

@Composable
private fun Foot(model: SaleSheetModel, actions: SaleSheetActions, modifier: Modifier = Modifier) {
    Column(modifier = modifier, verticalArrangement = Arrangement.spacedBy(12.dp)) {
        if (model.payment.hasChoice || model.makesOrder) {
            PaymentChoice(model.payment, actions.onCash, actions.onMethod, actions.onLater.takeIf { model.makesOrder })
        }
        if (!model.payment.isKnown) {
            Text(stringResource(R.string.sale_only_cash_yet), style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryOnColor)
        }
        model.problem?.let { ProblemText(it) }
    }
}
