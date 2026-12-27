package app.wattlark.attendant.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.wattlark.attendant.R
import app.wattlark.attendant.sale.DraftPart
import app.wattlark.attendant.ui.theme.AppColors
import app.wattlark.attendant.ui.theme.picture

/** A choice of a package by its name, with what is picked; an outline asks for a pick when there is none. */
@Composable
fun ChoiceButton(choice: DraftPart, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val picked = choice.item
    val name = picked?.let { quantityOf(choice.quantity, choice.nameOf(it)) }
    val ask = stringResource(R.string.pick_choose, choice.name.lowercase())
    val spoken = name?.let { stringResource(R.string.pick_change, choice.name, it) } ?: ask
    val color = if (picked == null) AppColors.Warning else AppColors.Text
    val shape = MaterialTheme.shapes.medium
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        modifier = modifier
            .clip(shape)
            .then(if (picked == null) Modifier.border(2.dp, AppColors.Warning, shape) else Modifier.background(AppColors.Control))
            .clickable(role = Role.Button, onClick = onClick)
            .semantics { contentDescription = spoken }
            .heightIn(min = 52.dp)
            .padding(start = if (picked == null) 16.dp else 6.dp, end = 12.dp, top = 6.dp, bottom = 6.dp),
    ) {
        picked?.let { Picture(it.picture, Modifier.size(40.dp)) }
        Column(modifier = Modifier.weight(1f, fill = false).clearAndSetSemantics {}) {
            if (picked != null) Text(choice.name, style = MaterialTheme.typography.bodySmall, color = AppColors.SecondaryOnColor)
            Text(name ?: ask, style = MaterialTheme.typography.titleSmall, color = color)
        }
        Icon(painterResource(R.drawable.ic_down), contentDescription = null, tint = color, modifier = Modifier.size(18.dp))
    }
}
