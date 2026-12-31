package app.wattlark.attendant.ui.settings

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.ui.components.AppSheet
import app.wattlark.attendant.ui.components.ScreenMargin
import app.wattlark.attendant.ui.components.SheetHead
import app.wattlark.attendant.ui.theme.Highlight

/** It stays open, so that each colour can be seen on the screen behind it. */
@Composable
internal fun HighlightSheet(highlight: Highlight, onHighlight: (Highlight) -> Unit, onDismiss: () -> Unit) = AppSheet(onDismiss) {
    Column(modifier = Modifier.verticalScroll(rememberScrollState())) {
        SheetHead(stringResource(R.string.settings_highlight), facts = null)
        Column(modifier = Modifier.selectableGroup()) {
            Highlight.entries.forEach { HighlightRow(it, it == highlight, onSelect = { onHighlight(it) }) }
        }
    }
}

@Composable
private fun HighlightRow(highlight: Highlight, selected: Boolean, onSelect: () -> Unit) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
        modifier = Modifier
            .fillMaxWidth()
            .selectable(selected, role = Role.RadioButton, onClick = onSelect)
            .heightIn(min = 56.dp)
            .padding(horizontal = ScreenMargin),
    ) {
        Box(Modifier.size(24.dp).background(highlight.fill, CircleShape))
        Text(stringResource(highlight.label), style = MaterialTheme.typography.bodyLarge, modifier = Modifier.weight(1f))
        if (selected) Icon(painterResource(R.drawable.ic_tick), contentDescription = null)
    }
}

internal val Highlight.label: Int
    get() = when (this) {
        Highlight.Green -> R.string.highlight_green
        Highlight.Amber -> R.string.highlight_amber
        Highlight.Sky -> R.string.highlight_sky
    }
