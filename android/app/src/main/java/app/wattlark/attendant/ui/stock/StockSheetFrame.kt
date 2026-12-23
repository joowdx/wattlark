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
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.FormField
import app.wattlark.attendant.ui.components.Picture
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.QuantityStepper
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SheetHead
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.fitting
import app.wattlark.attendant.ui.components.formatUnits
import app.wattlark.attendant.ui.components.pictureColors

/** The shared shape of Stock in and Write off: the product, a stepper, [fields], the problem, one button. */
@Composable
internal fun StockSheetFrame(
    item: StockItem,
    submitLabel: Int,
    draft: StockDraft,
    busy: Boolean,
    problem: StockProblem?,
    viewModel: StockViewModel,
    fields: @Composable ColumnScope.() -> Unit,
) {
    AppSheet(viewModel::close) {
        Column(modifier = Modifier.verticalScroll(rememberScrollState())) {
            StockHead(item)
            Column(verticalArrangement = Arrangement.spacedBy(16.dp), modifier = Modifier.padding(horizontal = ScreenMargin)) {
                QuantityStepper(
                    name = item.name,
                    onLess = { viewModel.step(-1) },
                    onMore = { viewModel.step(1) },
                    modifier = Modifier.fillMaxWidth().padding(vertical = 14.dp),
                    drawn = 56.dp,
                    gap = 28.dp,
                    enabled = !busy,
                    canLessen = (draft.units ?: 0) > 1,
                ) {
                    UnitsField(draft.quantity, viewModel::quantityChanged, stringResource(R.string.stock_quantity, item.unit), enabled = !busy)
                }
                fields()
                problem?.let { ProblemText(stockProblemText(it)) }
                WideButton(
                    stringResource(submitLabel, draft.units?.toString().orEmpty()).trim(),
                    viewModel::submit,
                    enabled = draft.ready,
                    busy = busy,
                )
            }
        }
    }
}

@Composable
internal fun StockHead(item: StockItem) = SheetHead(item.name, stringResource(R.string.stock_on_hand, formatUnits(item.onHand), item.unit)) { StockPicture(item, it) }

@Composable
internal fun StockPicture(item: StockItem, modifier: Modifier) = Picture(ItemKind.Product, pictureColors(ItemKind.Product, item.id), modifier)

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
    StockProblem.Unreachable -> stringResource(R.string.status_unreachable)
    is StockProblem.Refused -> problem.message ?: stringResource(R.string.problem_refused)
}

/** The server's limit on a write-off or stock-in note. */
private const val NOTE_MAX = 200
