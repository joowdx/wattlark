package app.wattlark.attendant.ui.stock

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.components.BusyIndicator
import app.wattlark.attendant.ui.components.ProblemText
import app.wattlark.attendant.ui.theme.PillShape

/** The shared shape of the stock sheets: title, fields, the server's problem, and one submit pill. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun StockSheetFrame(
    title: String,
    submitLabel: String,
    canSubmit: Boolean,
    busy: Boolean,
    problem: StockProblem?,
    onSubmit: () -> Unit,
    onDismiss: () -> Unit,
    fields: @Composable ColumnScope.() -> Unit,
) {
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        shape = MaterialTheme.shapes.large,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .navigationBarsPadding()
                .imePadding()
                .padding(horizontal = 16.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(title, style = MaterialTheme.typography.titleLarge)
            fields()
            problem?.let { ProblemText(stockProblemText(it)) }
            Button(
                onClick = onSubmit,
                enabled = canSubmit && !busy,
                shape = PillShape,
                modifier = Modifier.fillMaxWidth().heightIn(min = 48.dp),
            ) {
                if (busy) BusyIndicator(modifier = Modifier.size(24.dp)) else Text(submitLabel)
            }
        }
    }
}

@Composable
internal fun WholeNumberField(value: String, onChange: (String) -> Unit, label: String, enabled: Boolean, modifier: Modifier = Modifier) {
    OutlinedTextField(
        value = value,
        onValueChange = onChange,
        label = { Text(label) },
        singleLine = true,
        enabled = enabled,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
        modifier = modifier.fillMaxWidth(),
    )
}

@Composable
internal fun NoteField(value: String, onChange: (String) -> Unit, label: String, enabled: Boolean) {
    OutlinedTextField(
        value = value,
        onValueChange = { if (it.length <= NOTE_MAX) onChange(it) },
        label = { Text(label) },
        enabled = enabled,
        supportingText = { Text("${value.length} / $NOTE_MAX") },
        modifier = Modifier.fillMaxWidth(),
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
