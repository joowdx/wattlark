package app.wattlark.attendant.ui.shift

import androidx.compose.foundation.background
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.components.FormScreen
import app.wattlark.attendant.ui.components.OutlinedPill
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.components.WideButton
import app.wattlark.attendant.ui.components.currencySymbol
import app.wattlark.attendant.ui.components.fitting
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.HeaderColors

/** No own open shift: open one with a float (AS1-1). The server stamps the time. */
@Composable
fun OpenShiftScreen(state: ShiftScreenState, viewModel: ShiftViewModel) {
    FormScreen(
        header = HeaderColors.Sell,
        foot = {
            state.problem?.let { ProblemText(shiftProblemText(it)) }
            WideButton(
                stringResource(R.string.shift_open_button),
                viewModel::openShift,
                enabled = state.floatText.isNotBlank(),
                busy = state.busy,
            )
            // The way out while another attendant's shift is open.
            OutlinedPill(
                stringResource(R.string.sign_out),
                { viewModel.show(ShiftSheet.SignOut) },
                modifier = Modifier.align(Alignment.CenterHorizontally),
                enabled = !state.busy,
            )
        },
    ) {
        Text(
            stringResource(R.string.shift_open_title),
            style = MaterialTheme.typography.displaySmall,
            modifier = Modifier.semantics { heading() },
        )
        Text(
            stringResource(R.string.shift_open_hint),
            style = MaterialTheme.typography.bodyLarge,
            color = AppColors.SecondaryOnColor,
            modifier = Modifier.padding(top = 8.dp, bottom = 40.dp),
        )
        AmountField(
            value = state.floatText,
            onValueChange = viewModel::floatChanged,
            label = stringResource(R.string.shift_float, currencySymbol(state.shop?.currency.orEmpty())),
            enabled = !state.busy,
        )
    }
    state.shop?.let { ShiftSheets(state, it, viewModel) }
}

/** Large figures over a line, shrinking to 28 sp before they would scroll out of sight. */
@Composable
private fun AmountField(value: String, onValueChange: (String) -> Unit, label: String, enabled: Boolean) {
    val interactions = remember { MutableInteractionSource() }
    val focused by interactions.collectIsFocusedAsState()
    val colors = MaterialTheme.colorScheme
    Text(label, style = MaterialTheme.typography.labelLarge, modifier = Modifier.clearAndSetSemantics {})
    BoxWithConstraints {
        val style = fitting(value, MaterialTheme.typography.displayLarge, constraints.maxWidth)
        BasicTextField(
            value = value,
            onValueChange = onValueChange,
            enabled = enabled,
            singleLine = true,
            textStyle = style.copy(color = colors.onBackground),
            cursorBrush = SolidColor(colors.primary),
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
            interactionSource = interactions,
            modifier = Modifier.fillMaxWidth().semantics { contentDescription = label },
            decorationBox = { field ->
                Box(contentAlignment = Alignment.CenterStart, modifier = Modifier.heightIn(min = 84.dp)) { field() }
            },
        )
    }
    Box(Modifier.fillMaxWidth().height(if (focused) 2.dp else 1.dp).background(if (focused) colors.primary else colors.outline))
}
