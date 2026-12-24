package app.wattlark.attendant.ui.components

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.text.TextAutoSize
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
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.sale.DraftLine
import app.wattlark.attendant.ui.sale.SalePayment
import app.wattlark.attendant.ui.theme.AppColors

/** What the sale needs; the view model owns all of it. */
data class SaleSheetModel(
    val lines: List<DraftLine>,
    val payment: SalePayment,
    val totalMinor: Long,
    val currency: String,
    val busy: Boolean,
    val canConfirm: Boolean,
    val problem: String?,
)

class SaleSheetActions(
    val onQuantity: (DraftLine, Long) -> Unit,
    val onRemove: (DraftLine) -> Unit,
    val onCash: () -> Unit,
    val onMethod: (String) -> Unit,
    val onReference: (String) -> Unit,
    val onConfirm: () -> Unit,
    val onDismiss: () -> Unit,
)

/** The sale, full screen: total, lines with steppers (swipe to remove), payment and Confirm. */
@Composable
fun SaleSheet(model: SaleSheetModel, actions: SaleSheetActions, snackbar: SnackbarHostState) {
    BackHandler(onBack = actions.onDismiss)
    // From 150 % font size only Confirm stays in place, so the lines keep some room.
    val large = largeFont()
    Column(modifier = Modifier.fillMaxSize().background(saleBackground(model.lines)).topInset()) {
        BackBar(stringResource(R.string.sale_sheet_title), stringResource(R.string.sale_back), actions.onDismiss)
        Box(modifier = Modifier.weight(1f)) {
            LazyColumn(modifier = Modifier.fillMaxSize()) {
                item { Total(model) }
                items(model.lines, key = { it.key }) { line -> SwipeableLine(line, model.currency, actions) }
                if (large) item { Foot(model, actions) }
            }
            SnackbarHost(snackbar, modifier = Modifier.align(Alignment.BottomCenter))
        }
        Column(modifier = Modifier.background(AppColors.SaleFoot).padding(horizontal = ScreenMargin).padding(top = 8.dp, bottom = 12.dp)) {
            if (!large) Foot(model, actions, Modifier.padding(bottom = 12.dp))
            WideButton(
                stringResource(R.string.sale_confirm, formatMoney(model.totalMinor, model.currency)),
                actions.onConfirm,
                enabled = model.canConfirm,
                busy = model.busy,
            )
        }
    }
}

private fun saleBackground(lines: List<DraftLine>): Brush {
    val top = lines.lastOrNull()?.item?.let { pictureColors(it.kind, it.id).dark } ?: AppColors.SaleFoot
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
    val margin = if (largeFont()) Modifier.padding(horizontal = ScreenMargin, vertical = 12.dp) else Modifier
    Column(modifier = modifier.then(margin), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        val method = model.payment.method
        if (model.payment.hasChoice) PaymentChoice(model.payment, actions)
        if (!model.payment.isKnown) {
            Text(stringResource(R.string.sale_only_cash_yet), style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryOnColor)
        }
        if (method?.asksReference == true) {
            FormField(
                value = model.payment.reference,
                onValueChange = actions.onReference,
                label = stringResource(R.string.sale_reference, method.name),
                enabled = !model.busy,
            )
        }
        model.problem?.let { ProblemText(it) }
    }
}

/** Cash, then the methods; two in a row, more in a row that scrolls past the edge. */
@Composable
private fun PaymentChoice(payment: SalePayment, actions: SaleSheetActions) {
    Row(
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        modifier = Modifier.selectableGroup().horizontalScroll(rememberScrollState()),
    ) {
        PaymentOption(stringResource(R.string.sale_cash), payment.isCash, onSelect = actions.onCash)
        payment.methods.forEach { method ->
            PaymentOption(method.name, method == payment.method) { actions.onMethod(method.id) }
        }
    }
}

@Composable
private fun PaymentOption(label: String, selected: Boolean, onSelect: () -> Unit) {
    val highlight = MaterialTheme.colorScheme.primary
    val shape = MaterialTheme.shapes.medium
    Box(
        contentAlignment = Alignment.CenterStart,
        modifier = Modifier
            .heightIn(min = 56.dp)
            .widthIn(min = 120.dp)
            .clip(shape)
            .background(AppColors.PaymentOption)
            .then(if (selected) Modifier.border(2.dp, highlight, shape) else Modifier)
            .selectable(selected, role = Role.RadioButton, onClick = onSelect)
            .padding(horizontal = 14.dp),
    ) {
        Text(label, style = MaterialTheme.typography.titleSmall, color = if (selected) highlight else AppColors.Text)
    }
}
