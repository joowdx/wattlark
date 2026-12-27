package app.wattlark.attendant.ui.queue

import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.ShopQueue
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.PillShape

/** The laundry and each queue, with how many orders have something in the shop there; they move sideways when there are many (028 AS3-1). */
@Composable
fun QueueParts(tabs: List<ShopQueue>, chosen: ShopQueue?, count: (ShopQueue?) -> Int, onChoose: (String?) -> Unit) = Row(
    modifier = Modifier.clip(PillShape).background(AppColors.Control).horizontalScroll(rememberScrollState()).selectableGroup(),
) {
    (listOf(null) + tabs).forEach { queue ->
        key(queue?.id) { Part(queue?.name ?: stringResource(R.string.part_laundry), count(queue), queue?.id == chosen?.id) { onChoose(queue?.id) } }
    }
}

@Composable
private fun Part(name: String, count: Int, chosen: Boolean, onChoose: () -> Unit) {
    val color = if (chosen) AppColors.Background else AppColors.Text
    val inView = remember { BringIntoViewRequester() }
    LaunchedEffect(chosen) { if (chosen) inView.bringIntoView() }
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally),
        modifier = Modifier
            .bringIntoViewRequester(inView)
            .clip(PillShape)
            .background(if (chosen) Color.White else Color.Transparent)
            .selectable(chosen, role = Role.Tab, onClick = onChoose)
            .semantics { contentDescription = "$name, $count" }
            .heightIn(min = 48.dp)
            .widthIn(min = 120.dp)
            .padding(horizontal = 16.dp),
    ) {
        Text(
            name,
            style = MaterialTheme.typography.titleSmall,
            color = color,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.widthIn(max = 200.dp).clearAndSetSemantics {},
        )
        Text(count.toString(), style = MaterialTheme.typography.titleSmall, color = color.copy(alpha = 0.7f), modifier = Modifier.clearAndSetSemantics {})
    }
}
