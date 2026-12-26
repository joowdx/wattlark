package app.wattlark.attendant.ui.stock

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.StockItem
import app.wattlark.attendant.records.amountText
import app.wattlark.attendant.records.packsText
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.FormField
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.QuantityStepper
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SheetHead
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.fitting
import app.wattlark.attendant.ui.components.unitsOf
import app.wattlark.attendant.ui.theme.PriceListPictures

/** The shared shape of Stock in and Write off: the product, the amount, [fields], the problem, one button. */
@Composable
internal fun StockSheetFrame(
    item: StockItem,
    submitLabel: Int,
    draft: StockDraft,
    state: StockScreenState,
    viewModel: StockViewModel,
    fields: @Composable ColumnScope.() -> Unit,
) {
    AppSheet(viewModel::close) {
        Column(modifier = Modifier.verticalScroll(rememberScrollState())) {
            StockHead(item, state)
            Column(verticalArrangement = Arrangement.spacedBy(16.dp), modifier = Modifier.padding(horizontal = ScreenMargin)) {
                AmountFields(item, draft, viewModel, enabled = !state.busy)
                fields()
                state.problem?.let { ProblemText(stockProblemText(it)) }
                WideButton(
                    stringResource(submitLabel, draft.units?.let { if (item.pack == null) it.toString() else amountText(it, item.unit) }.orEmpty()).trim(),
                    viewModel::submit,
                    enabled = draft.ready,
                    busy = state.busy,
                )
            }
        }
    }
}

/** A stepper, or two fields for what comes in packs. */
@Composable
private fun AmountFields(item: StockItem, draft: StockDraft, viewModel: StockViewModel, enabled: Boolean) {
    if (item.pack != null) {
        return PackAmount(draft.amount, item.pack, item.unit, enabled, PackAmountActions(viewModel::packsChanged, viewModel::quantityChanged))
    }
    QuantityStepper(
        name = item.name,
        onLess = { viewModel.step(-1) },
        onMore = { viewModel.step(1) },
        modifier = Modifier.fillMaxWidth().padding(vertical = 14.dp),
        drawn = 56.dp,
        gap = 28.dp,
        enabled = enabled,
        canLessen = (draft.units ?: 0) > 1,
    ) {
        UnitsField(draft.amount.units, viewModel::quantityChanged, stringResource(R.string.stock_quantity, item.unit), enabled = enabled)
    }
}

@Composable
private fun StockHead(item: StockItem, state: StockScreenState) =
    SheetHead(item.name, onHandText(item, state.unitsAreOwn)) { StockPicture(item, state.pictures, it) }

/** "22 on hand · sachet" or "5,500 ml on hand, 1 jug and 1,500 ml", and whose count it is while the server is away. */
@Composable
internal fun onHandText(item: StockItem, ownUnits: Boolean): String {
    val packs = packsText(item.onHand, item.unit, item.pack)
    val text = if (packs == null) {
        stringResource(R.string.stock_on_hand, amountText(item.onHand, null), item.unit)
    } else {
        stringResource(R.string.stock_on_hand_packs, amountText(item.onHand, item.unit), packs)
    }
    return unitsOf(text, ownUnits)
}

@Composable
internal fun StockPicture(item: StockItem, pictures: PriceListPictures, modifier: Modifier) =
    Picture(pictures.of(item.id, ItemKind.Product), modifier)

/** The number between − and +, as wide as what is typed, so the buttons stay close to it. */
@Composable
private fun UnitsField(value: String, onChange: (String) -> Unit, label: String, enabled: Boolean) {
    BoxWithConstraints(modifier = Modifier.widthIn(max = 160.dp)) {
        val style = fitting(value, MaterialTheme.typography.displayLarge, constraints.maxWidth)
        val typed = with(LocalDensity.current) { rememberTextMeasurer().measure(value, style, maxLines = 1).size.width.toDp() }
        BasicTextField(
            value = value,
            onValueChange = onChange,
            enabled = enabled,
            singleLine = true,
            textStyle = style.copy(color = MaterialTheme.colorScheme.onSurface, textAlign = TextAlign.Center),
            cursorBrush = SolidColor(MaterialTheme.colorScheme.primary),
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
            modifier = Modifier
                .width((typed + 4.dp).coerceIn(48.dp, maxWidth))
                .heightIn(min = 56.dp)
                .semantics { contentDescription = label },
        )
    }
}

@Composable
internal fun NoteField(value: String, onChange: (String) -> Unit, label: String, enabled: Boolean) {
    FormField(
        value = value,
        onValueChange = { if (it.length <= NOTE_MAX) onChange(it) },
        label = label,
        enabled = enabled,
        singleLine = false,
    )
}

@Composable
internal fun stockProblemText(problem: StockProblem): String = when (problem) {
    StockProblem.NotWhole -> stringResource(R.string.stock_problem_whole)
    StockProblem.TabletFull -> stringResource(R.string.problem_tablet_full)
    is StockProblem.Refused -> problem.message ?: stringResource(R.string.problem_refused)
}

/** The server's limit on a write-off or stock-in note. */
private const val NOTE_MAX = 200
