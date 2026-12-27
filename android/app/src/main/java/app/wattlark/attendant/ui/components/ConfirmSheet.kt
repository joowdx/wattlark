package app.wattlark.attendant.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.PillShape

/**
 * The second step of every destructive action (close shift, void request, sign out): the first tap
 * opens this sheet, and only its confirm button acts. With [reasonLabel] a reason (or, with a number
 * [reasonKeyboard], an amount) must be typed. [problem] shows the server's refusal in the sheet.
 */
@Composable
fun ConfirmSheet(
    title: String,
    confirmLabel: String,
    onConfirm: (reason: String?) -> Unit,
    onDismiss: () -> Unit,
    message: String? = null,
    cancelLabel: String = stringResource(R.string.confirm_sheet_cancel),
    reasonLabel: String? = null,
    reasonKeyboard: KeyboardType = KeyboardType.Text,
    busy: Boolean = false,
    problem: String? = null,
) {
    var reason by rememberSaveable { mutableStateOf("") }
    val needsReason = reasonLabel != null
    val canConfirm = !busy && (!needsReason || reason.isNotBlank())

    AppSheet(onDismiss) {
        Column(
            modifier = Modifier.verticalScroll(rememberScrollState()).padding(horizontal = ScreenMargin),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Text(title, style = MaterialTheme.typography.titleLarge, modifier = Modifier.semantics { heading() })
            message?.let { Text(it, style = MaterialTheme.typography.bodyLarge) }
            if (reasonLabel != null) {
                val words = reasonKeyboard == KeyboardType.Text
                FormField(
                    value = reason,
                    onValueChange = { reason = it },
                    label = reasonLabel,
                    enabled = !busy,
                    singleLine = !words,
                    keyboardOptions = KeyboardOptions(keyboardType = reasonKeyboard),
                )
                if (words && reason.isBlank()) {
                    Text(
                        stringResource(R.string.confirm_sheet_reason_required),
                        style = MaterialTheme.typography.bodySmall,
                        color = AppColors.SecondaryText,
                    )
                }
            }
            problem?.let { ProblemText(it) }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedPill(cancelLabel, onDismiss, Modifier.weight(1f), enabled = !busy)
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
                    if (busy) {
                        BusyIndicator(modifier = Modifier.size(24.dp))
                    } else {
                        Text(confirmLabel, style = MaterialTheme.typography.titleSmall, textAlign = TextAlign.Center)
                    }
                }
            }
        }
    }
}
