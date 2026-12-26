package app.wattlark.attendant.ui.stock

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.records.Pack
import app.wattlark.attendant.records.amountText
import app.wattlark.attendant.ui.components.FormField
import app.wattlark.attendant.ui.theme.AppColors

class PackAmountActions(val onPacks: (String) -> Unit, val onUnits: (String) -> Unit)

/** An amount of what comes in packs: the packs, the units beside them, and what they make together (027 US6). */
@Composable
internal fun PackAmount(
    typed: TypedAmount,
    pack: Pack,
    unit: String,
    enabled: Boolean,
    actions: PackAmountActions,
    modifier: Modifier = Modifier,
    /** What TalkBack says for the field of the packs or of the units. */
    spoken: @Composable (String) -> String = { it },
) {
    val packs = pack.many.replaceFirstChar { it.uppercase() }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp), modifier = modifier) {
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Box(modifier = Modifier.weight(1f)) { NumberField(typed.packs, actions.onPacks, packs, spoken(packs), enabled) }
            Box(modifier = Modifier.weight(1f)) { NumberField(typed.units, actions.onUnits, unit, spoken(unit), enabled) }
        }
        Together(typed, pack, unit)
    }
}

/** Until something is typed, what one pack holds. */
@Composable
private fun Together(typed: TypedAmount, pack: Pack, unit: String) {
    if (typed.isBlank) {
        Text(
            stringResource(R.string.stock_pack_holds, pack.name, amountText(pack.units, unit)),
            style = MaterialTheme.typography.bodyMedium,
            color = AppColors.SecondaryText,
        )
    } else {
        Text(
            typed.of(pack)?.let { stringResource(R.string.stock_together, amountText(it, unit)) }.orEmpty(),
            style = MaterialTheme.typography.bodyMedium,
            fontWeight = FontWeight.SemiBold,
        )
    }
}

@Composable
private fun NumberField(value: String, onChange: (String) -> Unit, label: String, spoken: String, enabled: Boolean) = FormField(
    value = value,
    onValueChange = onChange,
    label = label,
    spoken = spoken,
    enabled = enabled,
    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
    textStyle = MaterialTheme.typography.titleMedium,
)
