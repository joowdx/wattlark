package app.wattlark.attendant.ui.queue

import androidx.annotation.StringRes
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.PillShape

@get:StringRes
val QueuePart.label: Int
    get() = when (this) {
        QueuePart.Laundry -> R.string.part_laundry
        QueuePart.Services -> R.string.part_services
    }

/** Which of the two lists is shown, each with how many of its orders are in the shop. */
@Composable
fun QueueParts(chosen: QueuePart, count: (QueuePart) -> Int, onChoose: (QueuePart) -> Unit) = Row(
    modifier = Modifier.widthIn(max = 420.dp).fillMaxWidth().clip(PillShape).background(AppColors.Control).selectableGroup(),
) {
    QueuePart.entries.forEach { part -> Part(stringResource(part.label), count(part), part == chosen, { onChoose(part) }, Modifier.weight(1f)) }
}

@Composable
private fun Part(name: String, count: Int, chosen: Boolean, onChoose: () -> Unit, modifier: Modifier) {
    val color = if (chosen) AppColors.Background else AppColors.Text
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally),
        modifier = modifier
            .clip(PillShape)
            .background(if (chosen) Color.White else Color.Transparent)
            .selectable(chosen, role = Role.Tab, onClick = onChoose)
            .semantics { contentDescription = "$name, $count" }
            .heightIn(min = 48.dp)
            .padding(horizontal = 12.dp),
    ) {
        Text(name, style = MaterialTheme.typography.titleSmall, color = color, modifier = Modifier.weight(1f, fill = false).clearAndSetSemantics {})
        Text(count.toString(), style = MaterialTheme.typography.titleSmall, color = color.copy(alpha = 0.7f), modifier = Modifier.clearAndSetSemantics {})
    }
}
