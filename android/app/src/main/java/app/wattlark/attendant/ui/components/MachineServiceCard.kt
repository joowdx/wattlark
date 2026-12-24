package app.wattlark.attendant.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.wattlark.attendant.R
import app.wattlark.attendant.api.CatalogueItem
import app.wattlark.attendant.api.ItemKind
import app.wattlark.attendant.api.Machine
import app.wattlark.attendant.ui.sale.MachineState
import app.wattlark.attendant.ui.sale.MachineStates
import app.wattlark.attendant.ui.theme.CardColors
import app.wattlark.attendant.ui.theme.LocalTablet
import app.wattlark.attendant.ui.theme.picture
import app.wattlark.attendant.ui.theme.pressEffect

/**
 * A washer or dryer service. Its picture moves while at least one of the shop's [machines] of that
 * kind runs, and a line says how many. Opens the machine choice.
 */
@Composable
fun MachineServiceCard(
    item: CatalogueItem,
    currency: String,
    inSale: Long,
    machines: List<Machine>,
    states: MachineStates,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val tablet = LocalTablet.current
    val washer = item.kind == ItemKind.Washer
    val interactions = remember { MutableInteractionSource() }
    val price = formatMoney(item.priceMinor, currency)
    val running = machines.count { states.of(it.id) == MachineState.Running }
    val state = when {
        machines.isEmpty() || states.offline -> null
        running > 0 -> pluralStringResource(R.plurals.machines_running, running, running)
        machines.any { states.of(it.id) == MachineState.NotKnown } -> stringResource(R.string.machine_state_unknown)
        else -> stringResource(R.string.machine_no_cycle)
    }
    // "Wash, washer service, ₱ 70.00, 1 running, 2 in the sale"
    val spoken = listOfNotNull(
        item.name,
        stringResource(item.kind.spokenName),
        price,
        state,
        spokenInSale(inSale),
    ).joinToString(", ")
    Box(
        modifier = modifier
            .fillMaxWidth()
            .pressEffect(interactions)
            .clip(MaterialTheme.shapes.medium)
            .background(Brush.linearGradient(if (washer) CardColors.Washer else CardColors.Dryer))
            .heightIn(min = if (tablet) 170.dp else 116.dp)
            .clickable(interactions, ripple(), role = Role.Button, onClick = onClick)
            .semantics { contentDescription = spoken },
    ) {
        Picture(
            item.picture,
            Modifier
                .align(Alignment.BottomEnd)
                .offset(x = if (tablet) 26.dp else 22.dp, y = if (tablet) 46.dp else 26.dp)
                .size(if (tablet) 190.dp else 116.dp)
                .rotate(16f),
            running = running > 0,
            framed = false,
        )
        Column(modifier = Modifier.clearAndSetSemantics {}.padding(if (tablet) 18.dp else 12.dp).besidePicture()) {
            Text(
                item.name,
                style = MaterialTheme.typography.titleLarge.let { if (tablet) it.copy(fontSize = 32.sp, lineHeight = 38.sp) else it },
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.padding(end = 32.dp),
            )
            Text(price, style = MaterialTheme.typography.labelLarge)
            state?.let { Text(it, style = MaterialTheme.typography.bodySmall) }
        }
        CountBadge(inSale, Modifier.align(Alignment.TopEnd).padding(8.dp))
    }
}

/** Keeps the words off the white door: above it in a narrow card, left of it in a full-width one. */
@Composable
private fun Modifier.besidePicture(): Modifier = when {
    LocalTablet.current -> this
    largeFont() -> padding(end = 88.dp)
    else -> padding(bottom = 68.dp)
}
