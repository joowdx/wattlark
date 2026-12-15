package app.wattlark.attendant.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SheetValue
import androidx.compose.material3.Text
import androidx.compose.material3.rememberBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.theme.PillShape

/**
 * The second step of every destructive action (close shift, void request, sign out): the first tap
 * opens this sheet, and only its confirm button acts. With [reasonLabel] a reason (or, with a number
 * [reasonKeyboard], an amount) must be typed. [problem] shows the server's refusal in the sheet.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ConfirmSheet(
    title: String,
    confirmLabel: String,
    onConfirm: (reason: String?) -> Unit,
    onDismiss: () -> Unit,
    message: String? = null,
    reasonLabel: String? = null,
    reasonKeyboard: KeyboardType = KeyboardType.Text,
    busy: Boolean = false,
    problem: String? = null,
) {
    var reason by rememberSaveable { mutableStateOf("") }
    val needsReason = reasonLabel != null
    val canConfirm = !busy && (!needsReason || reason.isNotBlank())

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = rememberBottomSheetState(SheetValue.Hidden, setOf(SheetValue.Hidden, SheetValue.Expanded)),
        shape = MaterialTheme.shapes.large,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .navigationBarsPadding()
                .padding(horizontal = 16.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Text(title, style = MaterialTheme.typography.titleLarge)
            message?.let { Text(it, style = MaterialTheme.typography.bodyLarge) }
            if (reasonLabel != null) {
                OutlinedTextField(
                    value = reason,
                    onValueChange = { reason = it },
                    label = { Text(reasonLabel) },
                    supportingText = if (reasonKeyboard == KeyboardType.Text) {
                        { Text(stringResource(R.string.confirm_sheet_reason_required)) }
                    } else {
                        null
                    },
                    enabled = !busy,
                    singleLine = reasonKeyboard != KeyboardType.Text,
                    keyboardOptions = KeyboardOptions(keyboardType = reasonKeyboard),
                    modifier = Modifier.fillMaxWidth(),
                )
            }
            problem?.let { ProblemText(it) }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(
                    onClick = onDismiss,
                    enabled = !busy,
                    shape = PillShape,
                    modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                ) {
                    Text(stringResource(R.string.confirm_sheet_cancel))
                }
                Button(
                    onClick = { onConfirm(reason.trim().takeIf { needsReason }) },
                    enabled = canConfirm,
                    shape = PillShape,
                    colors = ButtonDefaults.buttonColors(
                        containerColor = MaterialTheme.colorScheme.error,
                        contentColor = MaterialTheme.colorScheme.onError,
                    ),
                    modifier = Modifier.weight(1f).heightIn(min = 48.dp),
                ) {
                    Text(confirmLabel)
                }
            }
        }
    }
}
