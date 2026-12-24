package app.wattlark.attendant.ui.components

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.text.TextAutoSize
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.PaymentMethod
import app.wattlark.attendant.ui.sale.DraftLine
import app.wattlark.attendant.ui.sale.SalePayment
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.LocalPictureSet
import app.wattlark.attendant.ui.theme.picture

/** More would leave the lines no room above them. */
private const val METHODS_IN_PLACE = 3

/** What the sale needs; the view model owns all of it. */
data class SaleSheetModel(
    val lines: List<DraftLine>,
    val payment: SalePayment,
    val totalMinor: Long,
    val currency: String,
    val busy: Boolean,
    val canConfirm: Boolean,
    val problem: String?,
    /** Null when the sale makes no order, so there is no bag to write on. */
    val name: String? = null,
    val offeredNames: List<String> = emptyList(),
)

class SaleSheetActions(
    val onQuantity: (DraftLine, Long) -> Unit,
    val onRemove: (DraftLine) -> Unit,
    val onCash: () -> Unit,
    val onMethod: (String) -> Unit,
    val onName: (String) -> Unit,
    val onConfirm: () -> Unit,
    val onDismiss: () -> Unit,
)

/** The sale, full screen: total, lines with steppers (swipe to remove), payment and Confirm. */
@Composable
fun SaleSheet(model: SaleSheetModel, actions: SaleSheetActions, snackbar: SnackbarHostState) {
    BackHandler(onBack = actions.onDismiss)
    // With large text or many methods only Confirm stays in place, so the lines keep some room.
    val scrolls = largeFont() || model.payment.methods.size > METHODS_IN_PLACE
    Column(modifier = Modifier.fillMaxSize().background(saleBackground(model.lines)).topInset()) {
        BackBar(stringResource(R.string.sale_sheet_title), stringResource(R.string.sale_back), actions.onDismiss)
        Box(modifier = Modifier.weight(1f)) {
            LazyColumn(modifier = Modifier.fillMaxSize()) {
                item { Total(model) }
                items(model.lines, key = { it.key }) { line -> SwipeableLine(line, model.currency, actions) }
                model.name?.let { name ->
                    item { NameOnBag(name, model.offeredNames, !model.busy, actions.onName, Modifier.padding(horizontal = ScreenMargin, vertical = 12.dp)) }
                }
                if (scrolls) item { Foot(model, actions, Modifier.padding(horizontal = ScreenMargin, vertical = 12.dp)) }
            }
            SnackbarHost(snackbar, modifier = Modifier.align(Alignment.BottomCenter))
        }
        Column(modifier = Modifier.background(AppColors.SaleFoot).padding(horizontal = ScreenMargin).padding(top = 8.dp, bottom = 12.dp)) {
            if (!scrolls) Foot(model, actions, Modifier.padding(bottom = 12.dp))
            WideButton(
                stringResource(R.string.sale_confirm, formatMoney(model.totalMinor, model.currency)),
                actions.onConfirm,
                enabled = model.canConfirm,
                busy = model.busy,
            )
        }
    }
}

/** The names of customers who have an order in the queue are one tap away. */
@Composable
private fun NameOnBag(name: String, offered: List<String>, enabled: Boolean, onName: (String) -> Unit, modifier: Modifier = Modifier) {
    Column(verticalArrangement = Arrangement.spacedBy(4.dp), modifier = modifier) {
        FormField(
            value = name,
            onValueChange = onName,
            label = stringResource(R.string.order_name),
            enabled = enabled,
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Words, imeAction = ImeAction.Done),
        )
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            offered.forEach { ChoiceChip(it, selected = false, onSelect = { onName(it) }) }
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
        if (model.payment.hasChoice) PaymentChoice(model.payment, actions)
        if (!model.payment.isKnown) {
            Text(stringResource(R.string.sale_only_cash_yet), style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryOnColor)
        }
        model.problem?.let { ProblemText(it) }
    }
}

/** Cash, then the methods, each of which opens its own screen; two in a row, or one with large text. */
@Composable
private fun PaymentChoice(payment: SalePayment, actions: SaleSheetActions) {
    val columns = if (largeFont()) 1 else 2
    val choices = listOf<PaymentMethod?>(null) + payment.methods
    Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = Modifier.selectableGroup()) {
        choices.chunked(columns).forEach { row ->
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                row.forEach { method ->
                    PaymentOption(method?.name ?: stringResource(R.string.sale_cash), method == payment.method, Modifier.weight(1f)) {
                        if (method == null) actions.onCash() else actions.onMethod(method.id)
                    }
                }
                repeat(columns - row.size) { Spacer(modifier = Modifier.weight(1f)) }
            }
        }
    }
}

@Composable
private fun PaymentOption(label: String, selected: Boolean, modifier: Modifier = Modifier, onSelect: () -> Unit) {
    val highlight = MaterialTheme.colorScheme.primary
    val shape = MaterialTheme.shapes.medium
    Box(
        contentAlignment = Alignment.CenterStart,
        modifier = modifier
            .heightIn(min = 56.dp)
            .clip(shape)
            .background(AppColors.PaymentOption)
            .then(if (selected) Modifier.border(2.dp, highlight, shape) else Modifier)
            .selectable(selected, role = Role.RadioButton, onClick = onSelect)
            .padding(horizontal = 14.dp, vertical = 6.dp),
    ) {
        Text(
            label,
            style = MaterialTheme.typography.titleSmall,
            color = if (selected) highlight else AppColors.Text,
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
        )
    }
}
